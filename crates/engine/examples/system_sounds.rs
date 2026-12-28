//! Descobre qual processo do Windows carrega os sons do sistema.
//!
//! `system_sounds [--trigger]`. Escuta os candidatos por até 60 s, enquanto alguém provoca um
//! alerta clássico e uma notificação, e mostra em quais deles cada som apareceu. Sem `--trigger`
//! não emite som nenhum; com ele, provoca os dois. Nenhuma amostra é gravada.

#[cfg(windows)]
mod probe {
    use std::{
        collections::{BTreeMap, HashMap},
        error::Error,
        process::{Child, Command, Stdio},
        sync::{
            atomic::{AtomicBool, Ordering::Relaxed},
            Arc, Mutex, PoisonError,
        },
        thread::JoinHandle,
        time::{Duration, Instant},
    };

    use ::wasapi::{
        AudioClient, DeviceEnumerator, Direction, SampleType, SessionState, StreamMode,
        WasapiError, WaveFormat,
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE},
        System::Diagnostics::{
            Debug::MessageBeep,
            ToolHelp::{
                CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW,
                Process32NextW, MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE,
                TH32CS_SNAPPROCESS,
            },
        },
        UI::WindowsAndMessaging::MB_ICONASTERISK,
    };

    const LISTENING: Duration = Duration::from_secs(60);
    const RESCAN: Duration = Duration::from_secs(1);
    const SESSION_POLL: Duration = Duration::from_millis(20);
    /// Silêncio que separa dois sons.
    const EVENT_GAP: Duration = Duration::from_millis(400);
    /// O som chega à captura depois de a sessão ficar ativa, e a sessão demora a sossegar.
    const TOLERANCE: Duration = Duration::from_millis(300);
    /// Cerca de -100 dBFS: baixo o bastante para um alerta com o volume quase no zero.
    const THRESHOLD: f32 = 1e-5;
    /// Sempre escutados, mesmo antes de carregarem som.
    const KNOWN_HOSTS: [&str; 5] = [
        "taskhostw.exe",
        "shellexperiencehost.exe",
        "explorer.exe",
        "sihost.exe",
        "runtimebroker.exe",
    ];
    const AUDIO_MODULES: [&str; 2] = ["audioses.dll", "playsndsrv.dll"];
    /// Trecho fixo do identificador da sessão de sons do sistema.
    const SYSTEM_SESSION: &str = "#%b{A9EF3FD9-4240-455E-A4D5-F2B3301887B2}";
    const TOAST_SCRIPT: &str = "\
        [void][Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime];\
        $xml=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent(0);\
        $xml.GetElementsByTagName('text').Item(0).InnerText='Teste de som do Telstar';\
        $toast=[Windows.UI.Notifications.ToastNotification]::new($xml);\
        $app='{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe';\
        [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($app).Show($toast)";

    #[derive(Clone)]
    struct Process {
        parent: u32,
        executable: String,
    }

    #[derive(Clone, Copy)]
    struct Event {
        start: Instant,
        end: Instant,
        peak: f32,
    }

    #[derive(Default)]
    struct Timeline(Mutex<Vec<Event>>);

    impl Timeline {
        fn record(&self, now: Instant, peak: f32) {
            let mut events = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            match events.last_mut() {
                Some(event) if now.duration_since(event.end) < EVENT_GAP => {
                    event.end = now;
                    event.peak = event.peak.max(peak);
                }
                _ => events.push(Event { start: now, end: now, peak }),
            }
        }

        fn events(&self) -> Vec<Event> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
        }
    }

    struct Listener {
        process: Process,
        timeline: Arc<Timeline>,
        thread: JoinHandle<Result<(), WasapiError>>,
    }

    pub fn run(trigger: bool) -> Result<(), Box<dyn Error>> {
        let stop = Arc::new(AtomicBool::new(false));
        let system_session = Arc::new(Timeline::default());
        let watcher = {
            let (stop, timeline) = (stop.clone(), system_session.clone());
            std::thread::spawn(move || watch_system_session(&stop, &timeline))
        };
        let mut listeners = BTreeMap::new();
        let started = Instant::now();
        listen_to_new_candidates(&mut listeners, &stop, started);
        println!("Escutando por {} s.", LISTENING.as_secs());
        if !trigger {
            println!(
                "Provoque um alerta clássico e depois uma notificação, com uns 5 s entre eles."
            );
        }

        let mut pending = trigger.then_some([5, 15]).into_iter().flatten().peekable();
        let mut toast = None;
        while started.elapsed() < LISTENING {
            std::thread::sleep(RESCAN);
            listen_to_new_candidates(&mut listeners, &stop, started);
            if pending.next_if(|second| started.elapsed().as_secs() >= *second).is_some() {
                let at = started.elapsed().as_secs_f32();
                if pending.peek().is_some() {
                    println!("{at:6.2} s  provocando o alerta clássico");
                    // SAFETY: a chamada não recebe ponteiros.
                    unsafe { MessageBeep(MB_ICONASTERISK) };
                } else {
                    println!("{at:6.2} s  provocando a notificação");
                    toast = Some(show_toast()?);
                }
            }
        }
        stop.store(true, Relaxed);
        if let Some(mut toast) = toast {
            println!("notificação: {}", toast.wait()?);
        }
        if let Err(error) = watcher.join().map_err(|_| "a vigia da sessão falhou")? {
            println!("Sem a sessão de sons do sistema: {error}");
        }
        report(&system_session.events(), listeners, started);
        Ok(())
    }

    fn show_toast() -> std::io::Result<Child> {
        Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", TOAST_SCRIPT])
            .stdin(Stdio::null())
            .spawn()
    }

    fn report(system: &[Event], listeners: BTreeMap<u32, Listener>, started: Instant) {
        let seconds = |instant: Instant| instant.duration_since(started).as_secs_f32();
        let processes = processes();
        let mut heard = Vec::new();
        println!("\n--- candidatos ---");
        for (id, listener) in listeners {
            let name = &listener.process.executable;
            match listener.thread.join() {
                Ok(Ok(())) => {}
                Ok(Err(error)) => println!("{name} ({id}): não deu para escutar: {error}"),
                Err(_) => println!("{name} ({id}): a escuta falhou"),
            }
            let events = listener.timeline.events();
            println!(
                "{name} ({id}): {} sons; aberto por {}",
                events.len(),
                ancestry(&processes, id)
            );
            heard.extend(events.into_iter().map(|event| (id, name.clone(), event)));
        }

        println!("\n--- sons do sistema no dispositivo padrão ---");
        if system.is_empty() {
            println!("A sessão de sons do sistema não ficou ativa nenhuma vez.");
        }
        for (index, moment) in system.iter().enumerate() {
            let (start, end) = (seconds(moment.start), seconds(moment.end));
            println!("som {}: {start:.2} a {end:.2} s", index + 1);
            let carriers = heard.iter().filter(|(_, _, event)| overlaps(moment, event));
            let mut is_silent = true;
            for (id, name, event) in carriers {
                is_silent = false;
                println!(
                    "  {name} ({id}) a partir de {:.2} s, {}",
                    seconds(event.start),
                    level(event.peak)
                );
            }
            if is_silent {
                println!("  nenhum candidato carregou este som");
            }
        }

        // Um programa que tocava ao mesmo tempo também aparece acima; aqui dá para reconhecê-lo.
        println!("\n--- tudo o que foi ouvido ---");
        for (id, name, event) in &heard {
            let (start, end) = (seconds(event.start), seconds(event.end));
            println!("{name} ({id}): {start:.2} a {end:.2} s, {}", level(event.peak));
        }
        println!("\nA captura inclui os filhos: se pai e filho aparecem, quem toca é o filho.");
    }

    fn overlaps(moment: &Event, event: &Event) -> bool {
        event.start <= moment.end + TOLERANCE && event.end + TOLERANCE >= moment.start
    }

    fn level(peak: f32) -> String {
        format!("pico de {:.0} dBFS", 20.0 * peak.log10())
    }

    fn ancestry(processes: &HashMap<u32, Process>, id: u32) -> String {
        let mut names = Vec::new();
        let mut current = id;
        // O Windows reaproveita números, então a cadeia pode fechar um ciclo.
        while let Some(parent) = processes.get(&current).map(|process| process.parent) {
            let Some(process) = processes.get(&parent).filter(|_| names.len() < 8 && parent != 0)
            else {
                break;
            };
            names.push(format!("{} ({parent})", process.executable));
            current = parent;
        }
        if names.is_empty() {
            "processo já encerrado".into()
        } else {
            names.join(" < ")
        }
    }

    fn listen_to_new_candidates(
        listeners: &mut BTreeMap<u32, Listener>,
        stop: &Arc<AtomicBool>,
        started: Instant,
    ) {
        for (id, process) in processes() {
            if listeners.contains_key(&id) || !is_candidate(id, &process) {
                continue;
            }
            let at = started.elapsed().as_secs_f32();
            println!("{at:6.2} s  escutando {} ({id})", process.executable);
            let timeline = Arc::new(Timeline::default());
            let (stop, recorded) = (stop.clone(), timeline.clone());
            let thread = std::thread::spawn(move || listen(id, &stop, &recorded));
            listeners.insert(id, Listener { process, timeline, thread });
        }
    }

    /// Este próprio processo conta: o alerta pode sair por quem o pediu.
    fn is_candidate(id: u32, process: &Process) -> bool {
        id == std::process::id()
            || KNOWN_HOSTS.contains(&process.executable.as_str())
            || loads_audio(id)
    }

    fn listen(process: u32, stop: &AtomicBool, timeline: &Timeline) -> Result<(), WasapiError> {
        windows_core::init_mta()?;
        let mut client = AudioClient::new_application_loopback_client(process, true).join()?;
        let format = WaveFormat::new(32, 32, SampleType::Float, 48_000, 2, None);
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };
        client.initialize_client(&format, Direction::Capture, mode, None)?;
        let ready = client.set_get_eventhandle()?;
        let reader = client.get_audiocaptureclient()?;
        client.start_stream()?;
        let mut bytes = vec![0; 48_000 * 8];
        while !stop.load(Relaxed) {
            let _ = ready.wait_for_event(100);
            while reader.get_next_packet_size()?.unwrap_or(0) > 0 {
                let (count, _) = reader.read_from_device(&mut bytes)?;
                let peak = bytes[..count as usize * 8]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|sample| f32::from_le_bytes(*sample).abs())
                    .fold(0.0, f32::max);
                if peak > THRESHOLD {
                    timeline.record(Instant::now(), peak);
                }
            }
        }
        Ok(())
    }

    /// Diz quando o Windows tocou um som do sistema, sem depender de quem o tocou.
    fn watch_system_session(stop: &AtomicBool, timeline: &Timeline) -> Result<(), WasapiError> {
        windows_core::init_mta()?;
        let device = DeviceEnumerator::new()?.get_default_device(Direction::Render)?;
        println!("Dispositivo padrão: {}", device.get_friendlyname()?);
        let manager = device.get_iaudiosessionmanager()?;
        while !stop.load(Relaxed) {
            let sessions = manager.get_audiosessionenumerator()?;
            for index in 0..sessions.get_count()? {
                // Uma sessão pode acabar no meio da listagem; as outras continuam valendo.
                let Ok(session) = sessions.get_session(index) else { continue };
                let is_system =
                    session.get_session_identifier().is_ok_and(|id| id.contains(SYSTEM_SESSION));
                if is_system && matches!(session.get_state(), Ok(SessionState::Active)) {
                    timeline.record(Instant::now(), 0.0);
                }
            }
            std::thread::sleep(SESSION_POLL);
        }
        Ok(())
    }

    /// Fecha o identificador ao sair de escopo.
    struct Snapshot(HANDLE);

    impl Snapshot {
        fn take(flags: u32, process: u32) -> Option<Self> {
            // SAFETY: a chamada não recebe ponteiros; o resultado inválido é tratado.
            let handle = unsafe { CreateToolhelp32Snapshot(flags, process) };
            (handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
        }
    }

    impl Drop for Snapshot {
        fn drop(&mut self) {
            // SAFETY: o identificador é válido, pertence só a este valor e é fechado uma única vez.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn processes() -> HashMap<u32, Process> {
        let mut found = HashMap::new();
        let Some(snapshot) = Snapshot::take(TH32CS_SNAPPROCESS, 0) else { return found };
        let mut entry =
            PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        // SAFETY: o retrato está aberto e `entry` tem `dwSize` preenchido, como a API exige.
        let mut has_entry = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
        while has_entry {
            let executable = from_wide(&entry.szExeFile);
            found.insert(
                entry.th32ProcessID,
                Process { parent: entry.th32ParentProcessID, executable },
            );
            // SAFETY: as mesmas condições da primeira leitura.
            has_entry = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
        }
        found
    }

    /// Um processo protegido não deixa ler seus módulos e fica de fora.
    fn loads_audio(process: u32) -> bool {
        // Zero significaria o próprio processo.
        if process == 0 {
            return false;
        }
        let Some(snapshot) = Snapshot::take(TH32CS_SNAPMODULE, process) else { return false };
        let mut entry =
            MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
        // SAFETY: o retrato está aberto e `entry` tem `dwSize` preenchido, como a API exige.
        let mut has_entry = unsafe { Module32FirstW(snapshot.0, &mut entry) } != 0;
        while has_entry {
            if AUDIO_MODULES.contains(&from_wide(&entry.szModule).as_str()) {
                return true;
            }
            // SAFETY: as mesmas condições da primeira leitura.
            has_entry = unsafe { Module32NextW(snapshot.0, &mut entry) } != 0;
        }
        false
    }

    fn from_wide(text: &[u16]) -> String {
        let end = text.iter().position(|unit| *unit == 0).unwrap_or(text.len());
        String::from_utf16_lossy(&text[..end]).to_lowercase()
    }
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    windows_core::init_mta()?;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => probe::run(false),
        ["--trigger"] => probe::run(true),
        _ => Err("uso: system_sounds [--trigger]".into()),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Este teste usa processos e dispositivos de som do Windows.");
}
