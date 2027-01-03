//! hello-api: the smallest useful BYTE program. A page with a form (POST), a visit counter kept in the program's own
//! store, a JSON API, and a static stylesheet served from www/. Shows how a hosted PROGRAM differs from a hosted SITE:
//! the answer is computed when somebody asks.
use byte_sdk::*;

fn page(greeting: &str, visits: i64) -> String {
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>Hello API</title><link rel="stylesheet" href="style.css"></head>
<body><main>
<h1>Hello API</h1>
<p class="sub">A program running on a BYTE device. This page was built just now for you; it is visit number <b>{visits}</b>.</p>
{greeting}
<form method="post" action="/greet"><label>Your name <input name="name" maxlength="40" autocomplete="off"></label><button>Greet me</button></form>
<p class="small">JSON: <a href="/api/time">/api/time</a> · <a href="/api/echo?x=42">/api/echo?x=42</a></p>
</main></body></html>"#
    )
}

fn handle(ev: Event) -> Answer {
    match ev {
        Event::Start => {
            log("hello-api started");
            status("ready");
            Answer::none()
        }
        Event::Http(req) => {
            let visits = store_get("visits").and_then(|v| v.as_i64()).unwrap_or(0) + 1;
            let _ = store_set("visits", json!(visits));
            status(&format!("{visits} visits"));
            match (req.method.as_str(), req.path.as_str()) {
                ("GET", "/") => Answer::html(page("", visits)),
                ("POST", "/greet") => {
                    let name = req.form().get("name").cloned().unwrap_or_default();
                    let name = if name.trim().is_empty() { "stranger".to_string() } else { name };
                    log(&format!("greeted {}", name));
                    Answer::html(page(&format!("<p class=\"hello\">Hello, {}! It is {} seconds since 1970 on this device.</p>", esc(&name), now() as i64), visits))
                }
                ("GET", "/api/time") => Answer::json(json!({"now": now(), "visits": visits, "from": req.from})),
                ("GET", "/api/echo") => Answer::json(json!({"args": req.args(), "method": req.method})),
                _ => Answer::not_found(),
            }
        }
        Event::Other { kind, data } => Answer::value(json!({"echo": kind, "data": data})),
        _ => Answer::none(),
    }
}

byte_program!(handle);
