mod support;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use support::Fixture;
use telstar_core::{
    built_in_presets, Command, DeviceRole, EqualizerPreset, MixSelection, MixerState, MASTER,
};
use telstar_service::api::{self, ApiServer};
use telstar_service::{CommandOrigin, ServiceEvent};

struct Api {
    fixture: Fixture,
    server: ApiServer,
}

struct Response {
    status: u16,
    body: String,
}

impl Response {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }
}

impl Api {
    fn new() -> Self {
        let fixture = Fixture::new();
        let any_port = SocketAddr::from(([127, 0, 0, 1], 0));
        let server = api::serve(fixture.service.clone(), any_port).unwrap();
        Self { fixture, server }
    }

    fn host(&self) -> String {
        self.server.address().to_string()
    }

    fn open(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> TcpStream {
        let mut stream = TcpStream::connect(self.server.address()).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut request = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
        for (name, value) in headers {
            request += &format!("{name}: {value}\r\n");
        }
        request += &format!("Content-Length: {}\r\n\r\n{body}", body.len());
        stream.write_all(request.as_bytes()).unwrap();
        stream
    }

    fn send(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Response {
        let mut text = String::new();
        self.open(method, path, headers, body).read_to_string(&mut text).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        Response { status: head.split(' ').nth(1).unwrap().parse().unwrap(), body: body.into() }
    }

    fn get(&self, path: &str) -> Response {
        self.send("GET", path, &[("Host", &self.host())], "")
    }

    fn post_command(&self, body: &str) -> Response {
        let host = self.host();
        let headers = [("Host", host.as_str()), ("Content-Type", "application/json")];
        self.send("POST", "/v1/commands", &headers, body)
    }
}

#[test]
fn the_default_address_is_the_documented_one() {
    assert_eq!(api::default_address().to_string(), "127.0.0.1:7417");
}

#[test]
fn health_needs_the_sink_and_the_monitor() {
    let api = Api::new();
    assert_eq!(api.get("/v1/health").json(), json!({"audible": false}));

    *api.fixture.engine.running.lock().unwrap() = vec![DeviceRole::Sink, DeviceRole::Monitor];
    let response = api.get("/v1/health");
    assert_eq!(response.status, 200);
    assert_eq!(response.json(), json!({"audible": true}));
}

#[test]
fn state_devices_and_applications_are_served() {
    let api = Api::new();
    let state: MixerState = serde_json::from_str(&api.get("/v1/state").body).unwrap();
    assert_eq!(state, MixerState::default());
    assert_eq!(
        api.get("/v1/devices").json(),
        json!([{
            "id": "speakers",
            "name": "Caixas",
            "direction": "output",
            "headphones": false,
            "channels": 2
        }])
    );
    assert_eq!(
        api.get("/v1/applications").json(),
        json!([{"executable": "discord.exe", "displayName": "Discord", "active": true}])
    );
}

#[test]
fn the_ready_equalizer_presets_are_served() {
    let response = Api::new().get("/v1/equalizer-presets");
    assert_eq!(response.status, 200);
    let presets: Vec<EqualizerPreset> = serde_json::from_str(&response.body).unwrap();
    assert_eq!(presets, built_in_presets());
}

#[test]
fn an_engine_failure_is_reported() {
    let api = Api::new();
    *api.fixture.engine.devices_fail.lock().unwrap() = true;
    let response = api.get("/v1/devices");
    assert_eq!(response.status, 500);
    assert_eq!(response.json(), json!({"error": "sem acesso ao áudio"}));
}

#[test]
fn a_command_answers_with_the_new_state_and_shows_the_level() {
    let api = Api::new();
    let events = api.fixture.service.subscribe();
    let response =
        api.post_command(r#"{"type":"setVolume","target":"media","mix":"monitor","volume":0.25}"#);

    assert_eq!(response.status, 200);
    let state: MixerState = serde_json::from_str(&response.body).unwrap();
    assert_eq!(state, api.fixture.service.state());
    assert_eq!(state.channel("media").unwrap().levels.monitor.volume(), 0.25);
    assert!(events.try_iter().any(|event| matches!(event, ServiceEvent::LevelFeedback(_))));
}

#[test]
fn a_broken_rule_is_422_with_the_reason() {
    let api = Api::new();
    let response = api.post_command(r#"{"type":"removeChannel","id":"mic"}"#);
    assert_eq!(response.status, 422);
    assert_eq!(response.json(), json!({"error": "o canal mic não pode ser removido"}));
}

#[test]
fn malformed_and_oversized_bodies_are_refused_with_json() {
    let api = Api::new();
    let oversized = format!(r#"{{"type":"{}"}}"#, "x".repeat(64 * 1024));
    for (body, status) in [("{", 400), (r#"{"type":"explode"}"#, 422), (&oversized, 413)] {
        let response = api.post_command(body);
        assert_eq!(response.status, status);
        assert!(response.json()["error"].is_string());
    }
}

#[test]
fn a_foreign_host_is_forbidden_on_every_route() {
    let api = Api::new();
    let port = api.server.address().port();
    let wrong_port = format!("127.0.0.1:{}", port.wrapping_add(1));
    let foreign = format!("evil.example:{port}");
    for host in ["127.0.0.1", "localhost", &wrong_port, &foreign] {
        for (method, path) in [
            ("GET", "/v1/health"),
            ("GET", "/v1/state"),
            ("GET", "/v1/devices"),
            ("GET", "/v1/equalizer-presets"),
            ("GET", "/v1/events"),
            ("POST", "/v1/commands"),
            ("GET", "/nope"),
        ] {
            let response = api.send(method, path, &[("Host", host)], "");
            assert_eq!(response.status, 403, "{host} {path}");
        }
    }
}

#[test]
fn localhost_is_accepted() {
    let api = Api::new();
    let host = format!("localhost:{}", api.server.address().port());
    assert_eq!(api.send("GET", "/v1/state", &[("Host", &host)], "").status, 200);
}

#[test]
fn any_origin_is_forbidden() {
    let api = Api::new();
    let host = api.host();
    let own = format!("http://{host}");
    for origin in ["https://evil.example", "null", &own] {
        let headers = [("Host", host.as_str()), ("Origin", origin)];
        assert_eq!(api.send("GET", "/v1/state", &headers, "").status, 403);
    }
}

#[test]
fn an_unknown_route_is_404() {
    assert_eq!(Api::new().get("/v2/state").status, 404);
}

#[test]
fn events_start_with_the_state_and_follow_each_change() {
    let api = Api::new();
    let stream = api.open("GET", "/v1/events", &[("Host", &api.host())], "");
    let mut lines = BufReader::new(stream).lines().map(Result::unwrap);
    let mut next_state = || -> MixerState {
        assert!(lines.any(|line| line == "event: state"));
        let data = lines.find(|line| line.starts_with("data: ")).unwrap();
        serde_json::from_str(&data["data: ".len()..]).unwrap()
    };
    assert_eq!(next_state(), MixerState::default());

    for volume in [0.1, 0.2] {
        let command = Command::SetVolume { target: MASTER.into(), mix: MixSelection::Both, volume };
        api.fixture.service.execute(command, CommandOrigin::Interface).unwrap();
        assert_eq!(next_state().master.stream.volume(), volume);
    }
}

#[test]
fn a_taken_port_is_an_error() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let service = Fixture::new().service;
    assert!(api::serve(service, taken.local_addr().unwrap()).is_err());
}

#[test]
fn only_this_machine_can_be_served() {
    let everywhere = SocketAddr::from(([0, 0, 0, 0], 0));
    assert!(api::serve(Fixture::new().service, everywhere).is_err());
}

#[test]
fn dropping_the_server_frees_the_port_even_with_a_client_listening() {
    let api = Api::new();
    let address = api.server.address();
    let _client = api.open("GET", "/v1/events", &[("Host", &api.host())], "");
    let started = Instant::now();
    drop(api);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(TcpStream::connect(address).is_err());
}
