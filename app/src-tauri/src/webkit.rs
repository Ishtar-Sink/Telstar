use std::{env, path::Path};

const SWITCH: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

/// Com o driver fechado da NVIDIA, o WebKitGTK pode abrir as janelas em branco ao trocar imagens
/// direto pela placa. Chame antes de criar qualquer linha: isto muda o ambiente do processo.
pub fn avoid_blank_windows() {
    let has_nvidia_driver = Path::new("/proc/driver/nvidia/version").exists();
    if has_nvidia_driver && env::var_os(SWITCH).is_none() {
        env::set_var(SWITCH, "1");
    }
}
