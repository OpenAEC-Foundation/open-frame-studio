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
) -> Result<Value, String> {
    let project = {
        let p = state.project.lock().map_err(|e| e.to_string())?;
        if p.id.to_string() != project_id || p.kozijnen.is_empty() {
            return Err("Controleer het actieve project".into());
        }
        p.clone()
    };
    let root = app.path().download_dir().map_err(|e| e.to_string())?;
    tokio::task::spawn_blocking(move || {
        let (mut socket, token) = connect()?;
        let aliases: std::collections::BTreeMap<_, _> = project
            .kozijnen
            .iter()
            .map(|k| {
                (
                    ofs_core::ifc_guid::uuid_to_ifc_guid(&k.id),
                    k.id.to_string(),
                )
            })
            .collect();
        let data = crate::live_actions::export(project, json!({}), &root)?;
        let path = data["path"].as_str().ok_or("Geen IFC-bestand")?;
        socket
            .set_read_timeout(Some(Duration::from_secs(120)))
            .map_err(|e| e.to_string())?;
        let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let children = assembly_index(&contents, &aliases);
        request(
            &mut socket,
            &token,
            "open_file",
            json!({"path":path,"add":true}),
        )?;
        Ok(json!({"path":path,"children":children}))
    })
    .await
    .map_err(|e| e.to_string())?
}
fn connect() -> Result<(TcpStream, String), String> {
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
    let socket = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        Duration::from_secs(2),
    )
    .map_err(|_| "Start Open BIM Suite opnieuw")?;

    socket
        .set_read_timeout(Some(Duration::from_secs(8)))
        .map_err(|e| e.to_string())?;
    Ok((socket, token.to_string()))
}
// Index only the canonical records written by the OFS exporter.
fn assembly_index(
    contents: &str,
    aliases: &std::collections::BTreeMap<String, String>,
) -> std::collections::BTreeMap<String, String> {
    let mut ids = std::collections::BTreeMap::new();
    let mut index = std::collections::BTreeMap::new();
    for line in contents.lines() {
        if let Some((id, tail)) = line.split_once("=IFCELEMENTASSEMBLY('") {
            if let Some((guid, _)) = tail.split_once("'") {
                ids.insert(
                    id,
                    aliases
                        .get(guid)
                        .cloned()
                        .unwrap_or_else(|| guid.to_string()),
                );
            }
        } else if line.contains("=IFCRELAGGREGATES(") {
            if let Some((head, tail)) = line.rsplit_once(",(") {
                if let Some(guid) = head.rsplit(',').next().and_then(|id| ids.get(id)) {
                    for id in tail.trim_end_matches("));").split(',') {
                        index.insert(id.trim_start_matches('#').to_string(), guid.clone());
                    }
                }
            }
        }
    }
    index
}
#[tauri::command]
pub async fn bim_selection(file: String, express: Option<Vec<u64>>) -> Result<Value, String> {
    let id = file
        .strip_prefix("kozijnen-")
        .and_then(|s| s.strip_suffix(".ifc"))
        .ok_or("Onbekend model")?;
    uuid::Uuid::parse_str(id).map_err(|_| "Onbekend model")?;
    tokio::task::spawn_blocking(move || {
        let call = |cmd: &str, args: Value| {
            let (mut s, t) = connect()?;
            request(&mut s, &t, cmd, args)
        };
        if let Some(express) = express {
            let mut ids = Vec::new();
            let mut offset = 0;
            let wanted: std::collections::HashSet<_> = express.into_iter().collect();
            loop {
                let r = call(
                    "find_elements",
                    json!({"layer":file,"details":true,"limit":250,"offset":offset}),
                )?;
                let rows = r["elements"].as_array().ok_or("Geen vieweronderdelen")?;
                for row in rows {
                    let key = row["properties"]["ExpressId"]
                        .as_str()
                        .and_then(|s| s.parse::<u64>().ok());
                    if key.is_some_and(|key| wanted.contains(&key)) {
                        ids.push(row["id"].clone())
                    }
                }
                offset += rows.len();
                if rows.is_empty() || r["truncated"] != true || offset >= 50000 {
                    break;
                }
            }
            if ids.is_empty() {
                return Err("Geen onderdelen gevonden. Voeg het model opnieuw toe.".into());
            }
            call("select", json!({"ids":ids}))?;
            Ok(json!(true))
        } else {
            let state = call("get_state", json!({}))?;
            let sel = &state["selection"];
            if sel["layer"].as_str().is_some_and(|s| s.contains(&file)) {
                Ok(sel["properties"]["ExpressId"].clone())
            } else {
                Ok(Value::Null)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
fn request(socket: &mut TcpStream, token: &str, cmd: &str, args: Value) -> Result<Value, String> {
    let req = json!({"cmd":cmd,"token":token,"args":args});
    writeln!(socket, "{req}").map_err(|e| e.to_string())?;
    let mut response = String::new();
    BufReader::new(socket.take(4 * 1024 * 1024))
        .read_line(&mut response)
        .map_err(|e| e.to_string())?;
    let reply: Value =
        serde_json::from_str(&response).map_err(|_| "Geen antwoord van de viewer")?;
    if reply["ok"] != true {
        return Err(format!("Open BIM Suite kon {cmd} niet uitvoeren"));
    }
    Ok(reply["result"].clone())
}
