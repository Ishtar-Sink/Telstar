//! O que existe no servidor de som agora: dispositivos, programas e quem está ligado a quem.
//! São só dados; quem os mantém em dia é [`super::registry`].

use std::collections::{BTreeMap, HashMap};

use telstar_core::{AudioDevice, DeviceDirection};

use super::{
    program::{identify, Program},
    virtual_device::is_own,
};

pub type ObjectId = u32;
pub type Properties = BTreeMap<String, String>;

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub properties: Properties,
    pub is_running: bool,
}

impl Node {
    fn get(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    pub fn name(&self) -> &str {
        self.get("node.name").unwrap_or_default()
    }

    /// Número que o servidor nunca reaproveita, ao contrário do [`ObjectId`].
    pub fn serial(&self) -> &str {
        self.get("object.serial").unwrap_or_default()
    }

    fn class(&self) -> &str {
        self.get("media.class").unwrap_or_default()
    }

    fn is_device(&self, direction: DeviceDirection) -> bool {
        match direction {
            DeviceDirection::Output => matches!(self.class(), "Audio/Sink" | "Audio/Duplex"),
            DeviceDirection::Input => {
                self.class() == "Audio/Duplex" || self.class().starts_with("Audio/Source")
            }
        }
    }

    fn channels(&self) -> u16 {
        self.get("audio.channels").and_then(|count| count.parse().ok()).unwrap_or(2)
    }

    fn description(&self) -> &str {
        ["node.description", "node.nick"]
            .into_iter()
            .find_map(|key| self.get(key).filter(|text| !text.is_empty()))
            .unwrap_or_else(|| self.name())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub output_node: ObjectId,
    pub input_node: ObjectId,
}

/// Um fluxo de som de um programa. Um programa pode ter vários.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramStream {
    pub serial: String,
    pub program: Program,
    pub is_active: bool,
}

#[derive(Debug, Default)]
pub struct World {
    pub nodes: HashMap<ObjectId, Node>,
    pub clients: HashMap<ObjectId, Properties>,
    pub links: HashMap<ObjectId, Link>,
}

impl World {
    pub fn remove(&mut self, id: ObjectId) {
        self.nodes.remove(&id);
        self.clients.remove(&id);
        self.links.remove(&id);
    }

    /// Dispositivos que não são do Telstar, em ordem de nome.
    pub fn devices(&self) -> Vec<AudioDevice> {
        let mut devices: Vec<_> = self
            .nodes
            .values()
            .filter(|node| !is_own(node.name()))
            .flat_map(|node| {
                [DeviceDirection::Output, DeviceDirection::Input]
                    .into_iter()
                    .filter(|direction| node.is_device(*direction))
                    .map(|direction| AudioDevice {
                        id: node.name().into(),
                        name: node.description().into(),
                        direction,
                        headphones: false,
                        channels: node.channels(),
                    })
            })
            .collect();
        devices.sort_by(|one, other| (&one.name, &one.id).cmp(&(&other.name, &other.id)));
        devices
    }

    pub fn device(&self, name: &str, direction: DeviceDirection) -> Option<&Node> {
        self.nodes.values().find(|node| node.name() == name && node.is_device(direction))
    }

    pub fn id_of(&self, name: &str) -> Option<ObjectId> {
        self.nodes.iter().find(|(_, node)| node.name() == name).map(|(id, _)| *id)
    }

    /// Quem toca, ou pode tocar, no dispositivo.
    pub fn programs_on(&self, device: &str) -> Vec<ProgramStream> {
        let mut streams: Vec<_> = self
            .nodes
            .iter()
            .filter(|(id, node)| {
                node.class() == "Stream/Output/Audio"
                    && !is_own(node.name())
                    && self.is_linked(**id, device)
            })
            .map(|(_, node)| ProgramStream {
                serial: node.serial().into(),
                program: identify(&node.properties, self.client_of(node)),
                is_active: node.is_running,
            })
            .collect();
        streams.sort_by(|one, other| one.serial.cmp(&other.serial));
        streams
    }

    /// Algum programa grava desta entrada virtual.
    pub fn is_recorded(&self, source: &str) -> bool {
        self.links.values().any(|link| {
            self.nodes.get(&link.output_node).is_some_and(|node| node.name() == source)
                && self
                    .nodes
                    .get(&link.input_node)
                    .is_some_and(|node| node.is_running && !is_own(node.name()))
        })
    }

    pub fn has_link(&self, node: ObjectId) -> bool {
        self.links.values().any(|link| link.output_node == node || link.input_node == node)
    }

    fn is_linked(&self, output_node: ObjectId, input: &str) -> bool {
        self.links.values().any(|link| {
            link.output_node == output_node
                && self.nodes.get(&link.input_node).is_some_and(|node| node.name() == input)
        })
    }

    fn client_of(&self, node: &Node) -> Option<&Properties> {
        self.clients.get(&node.get("client.id")?.parse().ok()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(class: &str, name: &str, extra: &[(&str, &str)]) -> Node {
        let base = [("media.class", class), ("node.name", name), ("object.serial", name)];
        let properties =
            base.iter().chain(extra).map(|(key, value)| ((*key).into(), (*value).into())).collect();
        Node { properties, is_running: true }
    }

    fn world() -> World {
        let mut world = World::default();
        world.nodes.insert(1, node("Audio/Sink", "telstar.sink", &[]));
        world.nodes.insert(2, node("Audio/Sink", "alsa_output.usb", &[("node.nick", "Fone")]));
        world.nodes.insert(3, node("Audio/Source", "alsa_input.usb", &[]));
        world.nodes.insert(4, node("Audio/Source", "telstar.microphone", &[]));
        world.nodes.insert(10, node("Stream/Output/Audio", "game", &[("client.id", "20")]));
        world.nodes.insert(11, node("Stream/Output/Audio", "elsewhere", &[]));
        world.nodes.insert(12, node("Stream/Output/Audio", "telstar.monitor", &[]));
        world.nodes.insert(13, node("Stream/Input/Audio", "discord", &[]));
        let client = [("application.process.binary".into(), "Game".into())];
        world.clients.insert(20, client.into());
        for (id, output_node, input_node) in [(30, 10, 1), (31, 11, 2), (32, 12, 2), (33, 4, 13)] {
            world.links.insert(id, Link { output_node, input_node });
        }
        world
    }

    #[test]
    fn only_programs_playing_on_the_device_are_listed() {
        let streams = world().programs_on("telstar.sink");
        assert_eq!(streams.len(), 1);
        assert_eq!(streams[0].program.executable, "game");
        let names: Vec<_> =
            world().programs_on("alsa_output.usb").into_iter().map(|it| it.serial).collect();
        assert_eq!(names, ["elsewhere"], "o próprio Telstar não é um programa");
    }

    #[test]
    fn devices_of_the_telstar_stay_out_and_the_others_have_readable_names() {
        let devices = world().devices();
        let shown: Vec<_> = devices.iter().map(|it| (it.name.as_str(), it.direction)).collect();
        assert_eq!(
            shown,
            [("Fone", DeviceDirection::Output), ("alsa_input.usb", DeviceDirection::Input)]
        );
        assert!(world().device("alsa_input.usb", DeviceDirection::Output).is_none());
    }

    #[test]
    fn the_microphone_is_recorded_only_while_someone_runs() {
        let mut world = world();
        assert!(world.is_recorded("telstar.microphone"));
        world.nodes.get_mut(&13).unwrap().is_running = false;
        assert!(!world.is_recorded("telstar.microphone"));
    }
}
