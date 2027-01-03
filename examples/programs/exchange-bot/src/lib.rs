//! exchange-bot: a merchant automaton. It watches an ERC-20 token (USDT or a test token) on an EVM chain for transfers
//! to the merchant's address and pays the buyer BYTE through the node, at a fixed rate. Buyers register first: BYTE
//! address + the chain address they will send from (form on the program's page). Everything on the chain side goes
//! through the node's `net` grant (only the RPC host the owner listed); everything on the BYTE side through `pay`
//! (only within the owner's daily and per-payment limits).
//!
//! Config (program.json, edited by the owner in the app):
//!   rpc            JSON-RPC address of the chain (test chain / testnet now; mainnet later = same program, new config)
//!   chain_id       informative, shown on the page
//!   token          ERC-20 contract address (6 decimals for USDT; `decimals` says it)
//!   merchant       the address buyers pay to
//!   bytes_per_usdt BYTE per 1 whole token
//!   confirmations  blocks to wait before a transfer counts
//!   max_blocks     how many blocks one tick may scan
//!   start_block    "latest" (start from now) or a block number
//!   test_mode      true: POST /test/transfer and the owner's test event simulate a transfer (no chain needed)
use byte_sdk::*;

const TRANSFER: &str = "0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef";

fn cfg_str(c: &Value, k: &str, d: &str) -> String {
    c[k].as_str().map(String::from).unwrap_or_else(|| if c[k].is_null() { d.to_string() } else { c[k].to_string() })
}
fn cfg_i(c: &Value, k: &str, d: i64) -> i64 {
    c[k].as_i64().or_else(|| c[k].as_str().and_then(|s| s.parse().ok())).unwrap_or(d)
}

fn hex_u128(h: &str) -> u128 {
    let h = h.trim_start_matches("0x").trim_start_matches('0');
    if h.is_empty() {
        return 0;
    }
    if h.len() > 32 {
        return u128::MAX;
    }
    u128::from_str_radix(h, 16).unwrap_or(0)
}
fn hex_u64(h: &str) -> u64 {
    u64::from_str_radix(h.trim_start_matches("0x"), 16).unwrap_or(0)
}
fn topic_addr(t: &str) -> String {
    let t = t.trim_start_matches("0x");
    if t.len() >= 40 {
        format!("0x{}", &t[t.len() - 40..].to_lowercase())
    } else {
        String::new()
    }
}
fn pad_addr(a: &str) -> String {
    let a = a.trim_start_matches("0x").to_lowercase();
    format!("0x{:0>64}", a)
}
fn is_addr(a: &str) -> bool {
    a.len() == 42 && a.starts_with("0x") && a[2..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Whole-token amount as text ("12.5") from the raw value and the decimals.
fn fmt_units(v: u128, decimals: u32) -> String {
    let base = 10u128.pow(decimals);
    let whole = v / base;
    let frac = v % base;
    if frac == 0 {
        whole.to_string()
    } else {
        format!("{}.{}", whole, format!("{:0>width$}", frac, width = decimals as usize).trim_end_matches('0'))
    }
}

struct Stats {
    paid: i64,
    transfers: i64,
    unmatched: i64,
}
fn stats() -> Stats {
    let s = store_get("stats").unwrap_or(json!({}));
    Stats { paid: s["paid"].as_i64().unwrap_or(0), transfers: s["transfers"].as_i64().unwrap_or(0), unmatched: s["unmatched"].as_i64().unwrap_or(0) }
}
fn save_stats(s: &Stats) {
    let _ = store_set("stats", json!({"paid": s.paid, "transfers": s.transfers, "unmatched": s.unmatched}));
}

/// One transfer to the merchant: look the sender up, pay the buyer. Returns a line for the log/answer.
fn settle(from: &str, value: u128, tx: &str, c: &Value) -> Value {
    let from = from.to_lowercase();
    let key = format!("paid:{tx}");
    if store_get(&key).is_some() {
        return json!({"skipped": "already settled", "tx": tx});
    }
    let decimals = cfg_i(c, "decimals", 6) as u32;
    let rate = cfg_i(c, "bytes_per_usdt", 1_000_000).max(0) as u128;
    // bytes_per_usdt is in BYTE; the node counts units of 0.01 BYTE (1 BYTE = 100 units, byte-mesh mesh/units.py, 14.12.2026)
    let bytes = (value.saturating_mul(rate).saturating_mul(100) / 10u128.pow(decimals)) as i64;
    let mut st = stats();
    st.transfers += 1;
    let order = store_get(&format!("order:{from}"));
    let res = match order {
        None => {
            st.unmatched += 1;
            let _ = store_set(&format!("unmatched:{tx}"), json!({"from": from, "value": value.to_string(), "t": now() as i64}));
            log(&format!("transfer {} ({} units) from {} has no order: kept as unmatched", &tx[..tx.len().min(12)], value, from));
            json!({"unmatched": true, "from": from, "value": value.to_string(), "tx": tx})
        }
        Some(o) => {
            let to = o["to"].as_str().unwrap_or("").to_string();
            if bytes < 100 {   // the smallest receipt is 1.00 BYTE = 100 units
                json!({"error": "amount too small for one BYTE", "tx": tx})
            } else {
                match pay(&to, bytes, &format!("tx {}", &tx[..tx.len().min(10)])) {
                    Ok(r) => {
                        st.paid += bytes;
                        let _ = store_set(&key, json!({"to": to, "bytes": bytes, "from": from, "value": value.to_string(), "t": now() as i64}));
                        log(&format!("paid {}.{:02} BYTE to {} for {} units from {} (tx {})", bytes / 100, bytes % 100, to, fmt_units(value, decimals), from, &tx[..tx.len().min(12)]));
                        json!({"paid": bytes, "to": to, "tx": tx, "route": r["route"]})
                    }
                    Err(e) => {
                        // not settled: the transfer stays open and is tried again on the next tick (same tx hash)
                        let _ = store_set(&format!("open:{tx}"), json!({"from": from, "value": value.to_string(), "to": to, "error": e, "t": now() as i64}));
                        log(&format!("payment of {} BYTE to {} failed, will retry: {}", bytes, to, e));
                        json!({"error": e, "retry": true, "tx": tx})
                    }
                }
            }
        }
    };
    save_stats(&st);
    res
}

fn retry_open(c: &Value) {
    for k in store_list("open:") {
        if let Some(o) = store_get(&k) {
            let tx = k.trim_start_matches("open:").to_string();
            let value = o["value"].as_str().and_then(|s| s.parse::<u128>().ok()).unwrap_or(0);
            let from = o["from"].as_str().unwrap_or("").to_string();
            let r = settle(&from, value, &tx, c);
            if r["paid"].is_i64() || r["skipped"].is_string() {
                store_del(&k);
            }
        }
    }
}

fn tick(c: &Value) -> Value {
    let rpc = cfg_str(c, "rpc", "");
    let token = cfg_str(c, "token", "").to_lowercase();
    let merchant = cfg_str(c, "merchant", "").to_lowercase();
    retry_open(c);
    if rpc.is_empty() || !is_addr(&token) || !is_addr(&merchant) {
        status("waiting for config: rpc, token and merchant address");
        return json!({"idle": "no chain configured"});
    }
    let latest = match json_rpc(&rpc, "eth_blockNumber", json!([])) {
        Ok(v) => hex_u64(v.as_str().unwrap_or("0x0")),
        Err(e) => {
            status(&format!("chain not reachable: {}", &e[..e.len().min(60)]));
            log(&format!("eth_blockNumber failed: {e}"));
            return json!({"error": e});
        }
    };
    let conf = cfg_i(c, "confirmations", 1).max(0) as u64;
    let safe = latest.saturating_sub(conf.saturating_sub(1).min(latest));
    let from_block = match store_get("last_block").and_then(|v| v.as_u64()) {
        Some(b) => b + 1,
        None => match c["start_block"].as_u64() {
            Some(b) => b,
            None => latest.saturating_sub(10),
        },
    };
    if from_block > safe {
        status(&format!("block {latest} · up to date · {} BYTE paid", stats().paid));
        return json!({"up_to_date": latest});
    }
    let to_block = safe.min(from_block + cfg_i(c, "max_blocks", 2000).max(1) as u64 - 1);
    let logs = json_rpc(
        &rpc,
        "eth_getLogs",
        json!([{"fromBlock": format!("0x{:x}", from_block), "toBlock": format!("0x{:x}", to_block), "address": token,
                "topics": [TRANSFER, Value::Null, pad_addr(&merchant)]}]),
    );
    let logs = match logs {
        Ok(v) => v,
        Err(e) => {
            status(&format!("eth_getLogs failed: {}", &e[..e.len().min(60)]));
            log(&format!("eth_getLogs {from_block}-{to_block} failed: {e}"));
            return json!({"error": e});
        }
    };
    let mut seen = 0;
    let mut results = vec![];
    for l in logs.as_array().cloned().unwrap_or_default() {
        let topics: Vec<String> = l["topics"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        if topics.len() < 3 {
            continue;
        }
        let from = topic_addr(&topics[1]);
        let value = hex_u128(l["data"].as_str().unwrap_or("0x0"));
        let tx = l["transactionHash"].as_str().unwrap_or("").to_string();
        if from.is_empty() || tx.is_empty() {
            continue;
        }
        seen += 1;
        results.push(settle(&from, value, &tx, c));
    }
    let _ = store_set("last_block", json!(to_block));
    let st = stats();
    status(&format!("block {to_block} · {} transfers · {} BYTE paid", st.transfers, st.paid));
    if seen > 0 {
        log(&format!("blocks {from_block}-{to_block}: {seen} transfer(s) to the merchant"));
    }
    json!({"scanned": [from_block, to_block], "transfers": seen, "results": results})
}

fn page(c: &Value, msg: &str) -> String {
    let st = stats();
    let decimals = cfg_i(c, "decimals", 6);
    let rate = cfg_i(c, "bytes_per_usdt", 1_000_000);
    let orders = store_list("order:").len();
    let merchant = cfg_str(c, "merchant", "(not configured)");
    let chain = cfg_str(c, "chain_id", "?");
    let token = cfg_str(c, "token", "(not configured)");
    let test = if c["test_mode"].as_bool().unwrap_or(false) { "<p class=\"warn\">Test mode: no real money, a test token on a test chain.</p>" } else { "" };
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>USDT to BYTE</title><link rel="stylesheet" href="style.css"></head>
<body><main>
<h1>USDT &rarr; BYTE</h1>
<p class="sub">Send the token to the merchant address, get BYTE on your device. Automatic, {rate} BYTE per 1 token.</p>
{test}{msg}
<form method="post" action="/order">
<label>Your BYTE address <input name="to" placeholder="@yourname or device id" maxlength="80" autocomplete="off" required></label>
<label>The chain address you will send from <input name="from" placeholder="0x…" maxlength="42" autocomplete="off" required></label>
<button>Register</button></form>
<dl><dt>Chain</dt><dd>{chain}</dd><dt>Token</dt><dd><code>{token}</code> ({decimals} decimals)</dd><dt>Pay to</dt><dd><code>{merchant}</code></dd>
<dt>So far</dt><dd>{orders} registered · {transfers} transfers · {paid} BYTE paid</dd></dl>
<p class="small">JSON: <a href="/status">/status</a></p>
</main></body></html>"#,
        transfers = st.transfers,
        paid = st.paid,
        msg = msg,
        token = esc(&token),
        merchant = esc(&merchant),
        chain = esc(&chain),
    )
}

fn handle(ev: Event) -> Answer {
    let c = config();
    match ev {
        Event::Start => {
            log("exchange-bot started");
            status("starting");
            Answer::none()
        }
        Event::Config => {
            log("config changed: scanning continues with the new settings");
            Answer::none()
        }
        Event::Tick { .. } => Answer::value(tick(&c)),
        Event::Http(req) => match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/") => Answer::html(page(&c, "")),
            ("POST", "/order") => {
                let f = req.form();
                let to = f.get("to").cloned().unwrap_or_default().trim().to_string();
                let from = f.get("from").cloned().unwrap_or_default().trim().to_lowercase();
                if !is_addr(&from) {
                    return Answer::html(page(&c, "<p class=\"bad\">The chain address must look like 0x followed by 40 hex characters.</p>")).status(400);
                }
                if to.len() < 3 {
                    return Answer::html(page(&c, "<p class=\"bad\">Give the BYTE address that should receive the BYTE (@name or device id).</p>")).status(400);
                }
                let _ = store_set(&format!("order:{from}"), json!({"to": to, "t": now() as i64, "by": req.from}));
                log(&format!("order: transfers from {} pay {}", from, to));
                let merchant = cfg_str(&c, "merchant", "(not configured)");
                Answer::html(page(&c, &format!("<p class=\"ok\">Registered. Send the token from <code>{}</code> to <code>{}</code>; the BYTE go to <b>{}</b> as soon as the transfer is confirmed.</p>", esc(&from), esc(&merchant), esc(&to))))
            }
            ("GET", "/status") => {
                let st = stats();
                Answer::json(json!({"last_block": store_get("last_block"), "orders": store_list("order:").len(), "transfers": st.transfers,
                    "paid": st.paid, "unmatched": st.unmatched, "open": store_list("open:").len(),
                    "chain_id": c["chain_id"], "token": c["token"], "merchant": c["merchant"], "bytes_per_usdt": c["bytes_per_usdt"],
                    "test_mode": c["test_mode"]}))
            }
            ("GET", "/orders") if req.from == "local" => {
                let list: Vec<Value> = store_list("order:").iter().map(|k| json!({"from": k.trim_start_matches("order:"), "order": store_get(k)})).collect();
                Answer::json(json!(list))
            }
            ("POST", "/test/transfer") if c["test_mode"].as_bool().unwrap_or(false) => {
                let f = req.json().unwrap_or_else(|| json!(req.form()));
                let from = f["from"].as_str().unwrap_or("").to_lowercase();
                let value = f["value"].as_str().and_then(|s| s.parse::<u128>().ok()).or_else(|| f["value"].as_u64().map(u128::from)).unwrap_or(0);
                let tx = f["tx"].as_str().map(String::from).unwrap_or_else(|| format!("0xtest{}", random_hex(8)));
                if !is_addr(&from) {
                    return Answer::bad("from must be a 0x address");
                }
                log(&format!("TEST transfer {} units from {} ({})", value, from, tx));
                Answer::json(settle(&from, value, &tx, &c))
            }
            _ => Answer::not_found(),
        },
        Event::Other { kind, data } => {
            // the owner's «Test» button: {"kind":"test","from":"0x…","value":"1000000"} behaves like a transfer (test mode only)
            if kind == "test" && c["test_mode"].as_bool().unwrap_or(false) {
                let from = data["from"].as_str().unwrap_or("").to_lowercase();
                let value = data["value"].as_str().and_then(|s| s.parse::<u128>().ok()).or_else(|| data["value"].as_u64().map(u128::from)).unwrap_or(1_000_000);
                let tx = data["tx"].as_str().map(String::from).unwrap_or_else(|| format!("0xtest{}", random_hex(8)));
                if !is_addr(&from) {
                    return Answer::value(json!({"error": "test needs a 0x sender address (from)"}));
                }
                log(&format!("TEST transfer {} units from {} ({})", value, from, tx));
                return Answer::value(settle(&from, value, &tx, &c));
            }
            if kind == "test" {
                return Answer::value(json!({"error": "test_mode is off in the config"}));
            }
            Answer::none()
        }
        Event::Stop => Answer::none(),
    }
}

byte_program!(handle);
