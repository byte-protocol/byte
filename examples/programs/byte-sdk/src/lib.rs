//! byte-sdk: write a program for BYTE hosting (byte-mesh `mesh/programs`, docs/PROGRAMS.md).
//!
//! A BYTE program is a WebAssembly module with one entry point: `byte_handle(event) -> answer`, both JSON. The node
//! wakes it with events (`start`, `tick`, `http`, `config`, `test`) and the program answers; everything else it
//! needs (its key-value store, the time, sending BYTE, the internet) it asks the node for through ONE host call, and the
//! node checks every call against what the owner granted. No files, no sockets, no clock of its own.
//!
//! ```ignore
//! use byte_sdk::*;
//! fn handle(ev: Event) -> Answer {
//!     match ev {
//!         Event::Http(req) => Answer::html(format!("<h1>Hello {}</h1>", req.form().get("name").cloned().unwrap_or_default())),
//!         Event::Tick { .. } => { log("tick"); Answer::none() }
//!         _ => Answer::none(),
//!     }
//! }
//! byte_program!(handle);
//! ```
use std::collections::BTreeMap;

pub use serde_json::{json, Value};

// ------------------------------------------------------------------ host calls (imports)
#[link(wasm_import_module = "byte")]
extern "C" {
    fn call(ptr: *const u8, len: u32) -> u64;
    #[link_name = "log"]
    fn host_log(ptr: *const u8, len: u32);
}

/// One host call: JSON op in, JSON answer out (see docs/PROGRAMS.md «Host calls»).
pub fn host(op: &Value) -> Value {
    let s = op.to_string();
    let r = unsafe { call(s.as_ptr(), s.len() as u32) };
    let (p, n) = ((r >> 32) as usize, (r & 0xffff_ffff) as usize);
    if p == 0 {
        return json!({"error": "host returned nothing"});
    }
    let v = unsafe { Vec::from_raw_parts(p as *mut u8, n, n) };
    serde_json::from_slice(&v).unwrap_or_else(|_| json!({"error": "host answer was not JSON"}))
}

/// A line in the program's log (the owner reads it in the app).
pub fn log(text: &str) {
    unsafe { host_log(text.as_ptr(), text.len() as u32) }
}

/// One short line shown next to the program in the app («block 1234 · 3 orders»).
pub fn status(text: &str) {
    host(&json!({"op": "status", "text": text}));
}
/// Seconds since 1970 (the node's clock).
pub fn now() -> f64 {
    host(&json!({"op": "now"}))["now"].as_f64().unwrap_or(0.0)
}
/// Random bytes as hex (the node's randomness).
pub fn random_hex(bytes: u32) -> String {
    host(&json!({"op": "random", "bytes": bytes}))["hex"].as_str().unwrap_or("").to_string()
}
/// The owner's configuration of this program (program.json `config`, edited in the app).
pub fn config() -> Value {
    host(&json!({"op": "config"}))["config"].clone()
}
/// Who am I: {"node", "account", "name", "pid"}.
pub fn me() -> Value {
    host(&json!({"op": "me"}))
}
/// The owner's balance in BYTE.
pub fn balance() -> i64 {
    host(&json!({"op": "balance"}))["balance"].as_i64().unwrap_or(0)
}

// store
pub fn store_get(key: &str) -> Option<Value> {
    let v = host(&json!({"op": "store_get", "key": key}));
    match &v["value"] {
        Value::Null => None,
        x => Some(x.clone()),
    }
}
pub fn store_set(key: &str, value: Value) -> Result<(), String> {
    let v = host(&json!({"op": "store_set", "key": key, "value": value}));
    err_of(&v)
}
pub fn store_del(key: &str) {
    host(&json!({"op": "store_del", "key": key}));
}
pub fn store_list(prefix: &str) -> Vec<String> {
    host(&json!({"op": "store_list", "prefix": prefix}))["keys"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default()
}
/// Send BYTE from the owner's balance (only within the owner's grant). `to`: a device id, `@name` or `name.byte`.
pub fn pay(to: &str, amount: i64, memo: &str) -> Result<Value, String> {
    let v = host(&json!({"op": "pay", "to": to, "amount": amount, "memo": memo}));
    err_of(&v).map(|_| v)
}
/// An internet request (only to hosts the owner listed). Returns {"status", "body"|"body_b64", "headers", "ms"}.
pub fn net(method: &str, url: &str, body: Option<&str>, headers: Option<Value>) -> Result<Value, String> {
    let mut op = json!({"op": "net", "method": method, "url": url});
    if let Some(b) = body {
        op["body"] = Value::String(b.to_string());
    }
    if let Some(h) = headers {
        op["headers"] = h;
    }
    let v = host(&op);
    err_of(&v).map(|_| v)
}
/// JSON-RPC 2.0 over `net` (Ethereum-style chains): the `result` or the error text.
pub fn json_rpc(url: &str, method: &str, params: Value) -> Result<Value, String> {
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
    let r = net("POST", url, Some(&body), None)?;
    let text = r["body"].as_str().ok_or("rpc: empty answer")?;
    let v: Value = serde_json::from_str(text).map_err(|e| format!("rpc: not JSON: {e}"))?;
    if !v["error"].is_null() {
        return Err(format!("rpc error: {}", v["error"]));
    }
    Ok(v["result"].clone())
}

fn err_of(v: &Value) -> Result<(), String> {
    match v["error"].as_str() {
        Some(e) => Err(e.to_string()),
        None => Ok(()),
    }
}

// ------------------------------------------------------------------ events and answers
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: BTreeMap<String, String>,
    pub body: String,
    /// "local" (the owner's own device) or the id of the node that asked through the network
    pub from: String,
}

impl Request {
    /// Query string as a map (GET).
    pub fn args(&self) -> BTreeMap<String, String> {
        parse_form(&self.query)
    }
    /// Form fields: `application/x-www-form-urlencoded` body, or the query string for GET.
    pub fn form(&self) -> BTreeMap<String, String> {
        if self.body.is_empty() {
            self.args()
        } else {
            parse_form(&self.body)
        }
    }
    /// The body as JSON, if it is JSON.
    pub fn json(&self) -> Option<Value> {
        serde_json::from_str(&self.body).ok()
    }
}

#[derive(Debug)]
pub enum Event {
    Start,
    Stop,
    Config,
    Tick { now: f64 },
    Http(Request),
    /// the owner's test button in the app, or an event kind this SDK does not know
    Other { kind: String, data: Value },
}

/// What the program hands back for one event.
pub struct Answer(pub Value);

impl Answer {
    pub fn none() -> Answer {
        Answer(json!({}))
    }
    pub fn html(body: impl Into<String>) -> Answer {
        Answer(json!({"status": 200, "headers": {"content-type": "text/html; charset=utf-8"}, "body": body.into()}))
    }
    pub fn text(body: impl Into<String>) -> Answer {
        Answer(json!({"status": 200, "headers": {"content-type": "text/plain; charset=utf-8"}, "body": body.into()}))
    }
    pub fn json(v: Value) -> Answer {
        Answer(json!({"status": 200, "headers": {"content-type": "application/json"}, "body": v.to_string()}))
    }
    pub fn status(mut self, code: u16) -> Answer {
        self.0["status"] = json!(code);
        self
    }
    pub fn not_found() -> Answer {
        Answer::text("not found").status(404)
    }
    pub fn bad(text: &str) -> Answer {
        Answer::text(text).status(400)
    }
    /// Any JSON value as the answer (for `test` events: shown to the owner in the app).
    pub fn value(v: Value) -> Answer {
        Answer(v)
    }
}

pub fn parse_event(v: Value) -> Event {
    match v["kind"].as_str().unwrap_or("") {
        "start" => Event::Start,
        "stop" => Event::Stop,
        "config" => Event::Config,
        "tick" => Event::Tick { now: v["now"].as_f64().unwrap_or(0.0) },
        "http" => {
            let headers = v["headers"]
                .as_object()
                .map(|m| m.iter().map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").to_string())).collect())
                .unwrap_or_default();
            Event::Http(Request {
                method: v["method"].as_str().unwrap_or("GET").to_string(),
                path: v["path"].as_str().unwrap_or("/").to_string(),
                query: v["query"].as_str().unwrap_or("").to_string(),
                headers,
                body: v["body"].as_str().unwrap_or("").to_string(),
                from: v["from"].as_str().unwrap_or("").to_string(),
            })
        }
        k => Event::Other { kind: k.to_string(), data: v },
    }
}

// ------------------------------------------------------------------ helpers
/// `a=1&b=two%20words` -> map (also `+` as space).
pub fn parse_form(s: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for part in s.split('&') {
        if part.is_empty() {
            continue;
        }
        let (k, v) = part.split_once('=').unwrap_or((part, ""));
        m.insert(url_decode(k), url_decode(v));
    }
    m
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|x| u8::from_str_radix(x, 16).ok());
                match h {
                    Some(c) => {
                        out.push(c);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// HTML escaping for text put into a page.
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

// ------------------------------------------------------------------ the ABI glue
static mut LAST_ANSWER: (usize, usize, usize) = (0, 0, 0);   // ptr, len, capacity of the answer handed out last time

/// Memory the host writes an event into (ABI 1: `byte_alloc`).
#[doc(hidden)]
pub fn abi_alloc(n: usize) -> *mut u8 {
    let mut v: Vec<u8> = Vec::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Runs the handler for one event (ABI 1: `byte_handle`); frees the previous answer.
#[doc(hidden)]
pub fn abi_handle(ptr: *mut u8, len: usize, handler: fn(Event) -> Answer) -> u64 {
    unsafe {
        let (lp, ln, lc) = LAST_ANSWER;
        if lp != 0 {
            drop(Vec::from_raw_parts(lp as *mut u8, ln, lc));
            LAST_ANSWER = (0, 0, 0);
        }
    }
    let input = unsafe { Vec::from_raw_parts(ptr, len, len) };
    let v: Value = serde_json::from_slice(&input).unwrap_or(Value::Null);
    let mut out = handler(parse_event(v)).0.to_string().into_bytes();
    let n = out.len();
    let cap = out.capacity();
    let p = out.as_mut_ptr() as usize;
    std::mem::forget(out);
    unsafe {
        LAST_ANSWER = (p, n, cap);
    }
    ((p as u64) << 32) | (n as u64)
}

/// Declares the ABI exports for your handler: `byte_program!(handle);`
#[macro_export]
macro_rules! byte_program {
    ($handler:path) => {
        #[no_mangle]
        pub extern "C" fn byte_alloc(n: u32) -> *mut u8 {
            $crate::abi_alloc(n as usize)
        }
        #[no_mangle]
        pub extern "C" fn byte_handle(ptr: *mut u8, len: u32) -> u64 {
            $crate::abi_handle(ptr, len as usize, $handler)
        }
    };
}
