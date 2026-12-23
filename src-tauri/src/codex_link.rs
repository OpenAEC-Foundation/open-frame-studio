//! Windows-only, per-user Codex registration. The stdio client never receives
//! an HTTP credential in its arguments or configuration.
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub path: String,
    pub project_id: Uuid,
    pub port: u16,
    pub control: bool,
    pub write: bool,
    pub export_ifc: bool,
}
#[cfg(windows)]
mod local {
    use super::*;
    use std::{
        fs,
        io::{BufRead, Write},
        path::PathBuf,
        time::Duration,
    };
    use windows::Win32::{
        Foundation::{LocalFree, HLOCAL},
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    };

    #[derive(serde::Serialize, serde::Deserialize)]
    pub struct Saved {
        pub profile: Profile,
        pub token: Option<String>,
        pub tools: Value,
    }
    fn location() -> Result<PathBuf, String> {
        Ok(
            PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Geen gebruikersmap")?)
                .join("OpenAEC")
                .join("Open Frame Studio")
                .join("codex-v1.dpapi"),
        )
    }
    fn crypt(mut bytes: Vec<u8>, encode: bool) -> Result<Vec<u8>, String> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: bytes.len().try_into().map_err(|_| "Te groot")?,
            pbData: bytes.as_mut_ptr(),
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        // DPAPI allocates the result with LocalAlloc. The input stays alive
        // for the whole call. No machine-wide flag or interactive prompt.
        unsafe {
            if encode {
                CryptProtectData(
                    &input,
                    None,
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    None,
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            }
            .map_err(|_| "Windows kan de Codex-koppeling niet beveiligen of ontsleutelen")?;
            if out.pbData.is_null() {
                return Err("Lege Windows-koppeling".into());
            }
            let data = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
            let result = data.to_vec();
            data.fill(0);
            let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
            Ok(result)
        }
    }
    pub fn read() -> Result<Option<Saved>, String> {
        match fs::read(location()?) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
            Ok(bytes) => serde_json::from_slice(&crypt(bytes, false)?)
                .map(Some)
                .map_err(|_| "Ongeldig Codex-profiel".into()),
        }
    }
    pub fn save(saved: &Saved) -> Result<(), String> {
        let file = location()?;
        fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        let data = crypt(serde_json::to_vec(saved).map_err(|e| e.to_string())?, true)?;
        crate::commands::project::write_project_file(&file, &data)
    }
    pub fn forget() -> Result<(), String> {
        match fs::remove_file(location()?) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
    fn pair(args: &[String]) -> Result<(), String> {
        let path = args.first().ok_or("Kies een opgeslagen OFS-project")?;
        if !std::path::Path::new(path).is_absolute() || ![".ofs", ".ifcx"].iter().any(|e| path.to_lowercase().ends_with(e)) {
            return Err("Gebruik een absoluut pad naar een .ofs- of .ifcx-project".into());
        }
        if args[1..]
            .iter()
            .any(|a| !matches!(a.as_str(), "--control" | "--write" | "--export-ifc"))
        {
            return Err("Onbekende optie".into());
        }
        let project: ofs_core::kozijn::Project =
            ofs_core::project_file::read(&fs::read_to_string(path).map_err(|e| e.to_string())?, path.to_lowercase().ends_with(".ofs"))?;
        let has = |flag: &str| args[1..].iter().any(|a| a == flag);
        save(&Saved {
            profile: Profile {
                project_id: project.id,
                path: path.clone(),
                port: 19762,
                control: has("--control"),
                write: has("--write"),
                export_ifc: has("--export-ifc"),
            },
            token: None,
            tools: Value::Null,
        })
    }
    fn offline(request: &Value, saved: Option<&Saved>) -> Value {
        let id = &request["id"];
        let result = match request["method"].as_str() {
            Some("initialize") => {
                json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"open-frame-studio","version":env!("CARGO_PKG_VERSION")}})
            }
            Some("ping") => json!({}),
            Some("tools/list") => saved
                .and_then(|s| s.tools.get("tools"))
                .map(|t| json!({"tools":t}))
                .unwrap_or_else(|| json!({"tools":[]})),
            _ => {
                return json!({"jsonrpc":"2.0","id":id,"error":{"code":-32001,"message":"Geen antwoord. Open het gekoppelde OFS-project en controleer de status voor u een opdracht herhaalt."}})
            }
        };
        json!({"jsonrpc":"2.0","id":id,"result":result})
    }
    async fn forward(client: &reqwest::Client, saved: &Saved, line: &str) -> Option<Value> {
        let token = saved.token.as_ref()?;
        let base = format!("http://127.0.0.1:{}", saved.profile.port);
        // A stopped process may have released its port. Verify the per-launch
        // identifier first, without sending credentials or tool arguments.
        let identity = client
            .get(format!("{base}/api/session"))
            .timeout(Duration::from_secs(2))
            .send()
            .await
            .ok()?
            .text()
            .await
            .ok()?;
        if identity != session_id(token) {
            return None;
        }
        let response = client
            .post(format!("{base}/mcp"))
            .bearer_auth(token)
            .header("content-type", "application/json")
            .body(line.to_owned())
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        serde_json::from_slice(&response.bytes().await.ok()?).ok()
    }
    fn client() -> Result<reqwest::Client, String> {
        // The standalone relay runs before the updater initializes rustls.
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(58))
            .build()
            .map_err(|e| e.to_string())
    }
    #[test]
    fn standalone_client() {
        assert!(client().is_ok());
    }
    fn relay() -> Result<(), String> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let client = client()?;
        let mut stdout = std::io::stdout().lock();
        for line in std::io::stdin().lock().lines() {
            let line = line.map_err(|e| e.to_string())?;
            let Ok(request) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if request.get("id").is_none() {
                continue;
            }
            let saved = read()?.filter(|s| s.profile.port >= 1024);
            let answer = saved
                .as_ref()
                .and_then(|s| rt.block_on(forward(&client, s, &line)))
                .unwrap_or_else(|| offline(&request, saved.as_ref()));
            writeln!(stdout, "{answer}")
                .and_then(|_| stdout.flush())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub fn command() -> Option<Result<(), String>> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        match args.first()?.as_str() {
            "--codex-mcp" => Some(relay()),
            "--remember-codex" => Some(pair(&args[1..])),
            _ => None,
        }
    }
    #[test]
    fn protected_roundtrip() {
        let input = Uuid::new_v4().as_bytes().to_vec();
        let data = crypt(input.clone(), true).unwrap();
        assert_ne!(input, data);
        assert_eq!(crypt(data, false).unwrap(), input);
    }
}
#[cfg(windows)]
pub use local::command;
pub fn session_id(token: &str) -> String {
    Uuid::new_v5(&Uuid::NAMESPACE_URL, token.as_bytes()).to_string()
}

#[tauri::command]
pub fn live_profile() -> Result<Value, String> {
    #[cfg(windows)]
    {
        let saved = local::read()?;
        Ok(
            json!({"available":true,"executable":std::env::current_exe().map_err(|e|e.to_string())?,"profile":saved.map(|s|s.profile)}),
        )
    }
    #[cfg(not(windows))]
    {
        Ok(json!({"available":false}))
    }
}
#[tauri::command]
pub fn live_forget(state: tauri::State<crate::live_api::Server>) -> Result<(), String> {
    crate::live_api::live_stop(state);
    #[cfg(windows)]
    local::forget()?;
    Ok(())
}
pub fn remember(profile: Profile, token: String, tools: Value, resume: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        if resume && local::read()?.as_ref().map(|s| &s.profile) != Some(&profile) {
            return Err("Het gekoppelde project of de toestemming is gewijzigd".into());
        }
        local::save(&local::Saved {
            profile,
            token: Some(token),
            tools,
        })
    }
    #[cfg(not(windows))]
    {
        let _ = (profile, token, tools, resume);
        Err("Alleen beschikbaar op Windows".into())
    }
}
