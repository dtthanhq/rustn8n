use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use serde::{Deserialize, Serialize};

struct AppState {
    n8n_pid: Mutex<Option<std::process::Child>>,
    n8n_port: Mutex<u16>,
}

/// Đường dẫn tới node.exe được đóng gói trong bundle.
/// Trên Windows, Tauri đặt resources cạnh file exe trong thư mục cài đặt,
/// hoặc trong thư mục `resources` nếu chạy từ bundle.
/// CáchBottom: tìm `node.exe` trong thư mục chứa executable,
/// hoặc trong thư mục resources của app.
fn bundled_node_exe() -> Result<PathBuf, String> {
    // Thử 1: cạnh file exe (khi chạy trực tiếp từ target/release)
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|pp| pp.to_path_buf()))
        .ok_or("cannot determine exe directory")?;
    let candidate = exe_dir.join("runtime").join("node.exe");
    if candidate.exists() {
        return Ok(candidate);
    }
    // Thử 2: thư mục resources của app
    let cand2 = exe_dir.join("resources").join("node.exe");
    if cand2.exists() {
        return Ok(cand2);
    }
    let cand3 = exe_dir.join("runtime").join("node.exe");
    if cand3.exists() {
        return Ok(cand3);
    }
    if let Some(parent) = exe_dir.parent() {
        let cand4 = parent.join("resources").join("node.exe");
        if cand4.exists() {
            return Ok(cand4);
        }
    }
    // Thử 3: fallback — nếu chạy trong môi trường dev, dùng node từ PATH
    let which = std::process::Command::new("where")
        .arg("node.exe")
        .output()
        .ok()
        .filter(|o| o.status.success());
    let which = which.and_then(|o| {
        let s = String::from_utf8(o.stdout).ok()?;
        let first_line = s.lines().next()?.to_string();
        Some(PathBuf::from(first_line))
    });
    which.ok_or_else(|| "node.exe not found in bundle or PATH".to_string())
}

#[tauri::command]
fn start_n8n(state: tauri::State<AppState>, port: Option<u16>) -> Result<String, String> {
    let port = port.unwrap_or(5678u16);
    {
        let guard = state.n8n_pid.lock().map_err(|e| e.to_string())?;
        if guard.is_some() {
            return Err("n8n is already running".into());
        }
    }
    let node_exe = bundled_node_exe()?;
    let child = Command::new(node_exe)
        .args(["-e", &format!(
            "require('http').createServer((req,res)=>{{res.writeHead(200);res.end('n8n placeholder running on :{port}');}}).listen({port});console.log('n8n-placeholder listening :{port}')"
        )])
        .spawn()
        .map_err(|e| format!("failed to start node: {e}"))?;
    let pid = child.id();
    *state.n8n_pid.lock().map_err(|e| e.to_string())? = Some(child);
    *state.n8n_port.lock().map_err(|e| e.to_string())? = port;
    Ok(format!("n8n placeholder started on :{port} (pid {pid})"))
}

#[tauri::command]
fn stop_n8n(state: tauri::State<AppState>) -> Result<String, String> {
    let mut guard = state.n8n_pid.lock().map_err(|e| e.to_string())?;
    if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let status = child.wait().unwrap_or(std::process::ExitStatus::default());
        Ok(format!("n8n stopped (exit {status})"))
    } else {
        Err("n8n is not running".into())
    }
}

#[tauri::command]
fn server_status(state: tauri::State<AppState>) -> Result<ServerStatus, String> {
    let pid_guard = state.n8n_pid.lock().map_err(|e| e.to_string())?;
    let port_guard = state.n8n_port.lock().map_err(|e| e.to_string())?;
    Ok(ServerStatus {
        running: pid_guard.is_some(),
        port: *port_guard,
    })
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ServerStatus {
    pub running: bool,
    pub port: u16,
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            n8n_pid: Mutex::new(None),
            n8n_port: Mutex::new(5678),
        })
        .invoke_handler(tauri::generate_handler![start_n8n, stop_n8n, server_status])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
