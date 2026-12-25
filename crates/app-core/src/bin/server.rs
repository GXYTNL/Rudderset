use new_settings_app_core::AppCore;
use new_settings_domain::{AppMode, SettingCategory, SettingValue};
use new_settings_search_engine::SearchQuery;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
use tiny_http::{Header, Method, Response, Server};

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

fn json_resp(status: u16, body: serde_json::Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let bytes = serde_json::to_vec(&body).unwrap_or_default();
    Response::from_data(bytes)
        .with_status_code(status)
        .with_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..]).unwrap())
        .with_header(Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap())
        .with_header(Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap())
        .with_header(Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap())
}

fn main() {
    let port = std::env::var("NEW_SETTINGS_PORT").unwrap_or_else(|_| "14321".to_string());
    let data_dir = std::env::var("NEW_SETTINGS_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".new-settings-data"));

    let core = AppCore::new(&data_dir).expect("failed to initialize AppCore");
    let addr = format!("127.0.0.1:{}", port);
    let server = Server::http(&addr).expect("failed to bind local bridge server");
    println!("Rudderset Rust Backend Bridge listening on http://{}", addr);

    for mut req in server.incoming_requests() {
        if *req.method() == Method::Options {
            let _ = req.respond(json_resp(204, json!({})));
            continue;
        }

        let url = req.url().to_string();
        let (path, query_str) = url.split_once('?').unwrap_or((&url, ""));
        let mut body_str = String::new();
        let _ = req.as_reader().read_to_string(&mut body_str);

        let result: Result<serde_json::Value, String> = if *req.method() == Method::Get
            && path.starts_with("/api/settings/")
            && path != "/api/settings/"
        {
            let id = path.trim_start_matches("/api/settings/");
            let id = percent_decode(id);
            core.get_setting_detail(&id).map(|v| json!(v)).map_err(|e| e.to_string())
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
            (Method::Post, "/api/history/restore-plan") => {
                serde_json::from_str::<HistRestoreReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.plan_restore_from_history(&r.history_id).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/snapshots/restore-plan") => {
                serde_json::from_str::<RestoreReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.plan_snapshot_restore(&r.snapshot_id, r.selected_ids).map(|v| json!(v)).map_err(|e| e.to_string()))
            }
            (Method::Post, "/api/uri") => {
                serde_json::from_str::<UriReq>(&body_str)
                    .map_err(|e| e.to_string())
                    .and_then(|r| core.open_settings_uri(&r.uri).map(|v| json!({ "message": v })).map_err(|e| e.to_string()))
            }
            _ => Err(format!("Not Found: {} {}", req.method(), path)),
        }
        };

        let resp = match result {
            Ok(data) => json_resp(200, data),
            Err(err) => json_resp(400, json!({ "error": err })),
        };
        let _ = req.respond(resp);
    }
}
