use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const PACKAGED_EXEC_FLAG: &str = "--codex-plus-packaged-exec";
pub const HOST_PORT_WAIT_SECS: u64 = 20;
const ACTIVATION_TIMEOUT: Duration = Duration::from_secs(30);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const SCRUBBED_CODEX_ENV_VARS: [&str; 3] =
    ["ELECTRON_RUN_AS_NODE", "ELECTRON_NO_ASAR", "NODE_OPTIONS"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackagedExecSpec {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env_remove: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CodexInstall {
    pub package_family_name: Option<String>,
    pub app_id: Option<String>,
    pub executable: PathBuf,
}

pub(crate) fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn run_packaged_exec_if_invoked() -> Option<i32> {
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() >= 3 && args[1] == PACKAGED_EXEC_FLAG {
        let spec_path = PathBuf::from(&args[2]);
        let code = match execute_packaged_exec_spec_file(&spec_path) {
            Ok(()) => 0,
            Err(err) => {
                crate::log_line(&format!("packaged-exec error: {err:#}"));
                1
            }
        };
        return Some(code);
    }
    None
}

pub fn execute_packaged_exec_spec_file(spec_path: &Path) -> Result<()> {
    let raw = fs::read_to_string(spec_path)
        .with_context(|| format!("read exec spec {}", spec_path.display()))?;
    let spec: PackagedExecSpec = serde_json::from_str(&raw)
        .with_context(|| format!("parse exec spec {}", spec_path.display()))?;
    execute_packaged_exec_spec(&spec)
}

pub fn execute_packaged_exec_spec(spec: &PackagedExecSpec) -> Result<()> {
    let mut cmd = hidden_command(&spec.executable);
    cmd.args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(cwd) = &spec.cwd {
        cmd.current_dir(cwd);
    }
    for var in SCRUBBED_CODEX_ENV_VARS {
        cmd.env_remove(var);
    }
    for var in &spec.env_remove {
        cmd.env_remove(var);
    }
    cmd.spawn()
        .with_context(|| format!("spawn {}", spec.executable.display()))?;
    Ok(())
}

pub fn write_packaged_exec_spec(spec_path: &Path, spec: &PackagedExecSpec) -> Result<()> {
    if let Some(parent) = spec_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(spec)?;
    let mut file = fs::File::create(spec_path)?;
    file.write_all(json.as_bytes())?;
    file.flush()?;
    Ok(())
}

fn powershell_literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

// === Pure-Rust MSIX discovery helpers ===

fn parse_package_version(full_name: &str) -> Option<(u32, u32, u32, u32)> {
    // OpenAI.Codex_26.1218.6710.0_x64__2p2nqsd0c76g0
    let rest = full_name.split_once('_')?.1;
    let ver_str = rest.split('_').next()?;
    let mut nums = ver_str.split('.').map(|p| p.parse::<u32>().ok());
    Some((nums.next()??, nums.next()??, nums.next()??, nums.next()??))
}

pub fn derive_pfn_from_full_name(full_name: &str) -> Option<String> {
    let (pkg_name, rest) = full_name.split_once('_')?;
    let (_, publisher_id) = rest.rsplit_once("__")?;
    if pkg_name.is_empty() || publisher_id.is_empty() {
        return None;
    }
    Some(format!("{pkg_name}_{publisher_id}"))
}

pub fn parse_appx_manifest_application(xml: &str) -> Option<(String, String)> {
    let mut first_app: Option<(String, String)> = None;
    let mut rest = xml;
    while let Some(pos) = rest.find("<Application") {
        let after_tag = &rest[pos + "<Application".len()..];
        let next_ch = after_tag.chars().next();
        if !matches!(next_ch, Some(' ' | '\t' | '\r' | '\n')) {
            rest = after_tag;
            continue;
        }
        let end = after_tag.find('>')?;
        let attrs = &after_tag[..end];
        rest = &after_tag[end + 1..];

        let id = extract_xml_attr(attrs, "Id");
        let exe = extract_xml_attr(attrs, "Executable");
        if let (Some(id), Some(exe)) = (id, exe) {
            if id == "App" {
                return Some((id, exe));
            }
            if first_app.is_none() {
                first_app = Some((id, exe));
            }
        }
    }
    first_app
}

fn extract_xml_attr(attrs: &str, name: &str) -> Option<String> {
    let mut cur = attrs;
    while let Some(idx) = cur.find(name) {
        let before_ok = idx == 0
            || cur[..idx]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_whitespace());
        let after = &cur[idx + name.len()..];
        let after_trim = after.trim_start();
        if before_ok && let Some(after_eq) = after_trim.strip_prefix('=') {
            let val_part = after_eq.trim_start();
            let quote = val_part.chars().next()?;
            if quote == '"' || quote == '\'' {
                let inner = &val_part[quote.len_utf8()..];
                let end = inner.find(quote)?;
                return Some(inner[..end].to_string());
            }
        }
        cur = after;
    }
    None
}

#[cfg(windows)]
fn discover_codex_msix_registry() -> Option<CodexInstall> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            sub_key: *const u16,
            options: u32,
            sam: u32,
            result: *mut isize,
        ) -> i32;
        fn RegEnumKeyExW(
            hkey: isize,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_len: *mut u32,
            last_write: *mut u64,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: isize,
            value_name: *const u16,
            reserved: *mut u32,
            value_type: *mut u32,
            data: *mut u8,
            data_len: *mut u32,
        ) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    const HKEY_CURRENT_USER: isize = -2147483647;
    const KEY_READ: u32 = 0x20019;
    const ERROR_SUCCESS: i32 = 0;

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    let base_sub = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages";
    let base_w = wide(base_sub);
    let mut hbase: isize = 0;
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, base_w.as_ptr(), 0, KEY_READ, &mut hbase) }
        != ERROR_SUCCESS
    {
        return None;
    }

    let mut best: Option<((u32, u32, u32, u32), String)> = None;
    let mut index: u32 = 0;
    loop {
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                hbase,
                index,
                buf.as_mut_ptr(),
                &mut len,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        if rc != ERROR_SUCCESS {
            break;
        }
        index += 1;
        let name = String::from_utf16_lossy(&buf[..len as usize]);
        if name.starts_with("OpenAI.Codex_") {
            if let Some(ver) = parse_package_version(&name) {
                if best.as_ref().is_none_or(|(bver, _)| ver > *bver) {
                    best = Some((ver, name));
                }
            }
        }
    }

    let (_, full_name) = match best {
        Some(v) => v,
        None => {
            unsafe { RegCloseKey(hbase) };
            return None;
        }
    };

    let pkg_w = wide(&full_name);
    let mut hpkg: isize = 0;
    let open_rc = unsafe { RegOpenKeyExW(hbase, pkg_w.as_ptr(), 0, KEY_READ, &mut hpkg) };
    unsafe { RegCloseKey(hbase) };
    if open_rc != ERROR_SUCCESS {
        return None;
    }

    let val_name = wide("PackageRootFolder");
    let mut val_type: u32 = 0;
    let mut data_len: u32 = 0;
    let q1 = unsafe {
        RegQueryValueExW(
            hpkg,
            val_name.as_ptr(),
            core::ptr::null_mut(),
            &mut val_type,
            core::ptr::null_mut(),
            &mut data_len,
        )
    };
    if q1 != ERROR_SUCCESS || data_len == 0 {
        unsafe { RegCloseKey(hpkg) };
        return None;
    }
    let mut data = vec![0u8; data_len as usize];
    let q2 = unsafe {
        RegQueryValueExW(
            hpkg,
            val_name.as_ptr(),
            core::ptr::null_mut(),
            &mut val_type,
            data.as_mut_ptr(),
            &mut data_len,
        )
    };
    unsafe { RegCloseKey(hpkg) };
    if q2 != ERROR_SUCCESS {
        return None;
    }

    let u16s: Vec<u16> = data[..data_len as usize]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&c| c != 0)
        .collect();
    let root_str = String::from_utf16_lossy(&u16s);
    let root = PathBuf::from(root_str);
    let manifest_path = root.join("AppxManifest.xml");
    let xml = fs::read_to_string(&manifest_path).ok()?;
    let (app_id, exe_rel) = parse_appx_manifest_application(&xml)?;
    let exe_path = root.join(exe_rel.replace('/', "\\"));
    if !exe_path.exists() {
        return None;
    }
    Some(CodexInstall {
        package_family_name: derive_pfn_from_full_name(&full_name),
        app_id: Some(app_id),
        executable: exe_path,
    })
}

#[cfg(not(windows))]
fn discover_codex_msix_registry() -> Option<CodexInstall> {
    None
}

// === Pure Win32 process enumeration & termination ===

#[cfg(windows)]
pub fn find_processes_matching<F>(mut predicate: F) -> Vec<u32>
where
    F: FnMut(&str, &str) -> bool,
{
    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, th32_pid: u32) -> isize;
        fn Process32FirstW(snap: isize, pe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snap: isize, pe: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn QueryFullProcessImageNameW(
            process: isize,
            flags: u32,
            exe_name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: isize = -1;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    let mut matched = Vec::new();
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE || snap == 0 {
        return matched;
    }

    let mut pe: ProcessEntry32W = unsafe { core::mem::zeroed() };
    pe.dw_size = core::mem::size_of::<ProcessEntry32W>() as u32;

    if unsafe { Process32FirstW(snap, &mut pe) } != 0 {
        loop {
            let name_len = pe
                .sz_exe_file
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(pe.sz_exe_file.len());
            let exe_name = String::from_utf16_lossy(&pe.sz_exe_file[..name_len]);

            let mut full_path = String::new();
            if pe.th32_process_id != 0 {
                let h = unsafe {
                    OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pe.th32_process_id)
                };
                if h != 0 {
                    let mut buf = [0u16; 1024];
                    let mut len = buf.len() as u32;
                    if unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } != 0
                    {
                        full_path = String::from_utf16_lossy(&buf[..len as usize]);
                    }
                    unsafe { CloseHandle(h) };
                }
            }

            if predicate(&exe_name, &full_path) {
                matched.push(pe.th32_process_id);
            }

            if unsafe { Process32NextW(snap, &mut pe) } == 0 {
                break;
            }
        }
    }

    unsafe { CloseHandle(snap) };
    matched
}

#[cfg(not(windows))]
pub fn find_processes_matching<F>(_predicate: F) -> Vec<u32>
where
    F: FnMut(&str, &str) -> bool,
{
    Vec::new()
}

#[cfg(windows)]
pub fn terminate_processes_matching<F>(mut predicate: F)
where
    F: FnMut(&str, &str) -> bool,
{
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn TerminateProcess(process: isize, exit_code: u32) -> i32;
        fn QueryFullProcessImageNameW(h: isize, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    const PROCESS_TERMINATE: u32 = 0x0001;
    let me = std::process::id();
    for pid in find_processes_matching(&mut predicate) {
        if pid == 0 || pid == me {
            continue;
        }
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        let h = unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if h != 0 {
            unsafe {
                // A PID can be reused between enumeration and opening this handle.
                let mut buf = [0u16; 1024];
                let mut len = buf.len() as u32;
                if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 {
                    let path = String::from_utf16_lossy(&buf[..len as usize]);
                    if let Some((_, name)) = path.rsplit_once('\\')
                        && predicate(name, &path)
                    {
                        let _ = TerminateProcess(h, 1);
                    }
                }
                let _ = CloseHandle(h);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn terminate_processes_matching<F>(_predicate: F)
where
    F: FnMut(&str, &str) -> bool,
{
}

pub fn discover_codex_install() -> Result<CodexInstall> {
    // Fast pure-Rust registry + AppxManifest.xml discovery (< 5 ms, zero PowerShell).
    if let Some(found) = discover_codex_msix_registry() {
        return Ok(found);
    }

    // Fallback: PowerShell Get-AppxPackage
    let script = r#"
$ErrorActionPreference = 'Stop'
$pkg = Get-AppxPackage OpenAI.Codex | Sort-Object Version -Descending | Select-Object -First 1
if ($pkg) {
    $manifestPath = Join-Path $pkg.InstallLocation 'AppxManifest.xml'
    [xml]$m = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8
    $app = $m.Package.Applications.Application | Where-Object { $_.Id -eq 'App' } | Select-Object -First 1
    if (-not $app) {
        $app = $m.Package.Applications.Application | Select-Object -First 1
    }
    $exeRel = $app.Executable
    $exePath = Join-Path $pkg.InstallLocation $exeRel
    $out = [ordered]@{
        pfn = $pkg.PackageFamilyName
        appId = $app.Id
        executable = $exePath
    }
    $out | ConvertTo-Json -Compress
}
"#;
    let output = hidden_command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .stdin(Stdio::null())
        .output()
        .context("run powershell to discover OpenAI.Codex MSIX package")?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !stdout.is_empty() {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&stdout) {
                if let Some(exe) = val.get("executable").and_then(|v| v.as_str()) {
                    let exe_path = PathBuf::from(exe);
                    if exe_path.exists() {
                        return Ok(CodexInstall {
                            package_family_name: val
                                .get("pfn")
                                .and_then(|v| v.as_str())
                                .map(str::to_string),
                            app_id: val
                                .get("appId")
                                .and_then(|v| v.as_str())
                                .map(str::to_string),
                            executable: exe_path,
                        });
                    }
                }
            }
        }
    }

    // Fallback: standalone executable in %LOCALAPPDATA%\Programs
    if let Some(local_appdata) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        for candidate in [
            local_appdata.join("Programs").join("Codex").join("Codex.exe"),
            local_appdata.join("Programs").join("OpenAI Codex").join("ChatGPT.exe"),
            local_appdata.join("Programs").join("ChatGPT").join("ChatGPT.exe"),
        ] {
            if candidate.exists() {
                return Ok(CodexInstall {
                    package_family_name: None,
                    app_id: None,
                    executable: candidate,
                });
            }
        }
    }

    bail!("could not locate OpenAI.Codex MSIX package or standalone executable")
}

pub fn terminate_existing_codex(install: &CodexInstall) {
    terminate_processes_matching(|_, path| is_desktop_executable(install, path));

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(150));
        if !is_codex_desktop_running(install) {
            break;
        }
    }
}

pub fn is_codex_desktop_running(install: &CodexInstall) -> bool {
    !find_processes_matching(|_, path| is_desktop_executable(install, path)).is_empty()
}

fn is_desktop_executable(install: &CodexInstall, path: &str) -> bool {
    !path.is_empty() && install.executable.to_string_lossy().eq_ignore_ascii_case(path)
}

#[test]
fn qa_desktop_process_match_requires_known_path() {
    let install = CodexInstall {
        executable: PathBuf::from(r"C:\WindowsApps\OpenAI.Codex_1\app\ChatGPT.exe"),
        app_id: None,
        package_family_name: None,
    };
    assert!(is_desktop_executable(&install, r"c:\windowsapps\openai.codex_1\app\CHATGPT.exe"));
    assert!(!is_desktop_executable(&install, ""));
    assert!(!is_desktop_executable(&install, r"C:\OpenAI.Codex\CLI\codex.exe"));
}

pub fn build_activation_script(
    pfn: &str,
    app_id: &str,
    helper_exe: &Path,
    spec_path: &Path,
    wait_port: Option<u16>,
) -> String {
    let pfn_lit = powershell_literal(pfn);
    let app_id_lit = powershell_literal(app_id);
    let cmd_lit = powershell_literal(&helper_exe.to_string_lossy());
    let args_raw = format!("{PACKAGED_EXEC_FLAG} \"{}\"", spec_path.to_string_lossy());
    let args_lit = powershell_literal(&args_raw);

    let wait_block = if let Some(port) = wait_port {
        format!(
            r#"
$deadline = [DateTime]::UtcNow.AddSeconds({HOST_PORT_WAIT_SECS})
while ([DateTime]::UtcNow -lt $deadline) {{
    $client = New-Object System.Net.Sockets.TcpClient
    try {{
        $ar = $client.BeginConnect('127.0.0.1', {port}, $null, $null)
        if ($ar.AsyncWaitHandle.WaitOne(250, $false) -and $client.Connected) {{
            $client.EndConnect($ar)
            Write-Output "PORT_READY={port}"
            break
        }}
    }} catch {{}} finally {{
        $client.Close()
    }}
    Start-Sleep -Milliseconds 250
}}
"#
        )
    } else {
        String::new()
    };

    format!(
        r#"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Import-Module Appx -ErrorAction SilentlyContinue
$proc = Invoke-CommandInDesktopPackage -PackageFamilyName {pfn_lit} -AppId {app_id_lit} -Command {cmd_lit} -Args {args_lit} -PreventBreakaway
Write-Output "ACTIVATED=$($proc.Id)"
{wait_block}
"#
    )
}

pub fn launch_codex_with_cdp(
    install: &CodexInstall,
    state_dir: &Path,
    debug_port: u16,
) -> Result<()> {
    let args = vec![format!("--remote-debugging-port={debug_port}")];
    let spec = PackagedExecSpec {
        executable: install.executable.clone(),
        args: args.clone(),
        cwd: install.executable.parent().map(Path::to_path_buf),
        env_remove: SCRUBBED_CODEX_ENV_VARS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    };

    if let (Some(pfn), Some(app_id)) = (&install.package_family_name, &install.app_id) {
        let spec_path = state_dir.join("packaged-launch-main.exec.json");
        write_packaged_exec_spec(&spec_path, &spec)?;
        let current_exe = std::env::current_exe().context("resolve current exe path")?;
        let script = build_activation_script(pfn, app_id, &current_exe, &spec_path, Some(debug_port));

        crate::log_line(&format!(
            "activating MSIX {pfn}!{app_id} exe={} port={debug_port}",
            install.executable.display()
        ));

        let mut child = hidden_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("spawn powershell for Invoke-CommandInDesktopPackage")?;

        let deadline = Instant::now() + ACTIVATION_TIMEOUT;
        loop {
            match child.try_wait()? {
                Some(_) => {
                    let output = child.wait_with_output()?;
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    crate::log_line(&format!(
                        "activation exit={} stdout={} stderr={}",
                        output.status,
                        stdout.trim().replace('\n', " | "),
                        stderr.trim().replace('\n', " | ")
                    ));
                    if !output.status.success() {
                        bail!("Invoke-CommandInDesktopPackage failed: {}", stderr.trim());
                    }
                    break;
                }
                None if Instant::now() >= deadline => {
                    let _ = child.kill();
                    bail!("Invoke-CommandInDesktopPackage timed out after {:?}", ACTIVATION_TIMEOUT);
                }
                None => std::thread::sleep(Duration::from_millis(150)),
            }
        }
        Ok(())
    } else {
        crate::log_line(&format!(
            "launching standalone exe={} port={debug_port}",
            install.executable.display()
        ));
        execute_packaged_exec_spec(&spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_spec_roundtrips_json() {
        let spec = PackagedExecSpec {
            executable: PathBuf::from(r"C:\Program Files\WindowsApps\OpenAI.Codex\app\ChatGPT.exe"),
            args: vec!["--remote-debugging-port=9229".to_string()],
            cwd: Some(PathBuf::from(r"C:\Program Files\WindowsApps\OpenAI.Codex\app")),
            env_remove: vec!["ELECTRON_RUN_AS_NODE".to_string()],
        };
        let s = serde_json::to_string(&spec).unwrap();
        let back: PackagedExecSpec = serde_json::from_str(&s).unwrap();
        assert_eq!(back, spec);
    }

    #[test]
    fn activation_script_escapes_single_quotes() {
        let script = build_activation_script(
            "OpenAI.Codex_2p2nqsd0c76g0",
            "App",
            Path::new(r"C:\Users\o'neil\Codex launcher.exe"),
            Path::new(r"C:\Users\o'neil\spec.json"),
            Some(9229),
        );
        assert!(script.contains("Invoke-CommandInDesktopPackage"));
        assert!(script.contains("o''neil"));
        assert!(script.contains("PORT_READY=9229"));
    }

    #[test]
    fn derives_pfn_and_parses_appx_manifest() {
        assert_eq!(
            derive_pfn_from_full_name("OpenAI.Codex_26.1218.6710.0_x64__2p2nqsd0c76g0").as_deref(),
            Some("OpenAI.Codex_2p2nqsd0c76g0")
        );
        let xml = r#"
<Package>
  <Applications>
    <Application Id="Other" Executable="app/other.exe" />
    <Application Id="App" Executable="app/ChatGPT.exe" />
  </Applications>
</Package>"#;
        assert_eq!(
            parse_appx_manifest_application(xml),
            Some(("App".to_string(), "app/ChatGPT.exe".to_string()))
        );
        assert_eq!(
            parse_package_version("OpenAI.Codex_26.1218.6710.0_x64__2p2nqsd0c76g0"),
            Some((26, 1218, 6710, 0))
        );
    }

    #[cfg(windows)]
    #[test]
    fn registry_discovers_local_codex_if_installed() {
        if let Some(install) = discover_codex_msix_registry() {
            assert!(install.executable.exists());
            assert!(install.package_family_name.is_some());
        }
    }
}
