//! Real counter-test for the ESP32 collector firmware over the serial interface.
//! Usage: byte-esp32-verifier COM24
//! Checks: setup, accept, replay, wrong recipient, forged amount,
//! paying forbidden, restart keeps the collection, hand-over to the owner's vault.

use std::io::{BufRead, BufReader, Write};
use std::time::Duration;

use byte_core::balance::{Credential, Genesis, Receipt};
use byte_core::crypto::KeySet;
use byte_core::vault::{SoftwareVault, Vault};
use serde_json::{json, Value};

struct Peer {
    port: Box<dyn serialport::SerialPort>,
    read: BufReader<Box<dyn serialport::SerialPort>>,
    /// Partial line, in case reading runs into the timeout in the middle of it.
    part: String,
}

impl Peer {
    fn line(&mut self) -> Option<Value> {
        for _ in 0..400 {
            if self.read.read_line(&mut self.part).is_ok() {
                let s = std::mem::take(&mut self.part);
                if let Ok(v) = serde_json::from_str::<Value>(s.trim()) {
                    return Some(v);
                }
            }
        }
        None
    }
    fn ask(&mut self, v: Value) -> Value {
        self.port.write_all(format!("{v}\n").as_bytes()).unwrap();
        self.port.flush().unwrap();
        self.line().unwrap_or(json!({"ok": false, "error": "no reply"}))
    }
    fn restart(&mut self) -> Value {
        self.port.write_data_terminal_ready(false).unwrap();
        self.port.write_request_to_send(true).unwrap();
        std::thread::sleep(Duration::from_millis(150));
        self.port.write_request_to_send(false).unwrap();
        // Boot messages of the chip are not JSON and are skipped; the ready line is what we look for.
        for _ in 0..200 {
            match self.line() {
                Some(v) if v.get("ready").is_some() => return v,
                Some(_) => {}
                None => break,
            }
        }
        json!({"ready": null})
    }
}

fn main() {
    let name = std::env::args().nth(1).expect("give the COM port");
    let mut failures = 0;
    let mut check = |what: &str, ok: bool, detail: String| {
        println!("{} {what}: {detail}", if ok { "OK    " } else { "FAILED" });
        if !ok {
            failures += 1;
        }
    };

    // World: chip manufacturer root, two vaults (payer with balance, owner of the collector), a stranger.
    let root = KeySet::new();
    let (kp, ko, ks) = (KeySet::new(), KeySet::new(), KeySet::new());
    let (idp, ido, ids) = (kp.id(), ko.id(), ks.id());
    let genesis = Genesis::create("ESP32-verification", vec![root.id()], &[(idp, 1000)]).unwrap();
    let mut payer = SoftwareVault::new(kp, Credential::issue(&root, idp), genesis.clone()).unwrap();
    let mut owner = SoftwareVault::new(ko, Credential::issue(&root, ido), genesis.clone()).unwrap();
    for z in &genesis.allocation {
        payer.accept(z, false).unwrap(); // starting balance from the genesis
    }
    let q1 = payer.pay(ido, 5, [0; 32]).unwrap();
    let q2 = payer.pay(ido, 7, [0; 32]).unwrap();
    let q_stranger = payer.pay(ids, 3, [0; 32]).unwrap();
    let mut q_forged: Receipt = payer.pay(ido, 1, [0; 32]).unwrap();
    q_forged.amount = 900; // amount raised afterwards: the signature no longer matches

    let port = serialport::new(&name, 115_200).timeout(Duration::from_millis(300)).open().expect("port open");
    let read = BufReader::new(port.try_clone().unwrap());
    // Opening the port already triggers a chip restart: let it settle, discard leftovers.
    std::thread::sleep(Duration::from_millis(2500));
    port.clear(serialport::ClearBuffer::Input).unwrap();
    let mut g = Peer { port, read, part: String::new() };
    g.read.get_mut().clear(serialport::ClearBuffer::Input).unwrap();

    let ready = g.restart();
    check("Startup reports ready", ready["ready"] == "byte-esp32-collector", ready.to_string());
    let init = json!({"cmd": "init", "setup": {"owner": ido, "genesis": genesis}});
    if let Ok(p) = std::env::var("DUMP") {
        std::fs::write(p, init.to_string()).unwrap();
    }
    let r = g.ask(init);
    check("Setup", r["ok"] == true, r.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q1}));
    check("Receipt 1 (5) accepted", r["ok"] == true && r["amount"] == "5", r.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q1}));
    check("Replay rejected", r["ok"] == false, r.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q_stranger}));
    check("Receipt for another owner rejected", r["ok"] == false, r.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q_forged}));
    check("Forged amount rejected", r["ok"] == false, r.to_string());
    let r = g.ask(json!({"cmd": "pay"}));
    check("Collector cannot spend anything", r["ok"] == false && r["error"].as_str().unwrap_or("").contains("collector"), r.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q2}));
    check("Receipt 2 (7) accepted", r["ok"] == true && r["amount"] == "7", r.to_string());
    let r = g.ask(json!({"cmd": "status"}));
    check("Status 2 items, sum 12", r["count"] == 2 && r["sum"] == "12", r.to_string());

    let ready = g.restart();
    check("After restart still 2 in flash", ready["configured"] == true && ready["count"] == 2, ready.to_string());
    let r = g.ask(json!({"cmd": "accept", "receipt": q2}));
    check("Replay after restart rejected", r["ok"] == false, r.to_string());

    let r = g.ask(json!({"cmd": "hand_over"}));
    let list: Vec<Receipt> = serde_json::from_value(r["receipts"].clone()).unwrap_or_default();
    check("Hand-over returns 2 receipts", r["ok"] == true && list.len() == 2, format!("{} items", list.len()));
    let sum: u128 = list.iter().filter_map(|q| owner.accept(q, false).ok()).sum();
    check("Owner's vault accepts them (chip credential, offline)", sum == 12, format!("sum {sum}"));
    let r = g.ask(json!({"cmd": "status"}));
    check("Empty after hand-over", r["count"] == 0, r.to_string());
    let ready = g.restart();
    check("Empty after hand-over and restart", ready["count"] == 0, ready.to_string());

    println!("{}", if failures == 0 { "ALL CHECKS PASSED" } else { "CHECKS FAILED" });
    std::process::exit(if failures == 0 { 0 } else { 1 });
}
