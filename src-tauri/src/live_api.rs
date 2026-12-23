//! Local, opt-in API. Only the UI's allowlisted tool dispatcher sees requests.
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::oneshot;
use uuid::Uuid;

type Replies = Arc<Mutex<HashMap<String, oneshot::Sender<Value>>>>;
type SendCall = Arc<dyn Fn(Value) -> bool + Send + Sync>;
struct Session {
    write: bool,
    export_ifc: bool,
    project_id: Uuid,
    bound_path: Option<String>,
    bridge: Arc<Bridge>,
    replies: Replies,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.bridge
            .active
            .store(false, std::sync::atomic::Ordering::Release);
        self.task.abort();
        if let Ok(mut pending) = self.replies.lock() {
            pending.clear();
        }
    }
}
#[derive(Default)]
pub struct Server(Mutex<Option<Session>>);

struct Bridge {
    host: String,
    auth: String,
    send: SendCall,
    replies: Replies,
    active: std::sync::atomic::AtomicBool,
}

async fn request(
    State(b): State<Arc<Bridge>>,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if headers.contains_key(header::ORIGIN)
        || headers.get(header::HOST).and_then(|v| v.to_str().ok()) != Some(b.host.as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        != Some(b.auth.as_str())
    {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
        )
            .into_response();
    }
    if !b.active.load(std::sync::atomic::Ordering::Acquire) {
        return StatusCode::GONE.into_response();
    }
    let data = if body.is_empty() && uri.path() == "/api/tools" {
        json!({})
    } else {
        match serde_json::from_slice::<Value>(&body){
            Ok(v)=>v,
            Err(_)=>return (StatusCode::BAD_REQUEST,Json(json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Invalid JSON"}}))).into_response()
        }
    };
    let (tx, rx) = oneshot::channel();
    let id = Uuid::new_v4().to_string();
    {
        let mut pending = b.replies.lock().unwrap();
        if pending.len() >= 16 {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        }
        pending.insert(id.clone(), tx);
    }
    let sent = (b.send)(json!({"id":id,"path":uri.path(),"data":data}));
    let reply = if sent {
        tokio::time::timeout(Duration::from_secs(55), rx)
            .await
            .ok()
            .and_then(Result::ok)
    } else {
        None
    };
    b.replies.lock().unwrap().remove(&id);
    match reply {
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        Some(Value::Null) => StatusCode::ACCEPTED.into_response(),
        Some(v) => {
            let code = if uri.path() != "/mcp" && v.get("error").is_some() {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::OK
            };
            (code, [(header::CACHE_CONTROL, "no-store")], Json(v)).into_response()
        }
    }
}
fn router(b: Arc<Bridge>) -> Router {
    Router::new()
        .route(
            "/api/session",
            get(|State(b): State<Arc<Bridge>>| async move {
                (
                    [(header::CACHE_CONTROL, "no-store")],
                    crate::codex_link::session_id(b.auth.trim_start_matches("Bearer ")),
                )
            }),
        )
        .route("/mcp", post(request))
        .route("/api/tools", get(request))
        .route("/api/{tool}", post(request))
        .layer(DefaultBodyLimit::max(65536))
        .with_state(b)
}

#[tauri::command]
pub async fn live_start(
    state: tauri::State<'_, Server>,
    model: tauri::State<'_, crate::state::AppState>,
    remember: bool,
    resume: bool,
    control: bool,
    tools: Value,
    port: u16,
    write: bool,
    export_ifc: bool,
    project_id: Uuid,
    channel: tauri::ipc::Channel<Value>,
) -> Result<Value, String> {
    if port < 1024 {
        return Err("Kies een poort van 1024 tot 65535".into());
    }
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|e| format!("Poort {port} niet beschikbaar. {e}"))?;
    let host = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .to_string();
    let token = Uuid::new_v4().simple().to_string();
    let replies = Replies::default();
    let bridge = Arc::new(Bridge {
        host: host.clone(),
        auth: format!("Bearer {token}"),
        replies: replies.clone(),
        send: Arc::new(move |v| channel.send(v).is_ok()),
        active: true.into(),
    });
    let mut slot = state.0.lock().unwrap();
    if slot.is_some() {
        return Err("Koppeling al actief".into());
    }
    let bound_path = if remember {
        let project = model.project.lock().map_err(|e| e.to_string())?;
        let path = model
            .project_path
            .lock()
            .map_err(|e| e.to_string())?
            .clone()
            .ok_or("Sla het project eerst op")?;
        if project.id != project_id
            || !std::path::Path::new(&path).is_absolute()
            || ![".ofs", ".ifcx"].iter().any(|e| path.to_lowercase().ends_with(e))
        {
            return Err("Gebruik een lokaal opgeslagen OFS-project".into());
        }
        let profile = crate::codex_link::Profile {
            path: path.clone(),
            project_id,
            write,
            control,
            export_ifc,
            port,
        };
        crate::codex_link::remember(profile, token.clone(), tools, resume)?;
        Some(path)
    } else {
        None
    };
    let app = router(bridge.clone());
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    *slot = Some(Session {
        write,
        export_ifc,
        project_id,
        bound_path,
        replies,
        task,
        bridge,
    });
    Ok(json!({"url":format!("http://{host}"),"token":token}))
}
#[tauri::command]
pub fn live_stop(state: tauri::State<Server>) {
    state.0.lock().unwrap().take();
}
#[tauri::command]
pub fn live_reply(state: tauri::State<Server>, id: String, reply: Value) {
    if let Some(session) = state.0.lock().unwrap().as_ref() {
        if let Some(tx) = session.replies.lock().unwrap().remove(&id) {
            let _ = tx.send(reply);
        }
    }
}

#[tauri::command]
pub async fn live_apply(
    app: tauri::AppHandle,
    server: tauri::State<'_, Server>,
    state: tauri::State<'_, crate::state::AppState>,
    request_id: String,
    action: String,
    args: Value,
) -> Result<Value, String> {
    use tauri::Manager;
    let project = {
        let slot = server.0.lock().map_err(|e| e.to_string())?;
        let session = slot.as_ref().ok_or("Koppeling gestopt")?;
        if !session.replies.lock().unwrap().contains_key(&request_id) {
            return Err("Verzoek verlopen".into());
        }
        let mut p = state.project.lock().map_err(|e| e.to_string())?;
        if let Some(expected) = &session.bound_path {
            if state
                .project_path
                .lock()
                .map_err(|e| e.to_string())?
                .as_ref()
                != Some(expected)
            {
                return Err("Projectpad gewijzigd".into());
            }
        }
        if p.id != session.project_id {
            return Err("Project gewijzigd".into());
        }
        match action.as_str() {
            "frame_aanmaken" | "frame_wijzigen" if session.write => {
                return crate::live_actions::edit(&mut p, action == "frame_aanmaken", args)
            }
            "frame_export_ifc" if session.export_ifc => p.clone(),
            _ => return Err("Geen toestemming".into()),
        }
    };
    let root = app.path().download_dir().map_err(|e| e.to_string())?;
    tokio::task::spawn_blocking(move || crate::live_actions::export(project, args, &root))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn authenticated_local_requests_and_revocation() {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
 let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
 let host=listener.local_addr().unwrap().to_string();
 let replies=Replies::default();
 let pending=replies.clone();
 let b=Arc::new(Bridge{host:host.clone(),auth:"Bearer test".into(),replies,active:true.into(),
 send:Arc::new(move |v| {
   let id=v["id"].as_str().unwrap();
   let tx=pending.lock().unwrap().remove(id).unwrap();
   tx.send(if v["path"]=="/mcp"{Value::Null}else{json!({"ok":true})}).is_ok()
 })});
 let app=router(b.clone());
 let task=tokio::spawn(async move{axum::serve(listener,app).await.unwrap()});
 async fn call(host:&str,path:&str,headers:&str)->String{
   let mut socket=tokio::net::TcpStream::connect(host).await.unwrap();
   let req=format!("POST {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Length: 2\r\n{headers}\r\n{{}}");
   socket.write_all(req.as_bytes()).await.unwrap();
   let mut out=String::new();
   socket.read_to_string(&mut out).await.unwrap();
   out
 }
 let auth="Authorization: Bearer test\r\n";
 assert!(call(&host,"/mcp","").await.contains("401 Unauthorized"));
 assert!(call(&host,"/mcp",&format!("{auth}Origin: https://example.org\r\n")).await.contains("403 Forbidden"));
 assert!(call(&host,"/mcp",auth).await.contains("202 Accepted"));
 assert!(call(&host,"/api/frame_stand",auth).await.contains("200 OK"));
 b.active.store(false,std::sync::atomic::Ordering::Release);
 assert!(call(&host,"/api/frame_stand",auth).await.contains("410 Gone"));
 task.abort();
 });
    }
}
