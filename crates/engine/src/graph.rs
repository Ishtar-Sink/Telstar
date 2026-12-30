//! Monta as ligações entre fontes e mesas. Só o supervisor mexe aqui.

use std::{
    sync::{
        atomic::{AtomicU32, Ordering::Relaxed},
        Arc, Mutex, PoisonError, Weak,
    },
    time::Instant,
};

use crate::{
    frame::Frame,
    link::{link, LinkStats, LinkWriter},
    mixer::{MixerInput, MixerPort, OutputMixer},
    routing::{Output, Routing, SourceControl, SourceKind},
    shared::Shared,
};

/// O lado de escrita de uma fonte. Ao ser solto, a fonte some das mesas e dos medidores.
pub struct SourceFeed {
    writers: Vec<(Output, LinkWriter)>,
    control: Arc<SourceControl>,
    routing: Arc<Routing>,
}

impl SourceFeed {
    pub fn write(&mut self, frames: &[Frame]) {
        self.write_split(frames, frames);
    }

    /// Entrega um som ao usuário e outro às demais saídas. Os dois têm o mesmo tamanho.
    pub fn write_split(&mut self, heard: &[Frame], others: &[Frame]) {
        let now = Instant::now();
        for (output, writer) in &mut self.writers {
            writer.write(if *output == Output::Monitor { heard } else { others }, now);
        }
    }

    pub fn is_surround(&self) -> bool {
        self.control.surround()
    }

    pub fn record_gap(&self) {
        self.control.record_capture_gap();
    }
}

impl Drop for SourceFeed {
    fn drop(&mut self) {
        self.routing.remove_source(&self.control);
    }
}

pub struct OutputLane {
    pub output: Output,
    pub mixer: Arc<Mutex<OutputMixer>>,
    pub dry_outs: Arc<AtomicU32>,
    port: MixerPort,
}

impl OutputLane {
    /// `is_idle` diz que nenhum fluxo toca esta mesa; tocando, a própria linha de áudio separa as
    /// fontes encerradas.
    pub fn collect_finished(&mut self, is_idle: bool) {
        // No Windows, quem toca mantém a mesa travada, e isso também conta como tocando.
        if let Some(mut mixer) = is_idle.then(|| self.mixer.try_lock().ok()).flatten() {
            mixer.drain_idle();
        }
        self.port.discard_finished();
    }
}

pub struct Graph {
    pub lanes: [OutputLane; 3],
}

impl Graph {
    pub fn new(shared: &Shared) -> Self {
        let lanes = Output::ALL.map(|output| {
            let (mut mixer, port) = OutputMixer::new(output, shared.routing.master_meter(output));
            if output == Output::Monitor {
                mixer = mixer.with_cue(shared.cue.clone()).with_fade_in();
            }
            OutputLane {
                output,
                mixer: Arc::new(Mutex::new(mixer)),
                dry_outs: shared.diagnosis.dry_outs(output),
                port,
            }
        });
        Self { lanes }
    }

    pub fn add_source(&mut self, shared: &Shared, kind: &SourceKind) -> SourceFeed {
        let control = shared.routing.add_source(kind.clone());
        let mut writers = Vec::new();
        for lane in &mut self.lanes {
            if !kind.outputs().contains(&lane.output) {
                continue;
            }
            let (writer, reader) = link();
            shared.diagnosis.add(kind, lane.output, &control, &reader.stats());
            if lane.port.attach(MixerInput::new(reader, control.clone(), lane.output)) {
                writers.push((lane.output, writer));
            } else {
                tracing::error!(?kind, output = ?lane.output, "mesa cheia; fonte sem som");
            }
        }
        SourceFeed { writers, control, routing: shared.routing.clone() }
    }

    /// Libera a memória das fontes encerradas, inclusive nas mesas sem dispositivo.
    pub fn collect_finished(&mut self) {
        self.lanes.iter_mut().for_each(|lane| lane.collect_finished(true));
    }
}

/// Números para diagnóstico.
#[derive(Clone, Debug)]
pub struct Diagnostics {
    pub links: Vec<LinkDiagnostics>,
    /// Vezes em que cada saída ficou sem som para tocar porque a linha dela acordou tarde.
    pub dry_outs: Vec<(Output, u32)>,
}

/// Números de uma ligação entre fonte e saída.
#[derive(Clone, Debug)]
pub struct LinkDiagnostics {
    pub source: SourceKind,
    pub output: Output,
    pub underruns: u32,
    pub skips: u32,
    /// Trechos que o sistema perdeu antes de entregar à captura.
    pub capture_gaps: u32,
    pub latency_ms: f32,
}

struct Link {
    source: SourceKind,
    output: Output,
    control: Weak<SourceControl>,
    stats: Weak<LinkStats>,
}

#[derive(Default)]
pub struct Diagnosis {
    links: Mutex<Vec<Link>>,
    dry_outs: [Arc<AtomicU32>; 3],
}

impl Diagnosis {
    fn add(
        &self,
        source: &SourceKind,
        output: Output,
        control: &Arc<SourceControl>,
        stats: &Arc<LinkStats>,
    ) {
        let mut links = self.links.lock().unwrap_or_else(PoisonError::into_inner);
        links.retain(|link| link.stats.strong_count() > 0);
        links.push(Link {
            source: source.clone(),
            output,
            control: Arc::downgrade(control),
            stats: Arc::downgrade(stats),
        });
    }

    fn dry_outs(&self, output: Output) -> Arc<AtomicU32> {
        self.dry_outs[output as usize].clone()
    }

    pub fn report(&self) -> Diagnostics {
        let links = self.links.lock().unwrap_or_else(PoisonError::into_inner);
        let links = links
            .iter()
            .filter_map(|link| {
                let stats = link.stats.upgrade()?;
                Some(LinkDiagnostics {
                    source: link.source.clone(),
                    output: link.output,
                    underruns: stats.underruns(),
                    skips: stats.skips(),
                    capture_gaps: link.control.upgrade()?.capture_gaps(),
                    latency_ms: stats.latency_ms(),
                })
            })
            .collect();
        let dry_outs = Output::ALL
            .map(|output| (output, self.dry_outs[output as usize].load(Relaxed)))
            .to_vec();
        Diagnostics { links, dry_outs }
    }
}
