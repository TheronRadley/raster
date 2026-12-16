//! Opt-in smoke test against a separately installed python-lsp-server.
//! Set RASTER_PYLSP_PYTHON to the Python executable containing pylsp.
use std::collections::HashMap;
use std::fs;
use std::time::{Duration, Instant};

use raster::json::Json;
use raster::lsp::{uri_from_path, LspClient, LspEvent, LspRequestKind};
use raster::util::unique_suffix;

#[test]
fn python_lsp_initializes_and_answers_hover() {
    let Some(python) = std::env::var_os("RASTER_PYLSP_PYTHON") else {
        eprintln!("real LSP smoke skipped: set RASTER_PYLSP_PYTHON to opt in");
        return;
    };
    let dir = std::env::temp_dir().join(format!("raster-real-lsp-{}", unique_suffix()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.py");
    let text = "value = 42\nprint(value)\n";
    fs::write(&path, text).unwrap();
    let uri = uri_from_path(&path);
    let mut client = LspClient::new(
        &python.to_string_lossy(),
        &["-m".into(), "pylsp".into()],
        &dir,
        Duration::from_secs(15),
    )
    .unwrap();
    client.send_initialize(&dir).unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let versions = HashMap::from([(uri.clone(), 1)]);
    let mut ready = false;
    let mut response = false;
    let mut statuses = Vec::new();
    while Instant::now() < deadline && !response {
        for event in client.poll(&versions) {
            match event {
                LspEvent::Ready { .. } if !ready => {
                    ready = true;
                    client.did_open(&uri, "python", 1, text).unwrap();
                    let mut doc = Json::object();
                    doc.insert("uri", Json::string(&uri));
                    let mut pos = Json::object();
                    pos.insert("line", Json::Int(1));
                    pos.insert("character", Json::Int(1));
                    let mut params = Json::object();
                    params.insert("textDocument", doc);
                    params.insert("position", pos);
                    client
                        .request(
                            LspRequestKind::Hover,
                            "textDocument/hover",
                            params,
                            uri.clone(),
                            1,
                        )
                        .unwrap();
                }
                LspEvent::Response {
                    request: LspRequestKind::Hover,
                    payload,
                    ..
                } => {
                    assert_ne!(payload, Json::Null, "pylsp returned empty hover");
                    response = true;
                }
                LspEvent::Status(message) => statuses.push(message),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    client.shutdown();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        ready && response,
        "pylsp did not respond; ready={ready}, statuses={statuses:?}"
    );
}
