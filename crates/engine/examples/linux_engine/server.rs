//! O servidor de som da prova e os programas que tocam e gravam nele.
//!
//! A pasta temporária deve ficar na memória: com o disco ocupado, o WirePlumber para por alguns
//! segundos ao gravar os ajustes dele e não liga ninguém nesse tempo.

use std::{
    env,
    error::Error,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

/// Em quadros, a mesma que o motor pede.
const LATENCY: &str = "480";
const START_LIMIT: Duration = Duration::from_secs(15);
const RECORDING_ATTEMPTS: usize = 5;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Um processo aberto pela prova, encerrado junto com ela.
pub struct Process(Child);

impl Process {
    fn spawn(command: &mut Command) -> Outcome<Self> {
        let quiet = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        Ok(Self(quiet.spawn().map_err(|error| format!("{:?}: {error}", quiet.get_program()))?))
    }

    /// Pede para encerrar, para que uma gravação feche o arquivo dela.
    pub fn finish(mut self) -> Outcome<()> {
        Command::new("kill").args(["-INT", &self.0.id().to_string()]).status()?;
        self.0.wait()?;
        Ok(())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub struct Server {
    folder: PathBuf,
    /// O gerente de sessão fecha antes do servidor.
    daemons: Vec<Process>,
}

impl Server {
    /// Muda as variáveis de ambiente do processo: chame antes de criar qualquer linha.
    pub fn start() -> Outcome<Self> {
        let folder = env::temp_dir().join(format!("telstar-proof-{}", std::process::id()));
        fs::create_dir_all(&folder)?;
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700))?;
        for name in ["XDG_RUNTIME_DIR", "PIPEWIRE_RUNTIME_DIR", "XDG_STATE_HOME"] {
            env::set_var(name, &folder);
        }
        env::remove_var("PIPEWIRE_REMOTE");
        let mut server = Self { folder, daemons: Vec::new() };
        server.resume()?;
        Ok(server)
    }

    pub fn stop(&mut self) {
        while let Some(daemon) = self.daemons.pop() {
            drop(daemon);
        }
    }

    pub fn resume(&mut self) -> Outcome<()> {
        self.daemons.push(Process::spawn(&mut Command::new("pipewire"))?);
        let start = Instant::now();
        while run("pw-cli", &["info", "0"]).is_err() {
            if start.elapsed() > START_LIMIT {
                return Err("o PipeWire não iniciou".into());
            }
            sleep(Duration::from_millis(50));
        }
        self.daemons.push(Process::spawn(&mut Command::new("wireplumber"))?);
        sleep(Duration::from_millis(1_500));
        // Numa máquina virtual, o PipeWire não aceita blocos menores que 21 ms.
        let block = ["-n", "settings", "0", "clock.min-quantum", "32"];
        run("pw-metadata", &block).map(drop)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// Uma saída sem som, no lugar do fone.
    pub fn add_output(&self, name: &str) -> Outcome<()> {
        let properties = format!(
            "{{ factory.name=support.null-audio-sink node.name={name} node.description={name} \
             media.class=Audio/Sink object.linger=true audio.position=[FL FR] }}"
        );
        run("pw-cli", &["create-node", "adapter", &properties]).map(drop)
    }

    pub fn remove_node(&self, name: &str) -> Outcome<()> {
        let id = self.node_id(name)?.ok_or("nó não encontrado")?;
        run("pw-cli", &["destroy", &id]).map(drop)
    }

    pub fn node_id(&self, name: &str) -> Outcome<Option<String>> {
        let nodes = run("pw-cli", &["ls", "Node"])?;
        let (mut id, wanted) = (None, format!("node.name = \"{name}\""));
        for line in nodes.lines().map(str::trim) {
            if let Some(rest) = line.strip_prefix("id ") {
                id = rest.split(',').next().map(String::from);
            } else if line == wanted {
                return Ok(id);
            }
        }
        Ok(None)
    }

    /// Abre `pw-cat` com o nome de outro programa, que é como o motor o reconhece.
    pub fn play(&self, program: &str, target: &str, file: &Path) -> Outcome<Process> {
        let executable = self.path(program);
        if !executable.exists() {
            fs::copy("/usr/bin/pw-cat", &executable)?;
        }
        Process::spawn(
            Command::new(executable)
                .args(["--playback", "--latency", LATENCY, "--target", target])
                .arg(file),
        )
    }

    /// Um programa que é o próprio microfone.
    pub fn add_microphone(&self, name: &str, file: &Path) -> Outcome<Process> {
        let properties =
            format!("{{ media.class=Audio/Source node.name={name} node.want-driver=true }}");
        Process::spawn(
            Command::new("pw-cat")
                .args(["--playback", "--target", "0", "-P", &properties])
                .arg(file),
        )
    }

    /// Grava `file` com `name` como nome do fluxo. Volta quando ele já está ligado.
    pub fn record(&self, name: &str, source: Source, file: &Path) -> Outcome<Process> {
        for _ in 0..RECORDING_ATTEMPTS {
            let capture =
                if matches!(source, Source::Output(_)) { "stream.capture.sink=true" } else { "" };
            let target = match source {
                Source::Input(target) | Source::Output(target) => target,
                Source::Unlinked => "0",
            };
            let recorder = Process::spawn(
                Command::new("pw-cat")
                    .args([
                        "--record",
                        "--latency",
                        LATENCY,
                        "--rate",
                        "48000",
                        "--channels",
                        "2",
                        "--format",
                        "s16",
                    ])
                    .args(["--target", target, "-P", &format!("{{ node.name={name} {capture} }}")])
                    .arg(file),
            )?;
            sleep(Duration::from_millis(500));
            if matches!(source, Source::Unlinked) || self.is_linked(name)? {
                return Ok(recorder);
            }
            println!("  (gravador {name} não foi ligado; tentando de novo)");
        }
        Err(format!("o gravador {name} não foi ligado").into())
    }

    pub fn link(&self, output: &str, input: &str) -> Outcome<()> {
        run("pw-link", &[output, input]).map(drop)
    }

    fn is_linked(&self, name: &str) -> Outcome<bool> {
        let links = run("pw-link", &["-l"])?;
        let port = format!("{name}:");
        let mut lines = links.lines().peekable();
        while let Some(line) = lines.next() {
            let is_followed = lines.peek().is_some_and(|next| next.starts_with(' '));
            if line.starts_with(&port) && is_followed {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

pub enum Source<'a> {
    /// Uma entrada, como o OBS e o Discord gravam.
    Input(&'a str),
    /// O que toca numa saída.
    Output(&'a str),
    /// Nada, até alguém ligar algo.
    Unlinked,
}

fn run(program: &str, arguments: &[&str]) -> Outcome<String> {
    let output = Command::new(program).args(arguments).output()?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{program} {arguments:?}: {reason}").into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
