//! Diagnóstico só de leitura: mostra o que o vigia enxerga, sem mudar volume nem saída padrão.

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use guardian::health::HttpProbe;
    use guardian::ports::{AudioEndpoints, HealthProbe, Role};
    use guardian::windows::endpoints::{ComGuard, CoreAudio};
    use guardian::windows::policy_config::PolicyConfig;

    let _com = ComGuard::new()?;
    for output in CoreAudio.active_outputs()? {
        println!("{output:?} {:?}", CoreAudio.volume(&output.id)?);
    }
    for role in Role::ALL {
        println!("{role:?}: {:?}", CoreAudio.default_output(role)?);
    }
    let policy = PolicyConfig::new().map(|_| "disponível");
    println!("IPolicyConfig: {policy:?}");
    println!("saúde do app: {:?}", HttpProbe::default().check());
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    println!("Só funciona no Windows.");
}
