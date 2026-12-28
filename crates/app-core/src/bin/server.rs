use new_settings_app_core::AppCore;
use new_settings_domain::{AppMode, SettingCategory, SettingValue};
use new_settings_search_engine::SearchQuery;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tiny_http::{Header, Method, Request, Response, Server};
use uuid::Uuid;

#[derive(Deserialize)]
struct ModeReq { mode: AppMode }
#[derive(Deserialize)]
struct FavReq { setting_id: String }
#[derive(Deserialize)]
struct PlanReq { setting_id: String, target_value: SettingValue, #[serde(default)] simulate_failure: bool }
#[derive(Deserialize)]
struct OneClickReq { enable_all: bool }
#[derive(Deserialize)]
struct ConfirmReq { plan_id: String, user_confirmed: bool, double_confirm_input: Option<String> }
#[derive(Deserialize)]
struct SnapReq { name: String, description: String }
#[derive(Deserialize)]
struct RestoreReq { snapshot_id: String, selected_ids: Option<Vec<String>> }
#[derive(Deserialize)]
struct HistRestoreReq { history_id: String }
#[derive(Deserialize)]
struct UriReq { uri: String }

fn percent_decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = |c: u8| -> Option<u8> {
                match c {
                    b'0'..=b'9' => Some(c - b'0'),
                    b'a'..=b'f' => Some(c - b'a' + 10),
                    b'A'..=b'F' => Some(c - b'A' + 10),
                    _ => None,
                }
            };
            if let (Some(a), Some(b)) = (h(bytes[i + 1]), h(bytes[i + 2])) {
                out.push(char::from(a * 16 + b));
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(' ');
        } else {
            out.push(bytes[i] as char);
        }
        i += 1;
    }
    out
}

/// Cryptographically random 32-byte (64-hex-char) token per startup.
/// Optional override via RUDDERSET_DEV_TOKEN if non-empty and >= 32 chars.
fn init_dev_token() -> String {
    if let Ok(env_tok) = std::env::var("RUDDERSET_DEV_TOKEN") {
        let trimmed = env_tok.trim();
        if trimmed.len() >= 32 {
            return trimmed.to_string();
        }
    }
    generate_random_token()
}

fn generate_random_token() -> String {
    let mut raw = [0u8; 48];
    raw[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    raw[16..32].copy_from_slice(Uuid::new_v4().as_bytes());
    raw[32..48].copy_from_slice(Uuid::new_v4().as_bytes());
    let digest = Sha256::digest(raw);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{:02x}", b);
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_allowed_host(host: &str, port: u16) -> bool {
    let h = host.trim().to_ascii_lowercase();
    h == format!("127.0.0.1:{port}")
        || h == format!("localhost:{port}")
        || h == format!("[::1]:{port}")
}

fn is_allowed_origin(origin: &str, port: u16) -> bool {
    let o = origin.trim();
    o == format!("http://127.0.0.1:{port}")
        || o == format!("http://localhost:{port}")
        || o == "http://127.0.0.1:1420"
        || o == "http://localhost:1420"
}

fn get_header(req: &Request, name: &str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}

fn json_resp(
    status: u16,
    body: serde_json::Value,
    allowed_origin: Option<&str>,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let bytes = serde_json::to_vec(&body).unwrap_or_default();
    let mut resp = Response::from_data(bytes)
        .with_status_code(status)
        .with_header(
            Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..])
                .unwrap(),
        );
    if let Some(origin) = allowed_origin {
        resp = resp
            .with_header(Header::from_bytes(&b"Access-Control-Allow-Origin"[..], origin.as_bytes()).unwrap())
            .with_header(Header::from_bytes(&b"Vary"[..], &b"Origin"[..]).unwrap())
            .with_header(
                Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..])
                    .unwrap(),
            )
            .with_header(
                Header::from_bytes(
                    &b"Access-Control-Allow-Headers"[..],
                    &b"Content-Type, Authorization"[..],
                )
                .unwrap(),
            );
    }
    resp
}

fn handle_request(mut req: Request, core: &AppCore, port: u16, token: &str) {
    // 1. Strict Host validation (loopback only)
    let host = match get_header(&req, "Host") {
        Some(h) if is_allowed_host(&h, port) => h,
        _ => {
            let _ = req.respond(json_resp(
                403,
                json!({ "error": "Forbidden: invalid Host header" }),
                None,
            ));
            return;
        }
    };
    let _ = host;

    // 2. Strict Origin validation (if Origin header is present)
    let allowed_origin = match get_header(&req, "Origin") {
        Some(origin) => {
            if is_allowed_origin(&origin, port) {
                Some(origin)
            } else {
                let _ = req.respond(json_resp(
                    403,
                    json!({ "error": "Forbidden: disallowed Origin" }),
                    None,
                ));
                return;
            }
        }
        None => None,
    };

    if *req.method() == Method::Options {
        let _ = req.respond(json_resp(204, json!({}), allowed_origin.as_deref()));
        return;
    }

    let url = req.url().to_string();
    let (path, query_str) = url.split_once('?').unwrap_or((&url, ""));

    // 3. Bearer token authentication on all /api/* endpoints
    if path.starts_with("/api/") || path == "/api" {
        let authed = get_header(&req, "Authorization")
            .and_then(|v| v.strip_prefix("Bearer ").map(|s| s.trim().to_string()))
            .map(|provided| constant_time_eq(provided.as_bytes(), token.as_bytes()))
            .unwrap_or(false);
        if !authed {
            let _ = req.respond(json_resp(
                401,
                json!({ "error": "Unauthorized: missing or invalid Bearer token" }),
                allowed_origin.as_deref(),
            ));
            return;
        }
    }

    let mut body_str = String::new();
    let _ = req.as_reader().read_to_string(&mut body_str);

    let result: Result<serde_json::Value, String> = if *req.method() == Method::Get
        && path.starts_with("/api/settings/")
        && path != "/api/settings/"
    {
        let id = path.trim_start_matches("/api/settings/");
        let id = percent_decode(id);
        core.get_setting_detail(&id)
            .map(|v| json!(v))
            .map_err(|e| e.to_string())
    } else {
        match (req.method(), path) {
            (Method::Get, "/api/health") => Ok(json!({ "ok": true })),
            (Method::Get, "/api/state") => core.get_app_state().map(|v| json!(v)).map_err(|e| e.to_string()),
            (Method::Get, "/api/overview") => core.get_system_overview().map(|v| json!(v)).map_err(|e| e.to_string()),
            (Method::Get, "/api/advanced") => Ok(json!(core.get_advanced_snapshot())),
            (Method::Get, "/api/settings") => {
                let cat = query_str
                    .split('&')
                    .find_map(|p| p.strip_prefix("category="))
                    .and_then(|c| serde_json::from_str::<SettingCategory>(&format!("\"{}\"", c)).ok());
                core.list_settings_by_category(cat).map(|v| json!(v)).map_err(|e| e.to_string())
            }
            (Method::Get, "/api/snapshots") => core.list_snapshots().map(|v| json!(v)).map_err(|e| e.to_string()),
            (Method::Get, "/api/snapshots/diff") => {
                let id = query_str.split('&').find_map(|p| p.strip_prefix("id=")).unwrap_or("");
                core.diff_snapshot(id).map(|v| json!(v)).map_err(|e| e.to_string())
            }
            (Method::Get, "/api/audit") => core.list_audit_logs(100).map(|v| json!(v)).map_err(|e| e.to_string()),
            (Method::Get, "/api/history") => core.list_operation_history(200).map(|v| json!(v)).map_err(|e| e.to_string()),
            (Method::Post, "/api/search") => {
                serde_json::from_str::<SearchQuery>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|q| core.search_settings(q).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/mode") => {
                serde_json::from_str::<ModeReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.set_app_mode(r.mode).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/favorite") => {
                serde_json::from_str::<FavReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.toggle_favorite(&r.setting_id).map(|v| json!({ "is_favorite": v })).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/plan") => {
                serde_json::from_str::<PlanReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.create_operation_plan(&r.setting_id, r.target_value, r.simulate_failure).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/integration/one-click") => {
                serde_json::from_str::<OneClickReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.create_one_click_integration_plan(r.enable_all).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/plan/confirm") => {
                serde_json::from_str::<ConfirmReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.confirm_and_execute_plan(&r.plan_id, r.user_confirmed, r.double_confirm_input.as_deref()).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/snapshots") => {
                serde_json::from_str::<SnapReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.create_manual_snapshot(r.name, r.description).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/snapshots/restore-plan") => {
                serde_json::from_str::<RestoreReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.plan_snapshot_restore(&r.snapshot_id, r.selected_ids).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/history/restore-plan") => {
                serde_json::from_str::<HistRestoreReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.plan_restore_from_history(&r.history_id).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/open-uri") => {
                serde_json::from_str::<UriReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.open_settings_uri(&r.uri).map(|v| json!({ "message": v })).map_err(|e| e.to_string()))
            }
            _ => Err(format!("Unknown endpoint: {} {}", req.method(), path)),
        }
    };

    let resp = match result {
        Ok(val) => json_resp(200, val, allowed_origin.as_deref()),
        Err(msg) => json_resp(400, json!({ "error": msg }), allowed_origin.as_deref()),
    };
    let _ = req.respond(resp);
}

fn main() {
    let port_str = std::env::var("NEW_SETTINGS_PORT").unwrap_or_else(|_| "14321".to_string());
    let port: u16 = port_str.parse().expect("NEW_SETTINGS_PORT must be a valid u16");
    let data_dir = std::env::var("NEW_SETTINGS_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".new-settings-data"));

    let token = init_dev_token();
    let core = AppCore::new(&data_dir).expect("failed to initialize AppCore");
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr).expect("failed to bind local bridge server");
    println!("Rudderset Rust Dev Backend Bridge listening on http://{addr}");
    eprintln!("Rudderset Dev API Bearer Token (required on /api/*): {token}");

    for req in server.incoming_requests() {
        handle_request(req, &core, port, &token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::sync::Arc;

    fn send_raw_http(port: u16, raw: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream.write_all(raw.as_bytes()).expect("write");
        let _ = stream.shutdown(std::net::Shutdown::Write);
        let mut resp = String::new();
        stream.read_to_string(&mut resp).expect("read");
        resp
    }

    fn spawn_test_server(requests: usize) -> (u16, String, std::thread::JoinHandle<()>) {
        let dir = std::env::temp_dir().join(format!("rudderset-srv-test-{}", Uuid::new_v4()));
        let core = Arc::new(AppCore::new(&dir).expect("AppCore"));
        let server = Server::http("127.0.0.1:0").expect("bind ephemeral");
        let port = server.server_addr().to_ip().expect("ip").port();
        let token = generate_random_token();
        let token_clone = token.clone();
        let handle = std::thread::spawn(move || {
            for _ in 0..requests {
                if let Ok(req) = server.recv() {
                    handle_request(req, &core, port, &token_clone);
                }
            }
            let _ = std::fs::remove_dir_all(&dir);
        });
        (port, token, handle)
    }

    #[test]
    fn rejects_missing_and_wrong_bearer_token() {
        let (port, _token, handle) = spawn_test_server(2);

        let r1 = send_raw_http(
            port,
            &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        );
        assert!(r1.starts_with("HTTP/1.1 401"), "expected 401, got: {r1}");
        assert!(!r1.contains("Access-Control-Allow-Origin: *"));

        let r2 = send_raw_http(
            port,
            &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer wrongtoken\r\nConnection: close\r\n\r\n"),
        );
        assert!(r2.starts_with("HTTP/1.1 401"), "expected 401, got: {r2}");

        handle.join().unwrap();
    }

    #[test]
    fn rejects_external_origin_and_non_loopback_host() {
        let (port, token, handle) = spawn_test_server(2);

        let r_origin = send_raw_http(
            port,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://evil.example\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert!(r_origin.starts_with("HTTP/1.1 403"), "expected 403, got: {r_origin}");
        assert!(!r_origin.to_ascii_lowercase().contains("access-control-allow-origin"));

        let r_host = send_raw_http(
            port,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: evil.example:{port}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert!(r_host.starts_with("HTTP/1.1 403"), "expected 403, got: {r_host}");

        handle.join().unwrap();
    }

    #[test]
    fn allows_valid_token_with_loopback_host_and_origin() {
        let (port, token, handle) = spawn_test_server(2);

        let r_ok = send_raw_http(
            port,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://localhost:1420\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert!(r_ok.starts_with("HTTP/1.1 200"), "expected 200, got: {r_ok}");
        assert!(r_ok.contains("Access-Control-Allow-Origin: http://localhost:1420"));
        assert!(!r_ok.contains("Access-Control-Allow-Origin: *"));
        assert!(r_ok.contains("\"ok\":true"));

        let r_no_origin = send_raw_http(
            port,
            &format!(
                "GET /api/health HTTP/1.1\r\nHost: localhost:{port}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert!(r_no_origin.starts_with("HTTP/1.1 200"), "expected 200, got: {r_no_origin}");
        assert!(!r_no_origin.to_ascii_lowercase().contains("access-control-allow-origin"));

        handle.join().unwrap();
    }
}
