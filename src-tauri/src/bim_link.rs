//! Open BIM Suite local control port. Only add an IFC generated here.
use crate::state::AppState;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;
use tauri::{Manager, State};

#[tauri::command]
pub async fn send_to_bim(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    project_id: String,
) -> Result<String, String> {
    let project = {
        let p = state.project.lock().map_err(|e| e.to_string())?;
        if p.id.to_string() != project_id || p.kozijnen.is_empty() {
            return Err("Controleer het actieve project".into());
        }
        p.clone()
    };
    let root = app.path().download_dir().map_err(|e| e.to_string())?;
    tokio::task::spawn_blocking(move || {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or("Geen gebruikersmap")?;
        let file = base.join("OpenAEC/Open BIM Suite/remote.json");
        let info: Value =
            serde_json::from_slice(&std::fs::read(file).map_err(|_| "Start eerst Open BIM Suite")?)
                .map_err(|_| "Controleer de viewer")?;
        let port = info["port"]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .ok_or("Viewerpoort ontbreekt")?;
        let token = info["token"]
            .as_str()
            .filter(|t| !t.is_empty())
            .ok_or("Viewersessie ontbreekt")?;
        let mut socket = TcpStream::connect_timeout(
            &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            Duration::from_secs(2),
        )
        .map_err(|_| "Start Open BIM Suite opnieuw")?;
        let data = crate::live_actions::export(project, json!({}), &root)?;
        let path = data["path"].as_str().ok_or("Geen IFC-bestand")?;
        socket
            .set_read_timeout(Some(Duration::from_secs(120)))
            .map_err(|e| e.to_string())?;
        send(&mut socket, token, path)?;
        Ok(path.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
fn send(socket: &mut TcpStream, token: &str, path: &str) -> Result<(), String> {
    let req = json!({"cmd":"open_file","token":token,"args":{"path":path,"add":true}});
    writeln!(socket, "{req}").map_err(|e| e.to_string())?;
    let mut response = String::new();
    BufReader::new(socket.take(4 * 1024 * 1024))
        .read_line(&mut response)
        .map_err(|e| e.to_string())?;
    let reply: Value =
        serde_json::from_str(&response).map_err(|_| "Geen antwoord van de viewer")?;
    if reply["ok"] != true {
        return Err(format!("Open BIM Suite kon {path} niet toevoegen"));
    }
    Ok(())
}
