use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use crate::ports::{Health, HealthProbe};

const APP_PORT: u16 = 7417;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const RESPONSE_TIMEOUT: Duration = Duration::from_millis(1_500);
const RESPONSE_LIMIT: usize = 4 * 1024;

/// Consulta `GET /v1/health` do app.
pub struct HttpProbe {
    address: SocketAddr,
}

impl Default for HttpProbe {
    fn default() -> Self {
        Self { address: (Ipv4Addr::LOCALHOST, APP_PORT).into() }
    }
}

impl HealthProbe for HttpProbe {
    fn check(&self) -> Health {
        match request(self.address) {
            Ok(response) => interpret(&response),
            Err(_) => Health::Unreachable,
        }
    }
}

fn request(address: SocketAddr) -> io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
    // O prazo é do pedido inteiro: um app travado poderia soltar um byte por vez.
    let deadline = Instant::now() + RESPONSE_TIMEOUT;
    stream.set_write_timeout(Some(RESPONSE_TIMEOUT))?;
    let request =
        format!("GET /v1/health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes())?;

    let mut response = Vec::new();
    let mut chunk = [0; 512];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(remaining))?;
        match stream.read(&mut chunk)? {
            0 => return Ok(response),
            read => response.extend_from_slice(&chunk[..read]),
        }
        if response.len() > RESPONSE_LIMIT {
            return Err(ErrorKind::InvalidData.into());
        }
    }
}

fn interpret(response: &[u8]) -> Health {
    let audible = std::str::from_utf8(response)
        .ok()
        .and_then(|text| text.split_once("\r\n\r\n"))
        .filter(|(head, _)| head.starts_with("HTTP/1.1 200"))
        .and_then(|(_, body)| serde_json::from_str::<serde_json::Value>(body).ok())
        .and_then(|body| body.get("audible")?.as_bool());
    match audible {
        Some(true) => Health::Audible,
        Some(false) => Health::Silent,
        None => Health::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    fn check_against(answer: &'static str) -> (Health, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            let read = stream.read(&mut request).unwrap();
            stream.write_all(answer.as_bytes()).unwrap();
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        let health = HttpProbe { address }.check();
        (health, server.join().unwrap())
    }

    #[test]
    fn the_answer_is_understood() {
        let ok = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n";
        let audible = format!("{ok}{{\"audible\":true}}").leak();
        let silent = format!("{ok}{{\"audible\":false}}").leak();
        assert_eq!(check_against(audible).0, Health::Audible);
        assert_eq!(check_against(silent).0, Health::Silent);
        assert_eq!(check_against("HTTP/1.1 403 Forbidden\r\n\r\n").0, Health::Unreachable);
        assert_eq!(check_against("SSH-2.0-other\r\n").0, Health::Unreachable);
    }

    #[test]
    fn the_request_passes_the_host_check_of_the_app() {
        let request = check_against("").1;
        assert!(request.starts_with("GET /v1/health HTTP/1.1\r\nHost: 127.0.0.1:"));
    }

    #[test]
    fn a_hung_app_does_not_hold_the_guardian() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let started = Instant::now();
        let probe = HttpProbe { address: listener.local_addr().unwrap() };
        assert_eq!(probe.check(), Health::Unreachable);
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}
