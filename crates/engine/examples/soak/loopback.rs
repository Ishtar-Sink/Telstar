use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc,
    },
    thread::JoinHandle,
};

use wasapi::{AudioClient, Direction, WasapiError};

use crate::signal_process::{raise_priority, stream_format};

pub struct Packet<'a> {
    pub samples: &'a [f32],
    /// Instante do primeiro quadro, em unidades de 100 ns.
    pub timestamp: u64,
    pub is_discontinuous: bool,
}

/// Em 7.1, como o motor: em estéreo, o Windows baixa o som de uma entrada configurada em 7.1.
const CHANNELS: usize = 8;
const FRAME_BYTES: usize = CHANNELS * size_of::<f32>();

/// Captura um canal do que um processo toca e entrega cada pacote a quem analisa.
pub struct Loopback<T> {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<Result<T, WasapiError>>,
}

impl<T: Send + 'static> Loopback<T> {
    pub fn start(
        process: u32,
        channel: usize,
        mut analysis: T,
        mut on_packet: impl FnMut(&mut T, Packet) + Send + 'static,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::spawn(move || {
            windows_core::init_mta()?;
            raise_priority();
            let mut client = AudioClient::new_application_loopback_client(process, true).join()?;
            let (format, mode) = stream_format(CHANNELS);
            client.initialize_client(&format, Direction::Capture, mode, None)?;
            let ready = client.set_get_eventhandle()?;
            let reader = client.get_audiocaptureclient()?;
            client.start_stream()?;
            let mut bytes = vec![0; 48_000 * FRAME_BYTES];
            while !stopped.load(Relaxed) {
                let _ = ready.wait_for_event(100);
                while reader.get_next_packet_size()?.unwrap_or(0) > 0 {
                    let (count, info) = reader.read_from_device(&mut bytes)?;
                    let samples: Vec<f32> = bytes[..count as usize * FRAME_BYTES]
                        .as_chunks::<FRAME_BYTES>()
                        .0
                        .iter()
                        .map(|frame| f32::from_le_bytes(frame.as_chunks::<4>().0[channel]))
                        .collect();
                    let packet = Packet {
                        samples: &samples,
                        timestamp: info.timestamp,
                        is_discontinuous: info.flags.data_discontinuity,
                    };
                    on_packet(&mut analysis, packet);
                }
            }
            Ok(analysis)
        });
        Self { stop, thread }
    }

    pub fn finish(self) -> Result<T, Box<dyn std::error::Error>> {
        self.stop.store(true, Relaxed);
        Ok(self.thread.join().map_err(|_| "a captura de conferência falhou")??)
    }
}
