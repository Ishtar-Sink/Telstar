//! Mantém o [`World`] igual ao que o servidor de som anuncia.

use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use ::pipewire::{
    client::Client,
    node::{Node as NodeProxy, NodeState},
    registry::{GlobalObject, Listener, RegistryRc},
    spa::utils::dict::DictRef,
    types::ObjectType,
    Error,
};

use super::world::{Link, Node, ObjectId, Properties, World};

/// Avisa a volta principal de que há o que rever.
pub type Changed = Rc<Cell<bool>>;

/// Objetos acompanhados de perto. Em cada par, o ouvinte vem antes, para ser solto primeiro.
type Watched = Rc<RefCell<HashMap<ObjectId, WatchedObject>>>;
type WatchedObject = (Box<dyn Any>, Box<dyn Any>);

pub struct Registry {
    _listener: Listener,
    _watched: Watched,
    _registry: RegistryRc,
}

impl Registry {
    pub fn watch(registry: RegistryRc, world: &Rc<RefCell<World>>, changed: &Changed) -> Self {
        let watched = Watched::default();
        let source = registry.downgrade();
        let watcher = Watcher { world: world.clone(), changed: changed.clone() };
        let remover = Watcher { world: world.clone(), changed: changed.clone() };
        let (added, removed) = (watched.clone(), watched.clone());
        let listener = registry
            .add_listener_local()
            .global(move |global| {
                let Some(registry) = source.upgrade() else { return };
                match watcher.add(&registry, global) {
                    Ok(Some(object)) => drop(added.borrow_mut().insert(global.id, object)),
                    Ok(None) => {}
                    Err(error) => tracing::warn!(%error, "objeto do PipeWire ignorado"),
                }
            })
            .global_remove(move |id| {
                removed.borrow_mut().remove(&id);
                remover.world.borrow_mut().remove(id);
                remover.changed.set(true);
            })
            .register();
        Self { _listener: listener, _watched: watched, _registry: registry }
    }
}

#[derive(Clone)]
struct Watcher {
    world: Rc<RefCell<World>>,
    changed: Changed,
}

impl Watcher {
    fn add(
        &self,
        registry: &RegistryRc,
        global: &GlobalObject<&DictRef>,
    ) -> Result<Option<WatchedObject>, Error> {
        let id = global.id;
        let properties = global.props.map(copy).unwrap_or_default();
        match global.type_ {
            // O anúncio traz só parte das propriedades; o resto chega ao acompanhar o objeto.
            ObjectType::Node if is_audio(&properties) => {
                let node = Node { properties, is_running: false };
                self.world.borrow_mut().nodes.insert(id, node);
                let proxy: NodeProxy = registry.bind(global)?;
                let watcher = self.clone();
                let listener = proxy
                    .add_listener_local()
                    .info(move |info| {
                        if let Some(node) = watcher.world.borrow_mut().nodes.get_mut(&id) {
                            node.is_running = matches!(info.state(), NodeState::Running);
                            node.properties.extend(info.props().map(copy).unwrap_or_default());
                        }
                        watcher.changed.set(true);
                    })
                    .register();
                return Ok(Some((Box::new(listener), Box::new(proxy))));
            }
            ObjectType::Client => {
                self.world.borrow_mut().clients.insert(id, properties);
                let proxy: Client = registry.bind(global)?;
                let watcher = self.clone();
                let listener = proxy
                    .add_listener_local()
                    .info(move |info| {
                        if let Some(client) = watcher.world.borrow_mut().clients.get_mut(&id) {
                            client.extend(info.props().map(copy).unwrap_or_default());
                        }
                        watcher.changed.set(true);
                    })
                    .register();
                return Ok(Some((Box::new(listener), Box::new(proxy))));
            }
            ObjectType::Link => {
                let end = |key: &str| properties.get(key)?.parse().ok();
                if let (Some(output_node), Some(input_node)) =
                    (end("link.output.node"), end("link.input.node"))
                {
                    self.world.borrow_mut().links.insert(id, Link { output_node, input_node });
                    self.changed.set(true);
                }
            }
            _ => {}
        }
        Ok(None)
    }
}

fn is_audio(properties: &Properties) -> bool {
    properties.get("media.class").is_some_and(|class| class.contains("Audio"))
}

fn copy(properties: &DictRef) -> Properties {
    properties.iter().map(|(key, value)| (key.into(), value.into())).collect()
}
