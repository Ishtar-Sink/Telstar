use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{stream, Stream, StreamExt};
use serde_json::{json, Value};
use telstar_core::{
    built_in_presets, AudioApplication, AudioDevice, Command, EqualizerPreset, MixerState,
};
use tokio::sync::broadcast::{self, error::RecvError};

use crate::{CommandOrigin, MixerService};

/// Folga de sobra para o maior comando.
const BODY_LIMIT: usize = 16 * 1024;

type Service = State<Arc<MixerService>>;
type ApiError = (StatusCode, Json<Value>);

pub fn router(service: Arc<MixerService>) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/state", get(state))
        .route("/v1/devices", get(devices))
        .route("/v1/applications", get(applications))
        .route("/v1/equalizer-presets", get(equalizer_presets))
        .route("/v1/commands", post(execute))
        .route("/v1/events", get(events))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(service)
}

pub fn error(status: StatusCode, message: impl ToString) -> ApiError {
    (status, Json(json!({ "error": message.to_string() })))
}

async fn health(State(service): Service) -> Json<Value> {
    Json(json!({ "audible": service.engine().status().is_audible() }))
}

async fn state(State(service): Service) -> Json<MixerState> {
    Json(service.state())
}

async fn devices(State(service): Service) -> Result<Json<Vec<AudioDevice>>, ApiError> {
    // Enumerar pode demorar no driver; fora daqui, não atrasa a resposta de `/v1/health`.
    tokio::task::spawn_blocking(move || service.engine().devices())
        .await
        .map_err(|failure| error(StatusCode::INTERNAL_SERVER_ERROR, failure))?
        .map(Json)
        .map_err(|failure| error(StatusCode::INTERNAL_SERVER_ERROR, failure))
}

async fn applications(State(service): Service) -> Json<Vec<AudioApplication>> {
    Json(service.engine().applications())
}

async fn equalizer_presets() -> Json<Vec<EqualizerPreset>> {
    Json(built_in_presets())
}

async fn execute(
    State(service): Service,
    command: Result<Json<Command>, JsonRejection>,
) -> Result<Json<MixerState>, ApiError> {
    let Json(command) =
        command.map_err(|rejection| error(rejection.status(), rejection.body_text()))?;
    service
        .execute(command, CommandOrigin::Controller)
        .map(Json)
        .map_err(|failure| error(StatusCode::UNPROCESSABLE_ENTITY, failure))
}

async fn events(State(service): Service) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let (current, updates) = service.follow_states();
    let states = stream::once(async { current }).chain(stream::unfold(updates, next_state));
    let events = states.filter_map(|state| async move {
        Event::default()
            .event("state")
            .json_data(&*state)
            .inspect_err(|error| tracing::error!(%error, "estado fora do evento"))
            .ok()
            .map(Ok)
    });
    Sse::new(events).keep_alive(KeepAlive::default())
}

type StateUpdates = broadcast::Receiver<Arc<MixerState>>;

async fn next_state(mut updates: StateUpdates) -> Option<(Arc<MixerState>, StateUpdates)> {
    loop {
        match updates.recv().await {
            Ok(state) => return Some((state, updates)),
            Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => return None,
        }
    }
}
