#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod cdp;
mod install;
mod packaged_launch;
mod stats;
mod quota;

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEBUG_PORT: u16 = 9229;
static LOG_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

fn state_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("CodexObserverLauncher");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn log_line(msg: &str) {
    let path = LOG_FILE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(path) = path else {
        return;
    };
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}

fn init_log(dir: &Path) {
    let log_path = dir.join("launcher.log");
    let _ = File::create(&log_path);
    *LOG_FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some(log_path);
}

fn init_log_append(dir: &Path) {
    let log_path = dir.join("launcher.log");
    *LOG_FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some(log_path);
}

#[cfg(windows)]
fn acquire_single_instance_mutex() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    unsafe extern "system" {
        fn CreateMutexW(attrs: *const core::ffi::c_void, initial_owner: i32, name: *const u16) -> isize;
        fn GetLastError() -> u32;
    }

    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name: Vec<u16> = OsStr::new("Local\\CodexObserverLauncherSingleInstance")
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let handle = CreateMutexW(core::ptr::null(), 0, name.as_ptr());
        if handle == 0 {
            return true;
        }
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

#[cfg(not(windows))]
fn acquire_single_instance_mutex() -> bool {
    true
}

#[cfg(windows)]
fn focus_existing_codex_window() {
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(cb: extern "system" fn(isize, isize) -> i32, lparam: isize) -> i32;
        fn IsWindowVisible(hwnd: isize) -> i32;
        fn GetWindow(hwnd: isize, cmd: u32) -> isize;
        fn GetWindowTextLengthW(hwnd: isize) -> i32;
        fn GetWindowTextW(hwnd: isize, buf: *mut u16, max_count: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn IsIconic(hwnd: isize) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
    }

    const GW_OWNER: u32 = 4;

    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn QueryFullProcessImageNameW(
            process: isize,
            flags: u32,
            exe_name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SW_RESTORE: i32 = 9;

    fn is_codex_pid(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h == 0 {
                return false;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
            let _ = CloseHandle(h);
            if ok == 0 {
                return false;
            }
            let path = String::from_utf16_lossy(&buf[..len as usize]).to_ascii_lowercase();
            path.contains("openai.codex") && (path.ends_with("\\chatgpt.exe") || path.ends_with("\\codex.exe"))
        }
    }

    extern "system" fn enum_cb(hwnd: isize, lparam: isize) -> i32 {
        unsafe {
            if IsWindowVisible(hwnd) == 0 || GetWindow(hwnd, GW_OWNER) != 0 {
                return 1;
            }
            let title_len = GetWindowTextLengthW(hwnd);
            if title_len <= 0 {
                return 1;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if !is_codex_pid(pid) {
                return 1;
            }
            let mut title_buf = vec![0u16; (title_len + 1) as usize];
            let n = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
            if n <= 0 {
                return 1;
            }
            let target = &mut *(lparam as *mut c_void as *mut isize);
            *target = hwnd;
            0
        }
    }

    let mut found: isize = 0;
    unsafe {
        EnumWindows(enum_cb, (&mut found as *mut isize) as isize);
        if found != 0 {
            if IsIconic(found) != 0 {
                ShowWindow(found, SW_RESTORE);
            }
            SetForegroundWindow(found);
        }
    }
}

#[cfg(not(windows))]
fn focus_existing_codex_window() {}

#[tokio::main]
async fn main() {
    let raw_args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(install_opts) = install::parse_cli_args(&raw_args) {
        std::process::exit(install::run_cli(install_opts));
    }

    let dir = state_dir();
    // Mode 1: Invoked inside MSIX package context via Invoke-CommandInDesktopPackage
    if raw_args.get(1).is_some_and(|a| a == packaged_launch::PACKAGED_EXEC_FLAG) {
        init_log_append(&dir);
        if let Some(code) = packaged_launch::run_packaged_exec_if_invoked() {
            std::process::exit(code);
        }
    }

    if !acquire_single_instance_mutex() {
        init_log_append(&dir);
        log_line("another instance of Codex launcher is already running; focusing existing window");
        focus_existing_codex_window();
        return;
    }

    init_log(&dir);
    log_line("starting Codex launcher");

    let debug_port = std::env::var("CODEX_OBSERVER_PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&port| port != 0)
        .unwrap_or(DEBUG_PORT);

    if cdp::port_open(debug_port) {
        // The renderer may still be starting. Do not terminate Codex on a port conflict.
        log_line(&format!("waiting for Codex CDP on occupied port {debug_port}"));
    } else {
        let install = match packaged_launch::discover_codex_install() {
            Ok(i) => i,
            Err(err) => {
                log_line(&format!("discover error: {err:#}"));
                return;
            }
        };
        log_line(&format!(
            "discovered codex: pfn={:?} app_id={:?} exe={}",
            install.package_family_name,
            install.app_id,
            install.executable.display()
        ));

        if packaged_launch::is_codex_desktop_running(&install) {
            log_line("codex is running without CDP; restarting with debug port");
            if std::env::var_os("OBSERVER_KEEP_CHAT_OPEN").is_some() { return; } packaged_launch::terminate_existing_codex(&install);
        }

        if let Err(err) = packaged_launch::launch_codex_with_cdp(&install, &dir, debug_port) {
            log_line(&format!("launch error: {err:#}"));
            return;
        }
    }

    // Wait for Codex renderer page target to become available
    let wait_deadline = Instant::now() + Duration::from_secs(30);
    let mut last_ws_url: Option<String> = None;
    let mut offline_since: Option<Instant> = None;

    loop {
        match cdp::list_targets(debug_port) {
            Ok(targets) => {
                offline_since = None;
                if let Some(page) = cdp::select_codex_page_target(&targets) {
                    if let Some(ws_url) = page.web_socket_debugger_url.clone() {
                        if last_ws_url.as_deref() != Some(&ws_url) {
                            log_line(&format!(
                                "selected Codex page target id={}", page.id
                            ));
                            last_ws_url = Some(ws_url.clone());
                        }
                        static QUOTA: std::sync::Once = std::sync::Once::new();
                        QUOTA.call_once(quota::start);
                        match bridge::run_session(&ws_url).await {
                            Ok(()) => log_line("CDP session ended cleanly"),
                            Err(err) => log_line(&format!("CDP session error: {err:#}")),
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                        continue;
                    }
                }
            }
            Err(_) => {
                if !cdp::port_open(debug_port) {
                    if last_ws_url.is_none() && Instant::now() < wait_deadline {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        continue;
                    }
                    let since = *offline_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= Duration::from_secs(5) {
                        log_line("Codex CDP offline for >5s; exiting launcher");
                        break;
                    }
                }
            }
        }
        if last_ws_url.is_none() && Instant::now() >= wait_deadline {
            log_line("no Codex page found within 30 seconds; check debug port");
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

