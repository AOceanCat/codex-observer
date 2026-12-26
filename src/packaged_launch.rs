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

fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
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

pub fn discover_codex_install() -> Result<CodexInstall> {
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
    let exe_stem = install
        .executable
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("ChatGPT");
    let script = format!(
        r#"
$ErrorActionPreference = 'SilentlyContinue'
$names = @('codex', {})
foreach ($n in $names) {{
    Get-Process -Name $n -ErrorAction SilentlyContinue | Where-Object {{
        -not $_.Path -or $_.Path -like '*OpenAI.Codex*' -or $_.Name -eq 'codex'
    }} | Stop-Process -Force -ErrorAction SilentlyContinue
}}
"#,
        powershell_literal(exe_stem)
    );
    let _ = hidden_command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(250));
        let check = hidden_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!(
                    "@(Get-Process -Name {} -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -like '*OpenAI.Codex*' }}).Count",
                    powershell_literal(exe_stem)
                ),
            ])
            .output();
        if let Ok(out) = check {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if s == "0" || s.is_empty() {
                break;
            }
        } else {
            break;
        }
    }
}

pub fn is_codex_desktop_running(install: &CodexInstall) -> bool {
    let exe_stem = install
        .executable
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("ChatGPT");
    let output = hidden_command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "@(Get-Process -Name {} -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -like '*OpenAI.Codex*' }}).Count",
                powershell_literal(exe_stem)
            ),
        ])
        .output();
    match output {
        Ok(out) => {
            let count = String::from_utf8_lossy(&out.stdout)
                .trim()
                .parse::<u32>()
                .unwrap_or(0);
            count > 0
        }
        Err(_) => false,
    }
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
}
