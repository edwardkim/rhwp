// rhwp-studio-desktop — rhwp-studio 편집기를 WebView2 창에 띄우는 Windows 데스크톱 셸.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const DESKTOP_SHIM: &str = include_str!("desktop-shim.js");

/// 명령줄로 받은 문서(탐색기 더블클릭). 읽기·쓰기는 이 파일 하나로만 제한한다.
struct LaunchFile(Option<PathBuf>);

fn launch_path_from_args() -> Option<PathBuf> {
    std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| !p.to_string_lossy().starts_with('-') && p.is_file())
        .map(|p| std::fs::canonicalize(&p).unwrap_or(p))
}

#[tauri::command]
fn launch_file_name(launch: State<'_, LaunchFile>) -> Option<String> {
    launch
        .0
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
}

#[tauri::command]
fn read_launch_file(launch: State<'_, LaunchFile>) -> Result<Response, String> {
    let path = launch.0.as_ref().ok_or("열린 파일이 없습니다")?;
    std::fs::read(path)
        .map(Response::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[tauri::command]
fn write_launch_file(launch: State<'_, LaunchFile>, request: Request<'_>) -> Result<(), String> {
    let path = launch.0.as_ref().ok_or("열린 파일이 없습니다")?;
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("잘못된 저장 데이터".into());
    };
    // 임시 파일에 쓴 뒤 교체해서, 쓰다 실패해도 원본이 깨지지 않게 한다.
    let tmp = path.with_extension("rhwp-saving");
    std::fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

#[tauri::command]
fn confirm_close(window: tauri::WebviewWindow) {
    let _ = window.destroy();
}

#[tauri::command]
fn set_window_title(window: tauri::WebviewWindow, title: String) -> Result<(), String> {
    window.set_title(&title).map_err(|e| e.to_string())
}

/// 페이지에 보낸 닫기 요청 중 아직 응답(close_ack)이 없는 것의 시각.
/// 페이지 스크립트가 멈춰 응답이 없을 때 다시 X 를 누르면 강제로 닫는다.
struct PendingClose(Mutex<Option<Instant>>);

/// 응답 없는 닫기 요청 뒤 이만큼 지나 다시 닫으면 강제로 닫는다.
const FORCE_CLOSE_AFTER: Duration = Duration::from_secs(2);

#[tauri::command]
fn close_ack(pending: State<'_, PendingClose>) {
    *pending.0.lock().unwrap() = None;
}

fn main() {
    tauri::Builder::default()
        .manage(LaunchFile(launch_path_from_args()))
        .manage(PendingClose(Mutex::new(None)))
        .setup(|app| {
            let title = match app.state::<LaunchFile>().0.as_ref().and_then(|p| p.file_name()) {
                Some(name) => format!("{} - rhwp", name.to_string_lossy()),
                None => "rhwp".to_string(),
            };
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(title)
                .inner_size(1480.0, 920.0)
                .min_inner_size(800.0, 560.0)
                .center()
                .maximized(true)
                // OS 파일 드롭을 Tauri 가 가로채지 않게 해서 studio 의 HTML5 드롭 처리가 받게 한다.
                .disable_drag_drop_handler()
                // 브라우저 단축키(Ctrl+N 새 창, F5/Ctrl+R 새로고침, Ctrl+Shift+W 등)를 끈다.
                // 한/글 단축키(Ctrl+N,T 표 만들기 …)가 페이지까지 오고, 실수로 새로고침해
                // 열린 문서를 잃는 일도 막는다. 복사·붙이기 같은 편집 키는 영향이 없다.
                .browser_accelerator_keys(false)
                .initialization_script(DESKTOP_SHIM)
                .build()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(webview) = window.get_webview_window(window.label()) {
                    let pending = window.state::<PendingClose>();
                    let mut last = pending.0.lock().unwrap();
                    if last.is_some_and(|t| t.elapsed() >= FORCE_CLOSE_AFTER) {
                        drop(last);
                        let _ = webview.destroy();
                        return;
                    }
                    if last.is_none() {
                        *last = Some(Instant::now());
                    }
                    drop(last);
                    let ok = webview
                        .eval("window.__rhwpDesktopClose ? window.__rhwpDesktopClose() : window.__TAURI_INTERNALS__.invoke('confirm_close')")
                        .is_ok();
                    if !ok {
                        let _ = webview.destroy();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            launch_file_name,
            read_launch_file,
            write_launch_file,
            confirm_close,
            set_window_title,
            close_ack,
        ])
        .run(tauri::generate_context!())
        .expect("rhwp 실행 실패");
}
