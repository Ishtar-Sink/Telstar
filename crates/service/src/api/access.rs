use axum::extract::{Request, State};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;

use super::routes::error;

/// Impede que uma página aberta no navegador controle o mixer: `Origin` denuncia o pedido entre
/// sites, e o `Host` exato barra um domínio alheio apontado para 127.0.0.1 (DNS rebinding).
pub fn restrict(router: Router, port: u16) -> Router {
    router.layer(middleware::from_fn_with_state(port, check))
}

async fn check(State(port): State<u16>, request: Request, next: Next) -> Response {
    if is_allowed(request.headers(), port) {
        next.run(request).await
    } else {
        error(StatusCode::FORBIDDEN, "pedido recusado").into_response()
    }
}

fn is_allowed(headers: &HeaderMap, port: u16) -> bool {
    let mut hosts = headers.get_all(HOST).iter();
    let (Some(host), None) = (hosts.next(), hosts.next()) else {
        return false;
    };
    let is_local = ["127.0.0.1", "localhost"]
        .iter()
        .any(|name| host.as_bytes().eq_ignore_ascii_case(format!("{name}:{port}").as_bytes()));
    is_local && !headers.contains_key(ORIGIN)
}
