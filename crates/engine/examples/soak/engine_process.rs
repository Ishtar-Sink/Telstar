use std::{
    error::Error,
    io::Read,
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

use telstar_core::{
    AudioDevice, AudioEngine, Command, DeviceDirection, DeviceRole, MicrophoneTestAction,
    MicrophoneTestPhase, MixSelection, MixerState, StreamHealth, SuppressionModel, MASTER,
};
use telstar_engine::{LinkDiagnostics, WasapiEngine};

/// Posição do controle do canal de teste; ao cubo, dá o ganho.
const TEST_VOLUME: f32 = 0.05;
pub const TEST_GAIN: f64 = 0.05 * 0.05 * 0.05;

const MISSING_DEVICE: &str = "{0.0.0.00000000}.{00000000-0000-0000-0000-000000000000}";
const REPORT_INTERVAL: Duration = Duration::from_secs(5);

const TONE_CHANNELS: [&str; 2] = ["game", "media"];

/// Roda o motor até a entrada padrão fechar.
pub fn run(sink: &str, output: &str, microphone: Option<&str>) -> Result<(), Box<dyn Error>> {
    let engine = WasapiEngine::start()?;
    let devices = engine.devices()?;
    let sink = find(&devices, DeviceDirection::Output, sink)?;
    let output = find(&devices, DeviceDirection::Output, output)?;
    println!("motor: entrada com {} canais", sink.channels);
    let microphone =
        microphone.map(|name| find(&devices, DeviceDirection::Input, name)).transpose()?;

    let mut state = quiet_state()?;
    set_device(&mut state, DeviceRole::Sink, &sink)?;
    // Saída igual à entrada, e um dispositivo que não existe mais.
    set_device(&mut state, DeviceRole::Monitor, &sink)?;
    let missing = AudioDevice { id: MISSING_DEVICE.into(), ..output.clone() };
    set_device(&mut state, DeviceRole::Stream, &missing)?;
    engine.sync(&state);
    std::thread::sleep(Duration::from_secs(1));
    check_fails(&engine, DeviceRole::Monitor)?;
    check_fails(&engine, DeviceRole::Stream)?;

    state.apply(Command::SetHeadphones { device: output.id.clone(), enabled: true })?;
    // As três saídas dividem o mesmo dispositivo; só a do usuário tem ganho acima de zero.
    for role in [DeviceRole::Monitor, DeviceRole::Stream, DeviceRole::VirtualMicrophone] {
        set_device(&mut state, role, &output)?;
    }
    // Uma saída nova começa baixa. A prova mede com o geral no máximo; os canais seguram o som.
    let (target, mix) = (MASTER.into(), MixSelection::Monitor);
    state.apply(Command::SetVolume { target, mix, volume: 1.0 })?;
    if let Some(microphone) = &microphone {
        set_device(&mut state, DeviceRole::Microphone, microphone)?;
    }
    let opened_at = Instant::now();
    engine.sync(&state);
    while !engine.status().is_audible() {
        if opened_at.elapsed() > Duration::from_secs(10) {
            return Err(format!("o motor não abriu: {:?}", engine.status()).into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("motor: audível {} ms depois do pedido", opened_at.elapsed().as_millis());

    if microphone.is_some() {
        check_microphone_test(&engine)?;
    }

    let (closed, stdin_closed) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
        let _ = closed.send(());
    });
    let mut channels = TONE_CHANNELS.iter().cycle();
    while stdin_closed.recv_timeout(REPORT_INTERVAL) == Err(RecvTimeoutError::Timeout) {
        // Os dois canais têm o mesmo nível: trocar de canal não pode deixar marca no som.
        if let Some(channel) = channels.next() {
            route_tones(&mut state, channel)?;
        }
        engine.sync(&state);
        report(&engine);
    }

    let stopping = Instant::now();
    drop(engine);
    println!("motor: encerrado em {} ms", stopping.elapsed().as_millis());
    Ok(())
}

fn quiet_state() -> Result<MixerState, Box<dyn Error>> {
    let mut state = MixerState::default();
    // O tratamento de voz mais pesado, para o teste longo cobrir o pior caso.
    state.microphone.suppression_model = SuppressionModel::Advanced;
    let targets: Vec<_> = state.channels.iter().map(|channel| channel.id.clone()).collect();
    for target in targets {
        let volume = TEST_VOLUME;
        state.apply(Command::SetVolume { target, mix: MixSelection::Both, volume })?;
    }
    // Ligado o tempo todo: os tons em estéreo têm que passar intactos mesmo assim.
    for channel in TONE_CHANNELS {
        state.apply(Command::SetSurround { channel: channel.into(), enabled: true })?;
    }
    // Outros programas que toquem na entrada caem no canal padrão e sujariam a medida.
    let default_channel = state.default_channel.clone();
    for (target, mix) in [
        (MASTER, MixSelection::Stream),
        ("mic", MixSelection::Both),
        (&default_channel, MixSelection::Both),
    ] {
        state.apply(Command::SetMuted { target: target.into(), mix, muted: true })?;
    }
    route_tones(&mut state, TONE_CHANNELS[0])?;
    Ok(state)
}

fn route_tones(state: &mut MixerState, channel: &str) -> Result<(), Box<dyn Error>> {
    let (executable, channel) = ("soak.exe".into(), Some(channel.into()));
    state.apply(Command::RouteApplication { executable, channel })?;
    Ok(())
}

fn set_device(
    state: &mut MixerState,
    role: DeviceRole,
    device: &AudioDevice,
) -> Result<(), Box<dyn Error>> {
    state.apply(Command::SetDevice { role, device: Some(device.id.clone()) })?;
    Ok(())
}

fn find(
    devices: &[AudioDevice],
    direction: DeviceDirection,
    name: &str,
) -> Result<AudioDevice, Box<dyn Error>> {
    devices
        .iter()
        .find(|device| device.direction == direction && device.name.contains(name))
        .cloned()
        .ok_or_else(|| format!("dispositivo não encontrado: {name}").into())
}

/// Grava um segundo e para. Não toca a gravação: ela sairia no volume do geral, audível.
fn check_microphone_test(engine: &WasapiEngine) -> Result<(), Box<dyn Error>> {
    let opened_at = Instant::now();
    while engine.control_microphone_test(MicrophoneTestAction::Record).is_err() {
        if opened_at.elapsed() > Duration::from_secs(5) {
            return Err("o microfone não abriu".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_secs(1));
    let recording = engine.microphone_test();
    engine.control_microphone_test(MicrophoneTestAction::Stop)?;
    std::thread::sleep(Duration::from_millis(200));
    let stopped = engine.microphone_test();
    println!("motor: teste do microfone {recording:?} e depois {stopped:?}");
    // Um segundo é um oitavo da gravação.
    let is_right = recording.phase == MicrophoneTestPhase::Recording
        && (0.09..0.16).contains(&recording.progress)
        && stopped.phase == MicrophoneTestPhase::Idle
        && stopped.has_recording;
    is_right.then_some(()).ok_or_else(|| "o teste do microfone não gravou".into())
}

/// Uma falha precisa aparecer com explicação, e não virar silêncio.
fn check_fails(engine: &WasapiEngine, role: DeviceRole) -> Result<(), Box<dyn Error>> {
    let status = engine.status();
    match status.streams.iter().find(|stream| stream.role == role) {
        Some(stream) if stream.health == StreamHealth::Failed && stream.detail.is_some() => {
            println!("motor: falha esperada em {role:?}: {:?}", stream.detail);
            Ok(())
        }
        other => Err(format!("{role:?} deveria falhar: {other:?}").into()),
    }
}

fn report(engine: &WasapiEngine) {
    let health: Vec<_> = engine
        .status()
        .streams
        .into_iter()
        .map(|it| format!("{:?}={:?}{}", it.role, it.health, it.detail.unwrap_or_default()))
        .collect();
    println!("motor: {}", health.join(" "));
    for application in engine.applications() {
        println!("motor: programa {application:?}");
    }
    let meters = engine.meters();
    let active: Vec<_> = meters.channels.iter().filter(|(_, it)| it.monitor > 0.0).collect();
    println!("motor: picos geral={:?} canais={active:?}", meters.master);
    let diagnostics = engine.diagnostics();
    println!("motor: saídas a seco {:?}", diagnostics.dry_outs);
    for LinkDiagnostics { source, output, underruns, skips, capture_gaps, latency_ms } in
        diagnostics.links
    {
        println!(
            "motor: {source:?} -> {output:?}: faltas={underruns} descartes={skips} \
             perdas={capture_gaps} \
             fila={latency_ms:.1} ms"
        );
    }
}
