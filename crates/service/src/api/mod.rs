//! API HTTP local, usada pelo controlador e pelo vigia. O contrato está em `docs/arquitetura.md`.

mod access;
mod routes;

use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use axum::Router;
use tokio::runtime::{self, Runtime};
use tokio::sync::oneshot;

use crate::MixerService;

pub const DEFAULT_PORT: u16 = 7417;

pub fn default_address() -> SocketAddr {
    (Ipv4Addr::LOCALHOST, DEFAULT_PORT).into()
}

/// Servidor no ar enquanto este valor existir.
pub struct ApiServer {
    address: SocketAddr,
    shutdown: Option<oneshot::Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl ApiServer {
    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for ApiServer {
    fn drop(&mut self) {
        self.shutdown.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Falha na hora se a porta estiver em uso. Não exige um runtime assíncrono de quem chama.
pub fn serve(service: Arc<MixerService>, address: SocketAddr) -> io::Result<ApiServer> {
    if !address.ip().is_loopback() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "a API só atende nesta máquina"));
    }
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    let address = listener.local_addr()?;
    let runtime = runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("telstar-api")
        .enable_all()
        .build()?;
    let listener = {
        let _context = runtime.enter();
        tokio::net::TcpListener::from_std(listener)?
    };
    let router = access::restrict(routes::router(service), address.port());
    let (shutdown, stopped) = oneshot::channel();
    let worker = thread::Builder::new()
        .name("telstar-api-main".into())
        .spawn(move || run(runtime, listener, router, stopped))?;
    Ok(ApiServer { address, shutdown: Some(shutdown), worker: Some(worker) })
}

fn run(
    runtime: Runtime,
    listener: tokio::net::TcpListener,
    router: Router,
    stopped: oneshot::Receiver<()>,
) {
    // Sem encerramento gracioso: um `/v1/events` aberto nunca termina e prenderia a saída do app.
    runtime.block_on(async {
        tokio::select! {
            result = axum::serve(listener, router) => {
                if let Err(error) = result {
                    tracing::error!(%error, "a API parou");
                }
            }
            _ = stopped => {}
        }
    });
    runtime.shutdown_background();
}
