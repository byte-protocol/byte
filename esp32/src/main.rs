//! BYTE collector for the ESP32 (without a chip): accepts receipts, keeps them in flash and hands
//! them over later to the owner's vault. It cannot spend anything.
//!
//! All rules come from `byte_core` (`Wallet::collector`, `Node::accept_receipt`,
//! `Node::hand_over_collection`); this file holds only the shell: the serial line interface
//! (one JSON line per command, one JSON line per reply), the flash storage and the main loop.
//!
//! Commands: init, status, accept, hand_over, hand_over_done, pay (must fail); ways to connect
//! (`ways.rs`): ways, way, wifi_sta, scan, send, frames; settings (`ways.rs`, settings page `portal.rs`):
//! name, relay, hotspot, join, portal_state, unlock, restart, factory_reset.
//!
//! Three origins of a command:
//! - cable (USB serial): everything;
//! - hotspot TCP 8481: only status, ways and accept (a relay client is not the owner);
//! - settings page (HTTP on the hotspot): reading always; changing only while the device is unlocked,
//!   that is 15 minutes after power-on or after a press of the BOOT button (anyone near an open hotspot
//!   can open the page; only someone who can touch the device may change it).
//!
//! Safety rules of this shell (SECURITY_REVIEW F5):
//! - the headline sum on the display and `sum` in `status` count only receipts from a confirmed chip (or the
//!   genesis); receipts without a chip are stored but shown as "not paid yet" and reported as `sum_unchecked`;
//! - `hand_over` only reads the collection; it is deleted with `hand_over_done` once the owner has stored it
//!   (a cable glitch or a host that does not store the answer no longer destroys money in transit);
//! - `init` is refused while receipts are stored (hand over first), so a stranger at the serial port cannot wipe them;
//! - `factory_reset` never touches the receipts or the owner setup; it forgets the ways, the Wi-Fi, the name and the relay.

mod display;
mod images;
mod portal;
mod ways;

use std::time::{Duration, Instant};

use byte_core::balance::{Genesis, Receipt};
use byte_core::crypto::{KeySet, NodeId};
use byte_core::node::{Delivery, Node, Wallet};
use byte_core::transport::{Address, RouteInfo, Transport};
use byte_core::Error;
use display::Display;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::uart::{config::Config, UartDriver};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ways::Ways;

/// The collector first talks only over the serial interface; a radio/Wi-Fi route is added
/// later as another `Transport`, without a protocol change.
struct NoRoute;

impl Transport for NoRoute {
    fn info(&self) -> RouteInfo {
        RouteInfo { kind: "serial", mtu: 1024, bits_per_s: 115_200, reliable: true, ordered: true, proof_level: 0 }
    }
    fn own_address(&self) -> Address {
        "uart:0".into()
    }
    fn send(&mut self, _to: &Address, _frame: Vec<u8>) -> Result<(), Error> {
        Err(Error::Transport("no radio route"))
    }
    fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        None
    }
}

/// This many surely fit into the NVS area (a receipt with a credential is about 1.5 KB as JSON).
const MAX_RECEIPTS: usize = 8;
const MAX_LINE: usize = 16 * 1024;
/// The settings page may change things this long after power-on or a BOOT press.
const UNLOCK_FOR: Duration = Duration::from_secs(15 * 60);

#[derive(Serialize, Deserialize)]
struct Setup {
    owner: NodeId,
    genesis: Genesis,
}

struct Collector {
    node: Node,
    setup: Setup,
    /// Copy of the collected receipts for the flash (the core hands them out only as a whole).
    collected: Vec<Receipt>,
}

impl Collector {
    fn new(setup: Setup) -> Self {
        let wallet = Wallet::collector(setup.owner);
        let node = Node::new(KeySet::new(), wallet, setup.genesis.clone(), Box::new(NoRoute));
        Collector { node, setup, collected: vec![] }
    }

    /// (sum from a confirmed chip or the genesis, sum without a chip). Only the first one is money offline.
    fn sums(&self) -> (u128, u128) {
        let (mut checked, mut unchecked) = (0u128, 0u128);
        for q in &self.collected {
            if matches!(q.with_chip(&self.setup.genesis), Ok(true)) {
                checked = checked.saturating_add(q.amount);
            } else {
                unchecked = unchecked.saturating_add(q.amount);
            }
        }
        (checked, unchecked)
    }
}

fn save(nvs: &mut EspNvs<NvsDefault>, s: &Collector) -> Result<(), String> {
    let cfg = serde_json::to_vec(&s.setup).map_err(|e| e.to_string())?;
    let col = serde_json::to_vec(&s.collected).map_err(|e| e.to_string())?;
    nvs.set_blob("cfg", &cfg).map_err(|e| format!("flash: {e}"))?;
    nvs.set_blob("collection", &col).map_err(|e| format!("flash: {e}"))?;
    Ok(())
}

fn blob(nvs: &EspNvs<NvsDefault>, name: &str) -> Option<Vec<u8>> {
    let n = nvs.blob_len(name).ok()??;
    let mut buf = vec![0u8; n];
    nvs.get_blob(name, &mut buf).ok()??;
    Some(buf)
}

/// After power-on: read the setup and present every stored receipt to the core once more
/// for checking (what the flash returns is not trusted unchecked).
fn load(nvs: &EspNvs<NvsDefault>) -> Option<Collector> {
    let setup: Setup = serde_json::from_slice(&blob(nvs, "cfg")?).ok()?;
    let mut s = Collector::new(setup);
    let old: Vec<Receipt> = blob(nvs, "collection").and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    for q in old {
        if s.node.accept_receipt(q.clone()).is_ok() {
            s.collected.push(q);
        }
    }
    Some(s)
}

/// Where a command comes from.
#[derive(Clone, Copy, PartialEq)]
enum Origin {
    Cable,
    Hotspot,
    Portal,
}

/// Commands a client of the hotspot may send (the rest needs the cable: setup, hand over, switching ways).
const REMOTE: &[&str] = &["status", "ways", "accept"];
/// Commands the settings page may send; the ones in PORTAL_WRITE only while unlocked.
const PORTAL: &[&str] = &["status", "ways", "scan", "portal_state", "way", "wifi_sta", "join", "name", "relay", "hotspot", "restart", "factory_reset"];
const PORTAL_WRITE: &[&str] = &["way", "wifi_sta", "join", "name", "relay", "hotspot", "restart", "factory_reset"];

/// Everything the main loop owns.
struct Shell {
    nvs: EspNvs<NvsDefault>,
    collector: Option<Collector>,
    disp: Display,
    ways: Ways,
    booted: Instant,
    unlocked_until: Instant,
    /// A restart was asked for; it happens after the reply went out.
    restart_at: Option<Instant>,
    dns: Option<portal::Dns>,
    portal_ok: Option<String>,
}

impl Shell {
    fn unlocked(&self) -> bool {
        Instant::now() < self.unlocked_until
    }

    fn unlock(&mut self) {
        self.unlocked_until = Instant::now() + UNLOCK_FOR;
    }

    fn handle(&mut self, line: &str, origin: Origin) -> Value {
        if origin == Origin::Cable {
            self.disp.command();
            self.ways.serial_seen = Some(Instant::now());
        }
        let v: Value = serde_json::from_str(line).unwrap_or_default();
        let cmd = v["cmd"].as_str().unwrap_or("").to_string();
        let reply = match cmd.as_str() {
            _ if origin == Origin::Hotspot && !REMOTE.contains(&cmd.as_str()) => json!({"ok": false, "error": "only over the cable", "remote": REMOTE}),
            _ if origin == Origin::Portal && !PORTAL.contains(&cmd.as_str()) => json!({"ok": false, "error": "not on the settings page", "portal": PORTAL}),
            _ if origin == Origin::Portal && PORTAL_WRITE.contains(&cmd.as_str()) && !self.unlocked() => {
                json!({"ok": false, "error": "locked: press the BOOT button on the device (or power it on again)", "locked": true})
            }
            "ways" => self.ways.list(),
            "way" => match (v["id"].as_str(), v["on"].as_bool()) {
                (Some(id), Some(on)) => self.ways.switch(&mut self.nvs, id, on),
                _ => json!({"ok": false, "error": "way needs id and on"}),
            },
            "wifi_sta" => self.ways.set_sta(&mut self.nvs, v["ssid"].as_str().unwrap_or(""), v["pass"].as_str().unwrap_or("")),
            "join" => match v["ssid"].as_str() {
                Some(s) => self.ways.join(&mut self.nvs, s),
                None => json!({"ok": false, "error": "join needs ssid"}),
            },
            "send" => match v["data"].as_str() {
                Some(d) => json!({"ok": true, "sent": self.ways.send(d, None)}),
                None => json!({"ok": false, "error": "send needs data"}),
            },
            "frames" => self.ways.frames(),
            "scan" => self.ways.scan(),
            "name" => self.ways.set_name(&mut self.nvs, v["name"].as_str().unwrap_or("")),
            "relay" => self.ways.set_relay(&mut self.nvs, v["on"].as_bool(), v["free"].as_bool(), v["markup"].as_u64()),
            "hotspot" => match v["open"].as_bool() {
                Some(o) => self.ways.set_hotspot_open(&mut self.nvs, o),
                None => json!({"ok": false, "error": "hotspot needs open"}),
            },
            "unlock" => {
                self.unlock();
                json!({"ok": true, "unlocked_for_s": UNLOCK_FOR.as_secs()})
            }
            "portal_state" => self.portal_state(),
            "restart" => {
                self.restart_at = Some(Instant::now() + Duration::from_millis(400));
                json!({"ok": true, "restart": true})
            }
            "factory_reset" => match self.ways.factory_reset(&mut self.nvs) {
                Ok(()) => {
                    self.restart_at = Some(Instant::now() + Duration::from_millis(400));
                    json!({"ok": true, "restart": true, "kept": "receipts and owner setup"})
                }
                Err(e) => json!({"ok": false, "error": e}),
            },
            _ => self.handle_raw(line),
        };
        self.disp.ways(self.ways.strip(), self.ways.radio_on(), self.ways.radio_peers());
        if let Some(s) = self.collector.as_ref() {
            self.disp.state(s.collected.len(), s.sums().0.to_string());
        }
        self.disp.draw(false);
        reply
    }

    /// Everything the settings page shows, in one answer.
    fn portal_state(&mut self) -> Value {
        let ways = self.ways.list();
        let collector = match &self.collector {
            None => json!({"configured": false}),
            Some(s) => {
                let (checked, unchecked) = s.sums();
                json!({"configured": true, "count": s.collected.len(), "sum": checked.to_string(), "sum_unchecked": unchecked.to_string(), "max": MAX_RECEIPTS})
            }
        };
        let left = self.unlocked_until.saturating_duration_since(Instant::now()).as_secs();
        json!({
            "ok": true, "version": env!("BYTE_VERSION"), "id": self.ways.id, "id4": self.ways.id[..4].to_uppercase(),
            "name": self.ways.settings.name, "ssid": self.ways.ssid,
            "unlocked": left > 0, "unlock_left_s": left, "uptime_s": self.booted.elapsed().as_secs(),
            "free_heap": unsafe { esp_idf_svc::sys::esp_get_free_heap_size() }, "display": self.disp.found,
            "collector": collector, "relay": self.ways.relay_json(),
            "sta": {"ssid": self.ways.sta_ssid(), "connected": self.ways.is_sta_connected(), "ip": self.ways.sta_ip().map(|i| i.to_string()).unwrap_or_default()},
            "ap": {"on": self.ways.allowed(ways::AP), "open": self.ways.settings.ap_open, "pass": ways::hotspot(&self.ways.id).1,
                   "ip": self.ways.ap_ip().map(|i| i.to_string()).unwrap_or_default(), "rescue": self.ways.rescue},
            "dns_answered": self.dns.as_ref().map_or(0, |d| d.answered), "portal": self.portal_ok,
            "ways": ways["ways"],
        })
    }

    fn handle_raw(&mut self, line: &str) -> Value {
        let Ok(command) = serde_json::from_str::<Value>(line) else { return json!({"ok": false, "error": "not JSON"}) };
        let cmd = command["cmd"].as_str().unwrap_or("");
        let nvs = &mut self.nvs;
        let collector = &mut self.collector;
        let disp = &mut self.disp;
        match cmd {
            "init" => {
                let Ok(setup) = serde_json::from_value::<Setup>(command["setup"].clone()) else {
                    return json!({"ok": false, "error": "setup invalid"});
                };
                if collector.as_ref().is_some_and(|s| !s.collected.is_empty()) {
                    return json!({"ok": false, "error": "receipts stored: hand over first (hand_over, hand_over_done)"});
                }
                if let Err(e) = setup.genesis.verify() {
                    return json!({"ok": false, "error": format!("genesis: {e}")});
                }
                let s = Collector::new(setup);
                if let Err(e) = save(nvs, &s) {
                    return json!({"ok": false, "error": e});
                }
                *collector = Some(s);
                json!({"ok": true})
            }
            "status" => match collector {
                None => json!({"ok": true, "configured": false, "name": self.ways.settings.name, "relay": self.ways.relay_json()}),
                Some(s) => {
                    let (checked, unchecked) = s.sums();
                    json!({
                    "ok": true, "configured": true, "count": s.collected.len(),
                    "sum": checked.to_string(), "sum_unchecked": unchecked.to_string(), "max": MAX_RECEIPTS,
                    "role": "collector", "display": disp.found, "free_heap": unsafe { esp_idf_svc::sys::esp_get_free_heap_size() },
                    "name": self.ways.settings.name, "relay": self.ways.relay_json(),
                    })
                }
            },
            "accept" => {
                let Some(s) = collector else { return json!({"ok": false, "error": "not set up"}) };
                let Ok(q) = serde_json::from_value::<Receipt>(command["receipt"].clone()) else {
                    return json!({"ok": false, "error": "receipt invalid (format)"});
                };
                if s.collected.len() >= MAX_RECEIPTS {
                    return json!({"ok": false, "error": "collector full, please hand over"});
                }
                match s.node.accept_receipt(q.clone()) {
                    Ok(b) => {
                        let chip = matches!(q.with_chip(&s.setup.genesis), Ok(true));
                        s.collected.push(q.clone());
                        if chip {
                            disp.state(s.collected.len(), s.sums().0.to_string());
                            disp.incoming(&b.to_string(), &q.from.short());
                        } else {
                            disp.unverified(&b.to_string(), &q.from.short());
                        }
                        match save(nvs, s) {
                            Ok(()) => json!({"ok": true, "amount": b.to_string(), "chip": chip, "count": s.collected.len()}),
                            Err(e) => json!({"ok": false, "error": e}),
                        }
                    }
                    Err(e) => {
                        disp.rejected(&e.to_string());
                        json!({"ok": false, "error": e.to_string()})
                    }
                }
            }
            // Step 1: read only. Nothing is deleted until the owner confirms with hand_over_done.
            "hand_over" => {
                let Some(s) = collector else { return json!({"ok": false, "error": "not set up"}) };
                json!({"ok": true, "receipts": s.collected, "count": s.collected.len(), "next": "hand_over_done with count"})
            }
            // Step 2: the owner has stored the list; `count` must match what hand_over returned (and nothing new arrived).
            "hand_over_done" => {
                let Some(s) = collector else { return json!({"ok": false, "error": "not set up"}) };
                if command["count"].as_u64() != Some(s.collected.len() as u64) {
                    return json!({"ok": false, "error": "count does not match, call hand_over again", "count": s.collected.len()});
                }
                let _ = s.node.hand_over_collection();
                s.collected.clear();
                if let Err(e) = save(nvs, s) {
                    return json!({"ok": false, "error": e});
                }
                json!({"ok": true, "count": 0})
            }
            "pay" => {
                let Some(s) = collector else { return json!({"ok": false, "error": "not set up"}) };
                let owner = s.setup.owner;
                match s.node.transfer(owner, 1, Delivery::Manual) {
                    Ok(_) => json!({"ok": true, "unexpected": "collector paid"}),
                    Err(e) => json!({"ok": false, "error": e.to_string()}),
                }
            }
            _ => json!({"ok": false, "error": "unknown command"}),
        }
    }

    /// Once a second: the hotspot comes back when no Wi-Fi was reached (the page must stay reachable), and a
    /// BOOT press unlocks the page (and brings the hotspot back at once).
    fn watch(&mut self) {
        if let Some(t) = self.disp.pressed.take() {
            self.unlocked_until = t + UNLOCK_FOR;
            self.ways.rescue();
        }
        if !self.ways.allowed(ways::AP) && self.booted.elapsed() > ways::RESCUE_AFTER && !self.ways.is_sta_connected() {
            self.ways.rescue();
        }
    }
}

fn main() {
    esp_idf_svc::sys::link_patches();
    let p = Peripherals::take().expect("peripherals");
    let part = EspDefaultNvsPartition::take().expect("NVS");
    let nvs = EspNvs::new(part.clone(), "byte", true).expect("NVS namespace");
    let sysloop = EspSystemEventLoop::take().expect("event loop");

    let uart = UartDriver::new(
        p.uart0,
        p.pins.gpio1,
        p.pins.gpio3,
        Option::<AnyIOPin>::None,
        Option::<AnyIOPin>::None,
        &Config::new().baudrate(Hertz(115_200)).rx_fifo_size(16 * 1024),
    )
    .expect("UART");

    let collector = load(&nvs);
    let disp = Display::detect();
    let ways = Ways::start(p.modem, sysloop, part, &nvs);
    // Driver log lines would mix into the JSON line protocol on the same UART.
    unsafe { esp_idf_svc::sys::esp_log_level_set(c"*".as_ptr(), esp_idf_svc::sys::esp_log_level_t_ESP_LOG_NONE) };
    let now = Instant::now();
    let mut sh = Shell { nvs, collector, disp, ways, booted: now, unlocked_until: now + UNLOCK_FOR, restart_at: None, dns: None, portal_ok: None };

    // Settings page: DNS catch-all + HTTP server on the hotspot address (also reachable over a joined Wi-Fi).
    let ap_ip = sh.ways.ap_ip().unwrap_or(std::net::Ipv4Addr::new(192, 168, 71, 1));
    let dns = portal::Dns::new(ap_ip);
    let dns_ok = dns.running();
    sh.dns = Some(dns);
    let (mut server, jobs) = match portal::start(ap_ip) {
        Ok((s, rx)) => {
            sh.portal_ok = Some(format!("http://{ap_ip}/"));
            (Some(s), Some(rx))
        }
        Err(e) => {
            sh.portal_ok = Some(format!("failed: {e}"));
            (None, None)
        }
    };

    sh.disp.ways(sh.ways.strip(), sh.ways.radio_on(), sh.ways.radio_peers());
    if let Some(s) = sh.collector.as_ref() {
        sh.disp.state(s.collected.len(), s.sums().0.to_string());
    }
    sh.disp.draw(true);
    let ready = json!({
        "ready": "byte-esp32-collector", "version": env!("BYTE_VERSION"),
        "configured": sh.collector.is_some(), "display": sh.disp.found,
        "count": sh.collector.as_ref().map_or(0, |s| s.collected.len()),
        "ssid": sh.ways.ssid, "ways": sh.ways.strip(), "name": sh.ways.settings.name,
        "portal": sh.portal_ok, "dns": dns_ok, "open": sh.ways.settings.ap_open,
    });
    let _ = uart.write(format!("{ready}\n").as_bytes());

    let mut line: Vec<u8> = Vec::new();
    let mut b = [0u8; 256];
    let mut last_tick = Instant::now();
    loop {
        let n = uart.read(&mut b, TickType::new_millis(30).ticks()).unwrap_or(0);
        for rc in sh.ways.poll() {
            let reply = sh.handle(&rc.line, Origin::Hotspot);
            sh.ways.reply(&rc.client, &reply);
        }
        if let Some(rx) = jobs.as_ref() {
            while let Ok(job) = rx.try_recv() {
                let reply = sh.handle(&job.line, Origin::Portal);
                let _ = job.reply.send(reply);
            }
        }
        if let Some(d) = sh.dns.as_mut() {
            d.poll();
        }
        if last_tick.elapsed().as_millis() > 1000 {
            last_tick = Instant::now();
            sh.watch();
            sh.disp.ways(sh.ways.strip(), sh.ways.radio_on(), sh.ways.radio_peers());
        }
        if sh.restart_at.is_some_and(|t| Instant::now() >= t) {
            let _ = server.take();
            unsafe { esp_idf_svc::sys::esp_restart() };
        }
        sh.disp.draw(false);
        for &c in &b[..n] {
            if c == b'\n' {
                let text = String::from_utf8_lossy(&line).trim().to_string();
                line.clear();
                if !text.is_empty() {
                    let reply = sh.handle(&text, Origin::Cable);
                    let _ = uart.write(format!("{reply}\n").as_bytes());
                }
            } else if line.len() < MAX_LINE {
                line.push(c);
            } else {
                line.clear();
                let _ = uart.write(b"{\"ok\":false,\"error\":\"line too long\"}\n");
            }
        }
    }
}
