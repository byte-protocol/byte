//! Capacity measurement against the real ESP32 collector over USB serial (115200 baud).
//! Usage: capacity COM24
//! The serial line (about 10.4 ms per 100 bytes) is the bottleneck, not the chip. To isolate the chip's
//! own verification time, a receipt command is compared with a padding command of identical length that
//! only gets parsed. The difference is the time the chip spends verifying one receipt.

use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

use byte_core::balance::{Credential, Genesis};
use byte_core::crypto::KeySet;
use byte_core::vault::{SoftwareVault, Vault};
use serde_json::{json, Value};

struct Line {
    port: Box<dyn serialport::SerialPort>,
    read: BufReader<Box<dyn serialport::SerialPort>>,
    part: String,
}

impl Line {
    fn reply(&mut self) -> Option<Value> {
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
    /// Sends one command; returns the reply and the round-trip time in milliseconds.
    fn ask(&mut self, v: &Value) -> (Value, f64) {
        let t = Instant::now();
        self.port.write_all(format!("{v}\n").as_bytes()).unwrap();
        self.port.flush().unwrap();
        let r = self.reply().unwrap_or(json!({"ok": false, "error": "no reply"}));
        (r, t.elapsed().as_secs_f64() * 1000.0)
    }
}

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let name = std::env::args().nth(1).expect("give a COM port");
    let root = KeySet::new();
    let (kp, ko) = (KeySet::new(), KeySet::new());
    let (idp, ido) = (kp.id(), ko.id());
    let genesis = Genesis::create("ESP32-capacity", vec![root.id()], &[(idp, 1000)]).unwrap();
    let mut payer = SoftwareVault::new(kp, Credential::issue(&root, idp), genesis.clone()).unwrap();
    for z in &genesis.allocation {
        payer.accept(z, false).unwrap();
    }
    let q_chip = payer.pay(ido, 5, [0; 32]).unwrap();

    let port = serialport::new(&name, 115_200).timeout(Duration::from_millis(300)).open().expect("port open");
    let read = BufReader::new(port.try_clone().unwrap());
    std::thread::sleep(Duration::from_millis(2500));
    port.clear(serialport::ClearBuffer::Input).unwrap();
    let mut l = Line { port, read, part: String::new() };
    l.read.get_mut().clear(serialport::ClearBuffer::Input).unwrap();

    // Reset into a known state and wait for the ready line.
    l.port.write_data_terminal_ready(false).unwrap();
    l.port.write_request_to_send(true).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    l.port.write_request_to_send(false).unwrap();
    for _ in 0..200 {
        match l.reply() {
            Some(v) if v.get("ready").is_some() => break,
            Some(_) => {}
            None => break,
        }
    }
    let (r, _) = l.ask(&json!({"cmd": "init", "setup": {"owner": ido, "genesis": genesis}}));
    assert_eq!(r["ok"], true, "init failed: {r}");
    let (r, _) = l.ask(&json!({"cmd": "accept", "receipt": q_chip}));
    assert_eq!(r["ok"], true, "first accept failed: {r}");

    let receipt_cmd = json!({"cmd": "accept", "receipt": q_chip});
    let len = receipt_cmd.to_string().len() + 1;
    // Same length, no cryptography: status plus padding.
    let base = json!({"cmd": "status", "pad": ""}).to_string().len() + 1;
    let pad = "x".repeat(len - base);
    let pad_cmd = json!({"cmd": "status", "pad": pad});
    assert_eq!(pad_cmd.to_string().len() + 1, len);

    let n = 30;
    let (mut t_small, mut t_pad, mut t_rec) = (vec![], vec![], vec![]);
    for _ in 0..n {
        t_small.push(l.ask(&json!({"cmd": "status"})).1);
        t_pad.push(l.ask(&pad_cmd).1);
        let (r, t) = l.ask(&receipt_cmd); // repeat: still verified, then rejected as a repetition
        assert_eq!(r["ok"], false);
        t_rec.push(t);
    }
    let (s, p, q) = (median(&mut t_small), median(&mut t_pad), median(&mut t_rec));
    let verify_ms = q - p;
    println!(
        "{{\"device\":\"ESP32 (CH340, 115200 baud)\",\"line_bytes\":{},\"rtt_status_ms\":{:.1},\"rtt_padding_same_length_ms\":{:.1},\"rtt_receipt_ms\":{:.1},\"chip_verify_ms_per_receipt\":{:.1},\"chip_verify_per_s\":{:.1},\"serial_limit_per_s\":{:.1}}}",
        len, s, p, q, verify_ms, 1000.0 / verify_ms.max(0.001), 1000.0 / q
    );
}
