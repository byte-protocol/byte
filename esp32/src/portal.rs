//! Settings page over the own hotspot (captive portal).
//!
//! A phone that joins the ESP32's hotspot asks the DHCP server for a DNS server and gets the ESP32 itself
//! (192.168.71.1, the default of the ESP-IDF access point). The small DNS responder here answers *every*
//! name with that address, so the phone's connectivity check (`generate_204`, `hotspot-detect.html`,
//! `connecttest.txt`) lands on the HTTP server below, which answers everything it does not know with a
//! redirect to `http://192.168.71.1/`: the phone shows "sign in to network" and opens the settings page.
//!
//! The HTTP server runs in its own ESP-IDF task. It owns nothing: every request becomes one JSON command line
//! (the same protocol as the serial cable) that is handed to the main loop through a channel; the main loop
//! answers with one JSON value. So the page can do exactly what the cable can do, no second code path.
//!
//! Routes: `GET /` the page, `GET /api/state` everything the page shows, `GET /api/scan` Wi-Fi networks,
//! `POST /api/cmd` one command (`{"cmd":...}`), anything else -> 302 to the page.

use std::net::{Ipv4Addr, UdpSocket};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use esp_idf_svc::http::server::{Configuration, EspHttpServer};
use esp_idf_svc::http::Method;
use esp_idf_svc::io::{EspIOError, Write};
use serde_json::{json, Value};

/// A command from the page for the main loop; `reply` takes the one answer.
pub struct Job {
    pub line: String,
    pub reply: Sender<Value>,
}

/// How long a request waits for the main loop (a Wi-Fi scan takes about 2 s).
const WAIT: Duration = Duration::from_secs(12);
/// At most this many bytes of request body.
const MAX_BODY: usize = 2048;

pub const HTML: &str = include_str!("portal.html");

type Tx = Arc<Mutex<Sender<Job>>>;

fn ask(tx: &Tx, line: String) -> Value {
    let (rtx, rrx) = channel();
    let sent = tx.lock().map(|t| t.send(Job { line, reply: rtx }).is_ok()).unwrap_or(false);
    if !sent {
        return json!({"ok": false, "error": "device busy"});
    }
    rrx.recv_timeout(WAIT).unwrap_or_else(|_| json!({"ok": false, "error": "no answer from the device, try again"}))
}

fn send_json(req: esp_idf_svc::http::server::Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>, v: &Value) -> Result<(), EspIOError> {
    let body = v.to_string();
    let mut r = req.into_response(200, Some("OK"), &[("Content-Type", "application/json"), ("Cache-Control", "no-store")])?;
    r.write_all(body.as_bytes())?;
    Ok(())
}

/// Starts the HTTP server. Returns the server (keep it alive) and the receiver for the main loop.
pub fn start(ip: Ipv4Addr) -> Result<(EspHttpServer<'static>, Receiver<Job>), String> {
    let (tx, rx) = channel::<Job>();
    let tx: Tx = Arc::new(Mutex::new(tx));
    let conf = Configuration { stack_size: 8192, max_open_sockets: 4, uri_match_wildcard: true, ..Default::default() };
    let mut server = EspHttpServer::new(&conf).map_err(|e| format!("http: {e}"))?;
    let home = format!("http://{ip}/");

    server
        .fn_handler::<EspIOError, _>("/", Method::Get, |req| {
            let mut r = req.into_response(200, Some("OK"), &[("Content-Type", "text/html; charset=utf-8"), ("Cache-Control", "no-store")])?;
            r.write_all(HTML.as_bytes())?;
            Ok(())
        })
        .map_err(|e| e.to_string())?;

    let t = tx.clone();
    server
        .fn_handler::<EspIOError, _>("/api/state", Method::Get, move |req| send_json(req, &ask(&t, r#"{"cmd":"portal_state"}"#.into())))
        .map_err(|e| e.to_string())?;

    let t = tx.clone();
    server
        .fn_handler::<EspIOError, _>("/api/scan", Method::Get, move |req| send_json(req, &ask(&t, r#"{"cmd":"scan"}"#.into())))
        .map_err(|e| e.to_string())?;

    let t = tx.clone();
    server
        .fn_handler::<EspIOError, _>("/api/cmd", Method::Post, move |mut req| {
            let mut body = Vec::new();
            let mut buf = [0u8; 256];
            loop {
                let n = req.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&buf[..n]);
                if body.len() > MAX_BODY {
                    return send_json(req, &json!({"ok": false, "error": "too long"}));
                }
            }
            let line = String::from_utf8_lossy(&body).trim().to_string();
            // Only a JSON object with "cmd" is forwarded; a frame (no cmd) is not a thing the page may inject.
            let ok = serde_json::from_str::<Value>(&line).ok().is_some_and(|v| v.get("cmd").is_some());
            if !ok {
                return send_json(req, &json!({"ok": false, "error": "cmd missing"}));
            }
            send_json(req, &ask(&t, line))
        })
        .map_err(|e| e.to_string())?;

    // Everything else (connectivity checks of Android, iOS, Windows; typed addresses) goes to the page.
    let h = home.clone();
    server
        .fn_handler::<EspIOError, _>("/*", Method::Get, move |req| {
            let r = req.into_response(302, Some("Found"), &[("Location", h.as_str()), ("Cache-Control", "no-store")])?;
            drop(r);
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    let h = home.clone();
    server
        .fn_handler::<EspIOError, _>("/*", Method::Post, move |req| {
            let r = req.into_response(302, Some("Found"), &[("Location", h.as_str()), ("Cache-Control", "no-store")])?;
            drop(r);
            Ok(())
        })
        .map_err(|e| e.to_string())?;

    Ok((server, rx))
}

/// Answers every DNS question with the hotspot address (UDP 53, polled from the main loop).
pub struct Dns {
    sock: Option<UdpSocket>,
    ip: [u8; 4],
    pub answered: u32,
}

impl Dns {
    pub fn new(ip: Ipv4Addr) -> Self {
        let sock = UdpSocket::bind(("0.0.0.0", 53)).ok().and_then(|s| s.set_nonblocking(true).ok().map(|_| s));
        Dns { sock, ip: ip.octets(), answered: 0 }
    }

    pub fn running(&self) -> bool {
        self.sock.is_some()
    }

    /// One pass: every waiting query gets an answer. Only A questions get an address; others get "no error,
    /// no answer" so the phone does not wait for AAAA.
    pub fn poll(&mut self) {
        let Some(s) = self.sock.as_ref() else { return };
        let mut buf = [0u8; 512];
        while let Ok((n, from)) = s.recv_from(&mut buf) {
            if n < 12 || buf[2] & 0x80 != 0 {
                continue;
            }
            let qd = u16::from_be_bytes([buf[4], buf[5]]);
            if qd != 1 {
                continue;
            }
            // Walk the question name to find the type.
            let mut i = 12;
            while i < n && buf[i] != 0 {
                if buf[i] & 0xC0 == 0xC0 {
                    i += 1;
                    break;
                }
                i += buf[i] as usize + 1;
            }
            i += 1;
            if i + 4 > n {
                continue;
            }
            let qtype = u16::from_be_bytes([buf[i], buf[i + 1]]);
            let qend = i + 4;
            let mut out = Vec::with_capacity(qend + 16);
            out.extend_from_slice(&buf[..2]);
            out.extend_from_slice(&[0x85, 0x80]); // response, authoritative, recursion available
            out.extend_from_slice(&[0, 1]);
            out.extend_from_slice(&[0, (qtype == 1) as u8]);
            out.extend_from_slice(&[0, 0, 0, 0]);
            out.extend_from_slice(&buf[12..qend]);
            if qtype == 1 {
                out.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0, 30, 0, 4]);
                out.extend_from_slice(&self.ip);
            }
            let _ = s.send_to(&out, from);
            self.answered = self.answered.wrapping_add(1);
        }
    }
}
