use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};

use crate::packaged_launch::terminate_processes_matching;

const MARKETPLACE_NAME: &str = "codex-observer-local";
const PLUGIN_NAME: &str = "codex-observer";
const PLUGIN_KEY: &str = "codex-observer@codex-observer-local";

pub struct InstallArgs {
    pub uninstall: bool,
    pub kill: bool,
    pub relaunch: bool,
    pub source_dir: Option<PathBuf>,
}

pub fn parse_cli_args(args: &[OsString]) -> Option<InstallArgs> {
    let mut is_install = false;
    let mut uninstall = false;
    let mut kill = false;
    let mut relaunch = false;
    let mut source_dir = None;

    let mut i = 1;
    while i < args.len() {
        let a = args[i].to_string_lossy();
        match a.as_ref() {
            "--install" | "-Install" => is_install = true,
            "--uninstall" | "-Uninstall" => uninstall = true,
            "--kill" | "-Kill" => kill = true,
            "--relaunch" | "-Relaunch" => relaunch = true,
            "--source" | "-Source" => {
                if let Some(next) = args.get(i + 1) {
                    source_dir = Some(PathBuf::from(next));
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if !is_install && !uninstall {
        return None;
    }
    Some(InstallArgs {
        uninstall,
        kill,
        relaunch,
        source_dir,
    })
}

pub fn run_cli(opts: InstallArgs) -> i32 {
    #[cfg(windows)]
    unsafe {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(pid: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }

    let result = if opts.uninstall {
        run_uninstall(opts.kill, opts.relaunch)
    } else {
        run_install(opts.source_dir.as_deref(), opts.kill, opts.relaunch)
    };
    match result {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("[!] Error: {err:#}");
            1
        }
    }
}

fn codex_home_dir() -> Result<PathBuf> {
    if let Some(h) = std::env::var_os("CODEX_HOME").filter(|h| !h.is_empty()) {
        return Ok(PathBuf::from(h));
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .context("USERPROFILE/HOME not set")?;
    Ok(PathBuf::from(home).join(".codex"))
}

fn desktop_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(p) = get_desktop_known_folder() {
            return Ok(p);
        }
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .context("USERPROFILE/HOME not set")?;
    Ok(PathBuf::from(home).join("Desktop"))
}

fn resolve_source_root(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(dir) = explicit {
        if dir.join(".agents").join("plugins").join("marketplace.json").is_file() {
            return Ok(dir.to_path_buf());
        }
        bail!("Invalid --source directory (missing .agents/plugins/marketplace.json): {}", dir.display());
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent();
        for _ in 0..6 {
            let Some(dir) = cur else { break };
            if dir.join(".agents").join("plugins").join("marketplace.json").is_file() {
                return Ok(dir.to_path_buf());
            }
            cur = dir.parent();
        }
    }
    let cwd = std::env::current_dir()?;
    if cwd.join(".agents").join("plugins").join("marketplace.json").is_file() {
        return Ok(cwd);
    }
    bail!("Could not locate plugin package root (.agents/plugins/marketplace.json). Pass --source <dir>.");
}

fn stop_launcher_and_codex(stop_codex: bool, deployed_exe: &Path, legacy_exe: &Path) {
    let dep_l = deployed_exe.to_string_lossy().to_ascii_lowercase();
    let leg_l = legacy_exe.to_string_lossy().to_ascii_lowercase();
    terminate_processes_matching(|name, path| {
        if name.eq_ignore_ascii_case("codex launcher.exe") {
            let p = path.to_ascii_lowercase();
            return p == dep_l || p == leg_l;
        }
        false
    });
    if stop_codex {
        terminate_processes_matching(|name, path| {
            let n = name.to_ascii_lowercase();
            let p = path.to_ascii_lowercase();
            (n == "chatgpt.exe" || n == "codex.exe") && p.contains("\\windowsapps\\openai.codex_")
        });
        std::thread::sleep(Duration::from_millis(800));
    } else {
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst).with_context(|| format!("create dir {}", dst.display()))?;
    for entry in fs::read_dir(src).with_context(|| format!("read dir {}", src.display()))? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let ft = entry.file_type()?;
        if ft.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if ft.is_file() {
            let same_file = match (fs::canonicalize(&src_path), fs::canonicalize(&dst_path)) {
                (Ok(a), Ok(b)) => a == b,
                _ => false,
            };
            if same_file {
                continue;
            }
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!("copy {} -> {}", src_path.display(), dst_path.display())
            })?;
        }
    }
    Ok(())
}

fn strip_observer_keys(mut table: toml::Table) -> toml::Table {
    if let Some(toml::Value::Table(plugins)) = table.get_mut("plugins") {
        plugins.remove(PLUGIN_KEY);
        if plugins.is_empty() {
            table.remove("plugins");
        }
    }
    if let Some(toml::Value::Table(marketplaces)) = table.get_mut("marketplaces") {
        marketplaces.remove(MARKETPLACE_NAME);
        if marketplaces.is_empty() {
            table.remove("marketplaces");
        }
    }
    table
}

fn build_updated_config_toml(orig: &str, deployed_root: &Path, enable: bool) -> Result<String> {
    let orig_no_bom = orig.strip_prefix('\u{feff}').unwrap_or(orig);
    let orig_table: toml::Table =
        toml::from_str(orig_no_bom).context("parse existing config.toml")?;

    // TOML also permits dotted keys, inline tables, and whitespace around dots.
    // Edit the parsed tree so a header-like line in a multiline string is never removed.
    let mut doc = orig_no_bom.parse::<toml_edit::DocumentMut>()?;
    let mut changed = false;
    for (section, key) in [("marketplaces", MARKETPLACE_NAME), ("plugins", PLUGIN_KEY)] {
        if !doc.contains_key(section) {
            if !enable {
                continue;
            }
            let mut parent = toml_edit::Table::new();
            parent.set_implicit(true);
            doc.insert(section, toml_edit::Item::Table(parent));
        }
        let parent = doc[section].as_table_like_mut().context("expected a TOML table")?;
        if enable {
            if !parent.contains_key(key) {
                parent.insert(key, toml_edit::Item::Table(toml_edit::Table::new()));
            }
            let entry = parent.get_mut(key).and_then(toml_edit::Item::as_table_like_mut)
                .context("expected a plugin or marketplace table")?;
            if section == "plugins" {
                entry.insert("enabled", toml_edit::value(true));
            } else {
                entry.insert("source_type", toml_edit::value("local"));
                entry.insert("source", toml_edit::value(deployed_root.to_string_lossy().as_ref()));
            }
            changed = true;
        } else if parent.remove(key).is_some() {
            if parent.is_empty() {
                doc.remove(section);
            }
            changed = true;
        }
    }
    if !changed {
        return Ok(orig.to_owned());
    }
    let mut result = doc.to_string();
    if orig.contains("\r\n") {
        result = result.replace("\r\n", "\n").replace('\n', "\r\n");
    }

    let new_table: toml::Table =
        toml::from_str(&result).context("validate updated config.toml syntax")?;
    if strip_observer_keys(orig_table) != strip_observer_keys(new_table) {
        bail!("Unrelated config.toml entries would change; aborting safely.");
    }
    if orig.starts_with('\u{feff}') {
        result.insert(0, '\u{feff}');
    }
    Ok(result)
}

// Validate the proposed edit before stopping the running client. The actual
// update reads the file again in case Codex flushed changes on shutdown.
fn check_config(home: &Path, root: &Path, enable: bool) -> Result<()> {
    let path = home.join("config.toml");
    if path.try_exists()? {
        build_updated_config_toml(&fs::read_to_string(path)?, root, enable)?;
    }
    Ok(())
}

fn update_codex_config(codex_home: &Path, deployed_root: &Path, enable: bool) -> Result<()> {
    let config_toml = codex_home.join("config.toml");
    let config_bak = codex_home.join("config.toml.before-codex-observer.bak");

    if !config_toml.exists() {
        if !enable {
            return Ok(());
        }
        fs::create_dir_all(codex_home)?;
        fs::write(&config_toml, "")?;
    }

    if enable && !config_bak.exists() {
        fs::copy(&config_toml, &config_bak)?;
    }

    let orig = fs::read_to_string(&config_toml)
        .with_context(|| format!("read {}", config_toml.display()))?;
    let updated = build_updated_config_toml(&orig, deployed_root, enable)?;
    if updated == orig {
        return Ok(());
    }

    let tmp_name = format!(
        "config.toml.{}.tmp",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let tmp = codex_home.join(tmp_name);
    fs::write(&tmp, updated.as_bytes())?;

    if !matches!(fs::read_to_string(&config_toml), Ok(current) if current == orig) {
        let _ = fs::remove_file(&tmp);
        bail!("config.toml changed during update. Please retry.");
    }

    replace_file_atomic(&tmp, &config_toml)
}

#[cfg(windows)]
fn replace_file_atomic(src: &Path, dst: &Path) -> Result<()> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let s: Vec<u16> = OsStr::new(src).encode_wide().chain(Some(0)).collect();
    let d: Vec<u16> = OsStr::new(dst).encode_wide().chain(Some(0)).collect();
    if unsafe { MoveFileExW(s.as_ptr(), d.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } == 0 {
        let err = std::io::Error::last_os_error();
        let _ = fs::remove_file(src);
        bail!("MoveFileExW {} -> {}: {err}", src.display(), dst.display());
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_file_atomic(src: &Path, dst: &Path) -> Result<()> {
    fs::rename(src, dst)?;
    Ok(())
}

fn is_reparse_point(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        fs::symlink_metadata(path)
            .map(|m| (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        fs::symlink_metadata(path)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    }
}

fn run_install(source: Option<&Path>, kill: bool, relaunch: bool) -> Result<()> {
    let repo_root = resolve_source_root(source)?;
    let codex_home = codex_home_dir()?;
    let local_marketplaces = codex_home.join("plugins").join("local-marketplaces");
    let deployed_root = local_marketplaces.join(MARKETPLACE_NAME);
    let deployed_runtime = deployed_root
        .join("plugins")
        .join(PLUGIN_NAME)
        .join("runtime");
    let deployed_exe = deployed_runtime.join("Codex launcher.exe");
    let deployed_icon = deployed_runtime.join("app.ico");

    let legacy_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("CodexObserverLauncher");
    let legacy_exe = legacy_dir.join("Codex launcher.exe");
    let legacy_icon = legacy_dir.join("app.ico");
    let legacy_bak = legacy_dir.join("ChatGPT.lnk.orig.bak");

    let desktop = desktop_dir()?;
    let shortcut_path = desktop.join("ChatGPT.lnk");
    let desktop_launcher = desktop.join("Codex launcher.exe");
    let shortcut_backup = deployed_root.join("ChatGPT.lnk.orig.bak");

    let src_agents = repo_root.join(".agents");
    let src_plugins = repo_root.join("plugins");
    let src_exe = src_plugins
        .join(PLUGIN_NAME)
        .join("runtime")
        .join("Codex launcher.exe");
    if !src_exe.is_file() {
        bail!("Missing plugin runtime binary: {}", src_exe.display());
    }

    if is_reparse_point(&deployed_root) {
        bail!("Unsafe deployment path: {}", deployed_root.display());
    }
    check_config(&codex_home, &deployed_root, true)?;
    println!("[1/5] Backing up original shortcut...");
    fs::create_dir_all(&deployed_root)?;
    if !shortcut_backup.try_exists()? {
        if legacy_bak.is_file() {
            fs::copy(&legacy_bak, &shortcut_backup)?;
        } else if shortcut_path.is_file() {
            let target = read_shortcut_target(&shortcut_path)?;
            let t_low = target.to_ascii_lowercase();
            let dep_low = deployed_exe.to_string_lossy().to_ascii_lowercase();
            let leg_low = legacy_exe.to_string_lossy().to_ascii_lowercase();
            if t_low == dep_low || t_low == leg_low {
                bail!("Cannot preserve original shortcut (already points to launcher and no backup exists).");
            }
            fs::copy(&shortcut_path, &shortcut_backup)?;
        } else {
            bail!("Original ChatGPT.lnk not found and no backup exists.");
        }
    }

    println!("[2/5] Stopping running launcher and deploying plugin package...");
    stop_launcher_and_codex(kill, &deployed_exe, &legacy_exe);
    copy_dir_recursive(&src_agents, &deployed_root.join(".agents"))?;
    copy_dir_recursive(&src_plugins, &deployed_root.join("plugins"))?;

    let src_bytes = fs::read(&src_exe)?;
    let dst_bytes = fs::read(&deployed_exe)?;
    if src_bytes != dst_bytes {
        bail!("Runtime copy verification failed");
    }
    println!("  Deployed to: {}", deployed_root.display());

    println!("[3/5] Registering plugin {PLUGIN_KEY} in config.toml...");
    update_codex_config(&codex_home, &deployed_root, true)?;

    println!("[4/5] Binding Desktop ChatGPT.lnk to plugin runtime...");
    let tmp_lnk = desktop.join(format!(
        "Observer-{}.lnk",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let icon_path = if deployed_icon.is_file() {
        &deployed_icon
    } else {
        &deployed_exe
    };
    create_shortcut(
        &tmp_lnk,
        &deployed_exe,
        &deployed_runtime,
        icon_path,
        "Codex (with Codex Observer)",
    )?;
    replace_file_atomic(&tmp_lnk, &shortcut_path)?;

    println!("[5/5] Cleaning legacy files and refreshing icons...");
    for f in [&desktop_launcher, &legacy_exe, &legacy_icon] {
        if f.is_file() {
            let _ = fs::remove_file(f);
            println!("  Removed legacy: {}", f.display());
        }
    }
    refresh_shell_icons();

    if relaunch {
        println!("Relaunching Codex...");
        shell_open(&shortcut_path);
    }
    println!("[OK] Codex Observer plugin installed.");
    Ok(())
}

fn run_uninstall(kill: bool, relaunch: bool) -> Result<()> {
    let codex_home = codex_home_dir()?;
    let deployed_root = codex_home
        .join("plugins")
        .join("local-marketplaces")
        .join(MARKETPLACE_NAME);
    let cache_dir = codex_home.join("plugins").join("cache").join(MARKETPLACE_NAME);
    let deployed_exe = deployed_root
        .join("plugins")
        .join(PLUGIN_NAME)
        .join("runtime")
        .join("Codex launcher.exe");

    let legacy_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("CodexObserverLauncher");
    let legacy_exe = legacy_dir.join("Codex launcher.exe");
    let legacy_bak = legacy_dir.join("ChatGPT.lnk.orig.bak");

    let desktop = desktop_dir()?;
    let shortcut_path = desktop.join("ChatGPT.lnk");
    let shortcut_backup = deployed_root.join("ChatGPT.lnk.orig.bak");

    if let (Ok(cur_exe), Ok(dep_root)) = (std::env::current_exe(), fs::canonicalize(&deployed_root)) {
        if let Ok(cur_can) = fs::canonicalize(&cur_exe) {
            if cur_can.starts_with(&dep_root) {
                bail!("Cannot uninstall using the binary inside {}. Run uninstall from the plugin package folder instead.", dep_root.display());
            }
        }
    }

    if !shortcut_backup.is_file() && !legacy_bak.is_file() {
        bail!("Original shortcut backup missing. No changes made.");
    }

    for dir in [&deployed_root, &cache_dir] {
        if is_reparse_point(dir) {
            bail!("Unsafe reparse point detected at {}", dir.display());
        }
    }
    check_config(&codex_home, &deployed_root, false)?;
    println!("[1/4] Stopping running launcher...");
    stop_launcher_and_codex(kill, &deployed_exe, &legacy_exe);

    println!("[2/4] Removing plugin registration from config.toml...");
    update_codex_config(&codex_home, &deployed_root, false)?;

    println!("[3/4] Restoring original Desktop ChatGPT.lnk...");
    let bak = if shortcut_backup.is_file() {
        &shortcut_backup
    } else {
        &legacy_bak
    };
    // Never truncate the live shortcut if reading the backup fails midway.
    let restored = desktop.join(format!("Observer-restore-{}.lnk", std::process::id()));
    if let Err(err) = fs::copy(bak, &restored) {
        let _ = fs::remove_file(&restored);
        return Err(err.into());
    }
    replace_file_atomic(&restored, &shortcut_path)?;

    println!("[4/4] Cleaning deployed plugin directory and cache...");
    for dir in [&deployed_root, &cache_dir] {
        if dir.exists() {
            if is_reparse_point(dir) {
                bail!("Unsafe reparse point detected at {}", dir.display());
            }
            fs::remove_dir_all(dir)?;
            println!("  Removed: {}", dir.display());
        }
    }
    refresh_shell_icons();

    if relaunch && shortcut_path.is_file() {
        shell_open(&shortcut_path);
    }
    println!("[OK] Uninstalled and restored stock Codex shortcut.");
    Ok(())
}

// === Native Win32 Shell / COM helpers ===

#[cfg(windows)]
mod win_shell {
    use super::*;
    use core::ffi::c_void;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_SHELL_LINK: Guid = Guid {
        data1: 0x00021401,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_ISHELL_LINK_W: Guid = Guid {
        data1: 0x000214F9,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_IPERSIST_FILE: Guid = Guid {
        data1: 0x0000010B,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const FOLDERID_DESKTOP: Guid = Guid {
        data1: 0xB4BFCC3A,
        data2: 0xDB2C,
        data3: 0x424C,
        data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
    };

    const CLSCTX_INPROC_SERVER: u32 = 1;
    const COINIT_APARTMENTTHREADED: u32 = 2;
    const STGM_READ: u32 = 0;

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, init: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            clsid: *const Guid,
            outer: *mut c_void,
            cls_ctx: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
        fn CoTaskMemFree(pv: *mut c_void);
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(event_id: u32, flags: u32, item1: *const c_void, item2: *const c_void);
        fn SHGetKnownFolderPath(
            rfid: *const Guid,
            flags: u32,
            token: isize,
            path: *mut *mut u16,
        ) -> i32;
        fn ShellExecuteW(
            hwnd: isize,
            op: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(Some(0)).collect()
    }

    fn check_hr(hr: i32, ctx: &str) -> Result<()> {
        if hr < 0 {
            bail!("{ctx} failed with HRESULT 0x{:08X}", hr as u32);
        }
        Ok(())
    }

    unsafe fn vtable_fn<T: Copy>(obj: *mut c_void, index: usize) -> T {
        unsafe {
            let vtbl = *(obj as *const *const usize);
            let fp = *vtbl.add(index);
            core::mem::transmute_copy(&fp)
        }
    }

    struct ComGuard {
        should_uninit: bool,
    }
    impl ComGuard {
        fn init() -> Self {
            let hr = unsafe { CoInitializeEx(core::ptr::null_mut(), COINIT_APARTMENTTHREADED) };
            Self {
                should_uninit: hr >= 0,
            }
        }
    }
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    struct ComPtr(*mut c_void);
    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                        vtable_fn(self.0, 2);
                    release(self.0);
                }
            }
        }
    }

    pub fn get_desktop_known_folder() -> Option<PathBuf> {
        unsafe {
            let mut ptr: *mut u16 = core::ptr::null_mut();
            if SHGetKnownFolderPath(&FOLDERID_DESKTOP, 0, 0, &mut ptr) < 0 || ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = core::slice::from_raw_parts(ptr, len);
            let path = PathBuf::from(String::from_utf16_lossy(slice));
            CoTaskMemFree(ptr as *mut c_void);
            Some(path)
        }
    }

    pub fn create_shortcut(
        lnk_path: &Path,
        target: &Path,
        work_dir: &Path,
        icon: &Path,
        description: &str,
    ) -> Result<()> {
        let _com = ComGuard::init();
        unsafe {
            let mut link_raw: *mut c_void = core::ptr::null_mut();
            check_hr(
                CoCreateInstance(
                    &CLSID_SHELL_LINK,
                    core::ptr::null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_ISHELL_LINK_W,
                    &mut link_raw,
                ),
                "CoCreateInstance(ShellLink)",
            )?;
            let link = ComPtr(link_raw);

            let set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
                vtable_fn(link.0, 20);
            let set_wd: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
                vtable_fn(link.0, 9);
            let set_desc: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 =
                vtable_fn(link.0, 7);
            let set_icon: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                vtable_fn(link.0, 17);
            let set_show: unsafe extern "system" fn(*mut c_void, i32) -> i32 =
                vtable_fn(link.0, 15);
            let qi: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                vtable_fn(link.0, 0);

            check_hr(set_path(link.0, wide(target.as_os_str()).as_ptr()), "SetPath")?;
            check_hr(
                set_wd(link.0, wide(work_dir.as_os_str()).as_ptr()),
                "SetWorkingDirectory",
            )?;
            check_hr(
                set_desc(link.0, wide(OsStr::new(description)).as_ptr()),
                "SetDescription",
            )?;
            check_hr(
                set_icon(link.0, wide(icon.as_os_str()).as_ptr(), 0),
                "SetIconLocation",
            )?;
            check_hr(set_show(link.0, 1), "SetShowCmd")?;

            let mut pf_raw: *mut c_void = core::ptr::null_mut();
            check_hr(qi(link.0, &IID_IPERSIST_FILE, &mut pf_raw), "QueryInterface(IPersistFile)")?;
            let pf = ComPtr(pf_raw);

            let save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32 =
                vtable_fn(pf.0, 6);
            check_hr(
                save(pf.0, wide(lnk_path.as_os_str()).as_ptr(), 1),
                "IPersistFile::Save",
            )?;
        }
        Ok(())
    }

    pub fn read_shortcut_target(lnk_path: &Path) -> Result<String> {
        let _com = ComGuard::init();
        unsafe {
            let mut link_raw: *mut c_void = core::ptr::null_mut();
            check_hr(
                CoCreateInstance(
                    &CLSID_SHELL_LINK,
                    core::ptr::null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_ISHELL_LINK_W,
                    &mut link_raw,
                ),
                "CoCreateInstance(ShellLink)",
            )?;
            let link = ComPtr(link_raw);
            let qi: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                vtable_fn(link.0, 0);
            let mut pf_raw: *mut c_void = core::ptr::null_mut();
            check_hr(qi(link.0, &IID_IPERSIST_FILE, &mut pf_raw), "QueryInterface(IPersistFile)")?;
            let pf = ComPtr(pf_raw);

            let load: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32 =
                vtable_fn(pf.0, 5);
            check_hr(
                load(pf.0, wide(lnk_path.as_os_str()).as_ptr(), STGM_READ),
                "IPersistFile::Load",
            )?;

            let get_path: unsafe extern "system" fn(
                *mut c_void,
                *mut u16,
                i32,
                *mut c_void,
                u32,
            ) -> i32 = vtable_fn(link.0, 3);
            let mut buf = [0u16; 1024];
            check_hr(
                get_path(link.0, buf.as_mut_ptr(), buf.len() as i32, core::ptr::null_mut(), 0),
                "GetPath",
            )?;
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Ok(String::from_utf16_lossy(&buf[..len]))
        }
    }

    pub fn refresh_shell_icons() {
        unsafe {
            SHChangeNotify(0x0800_0000, 0, core::ptr::null(), core::ptr::null());
        }
    }

    pub fn shell_open(path: &Path) {
        unsafe {
            let op = wide(OsStr::new("open"));
            let file = wide(path.as_os_str());
            let _ = ShellExecuteW(0, op.as_ptr(), file.as_ptr(), core::ptr::null(), core::ptr::null(), 1);
        }
    }
}

#[cfg(windows)]
use win_shell::{
    create_shortcut, get_desktop_known_folder, read_shortcut_target, refresh_shell_icons,
    shell_open,
};

#[cfg(not(windows))]
fn create_shortcut(_: &Path, _: &Path, _: &Path, _: &Path, _: &str) -> Result<()> {
    bail!("Windows only")
}
#[cfg(not(windows))]
fn read_shortcut_target(_: &Path) -> Result<String> {
    bail!("Windows only")
}
#[cfg(not(windows))]
fn refresh_shell_icons() {}
#[cfg(not(windows))]
fn shell_open(_: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_config_update_preserves_unrelated_keys() {
        let orig = r#"model = "gpt-6.3-astra"

[marketplaces.openai-bundled]
source_type = "local"
source = 'C:\bundle'

[plugins."browser@openai-bundled"]
enabled = true
"#;
        let root = Path::new(r"C:\Users\demo\.codex\plugins\local-marketplaces\codex-observer-local");
        let enabled = build_updated_config_toml(orig, root, true).unwrap();
        let parsed: toml::Table = toml::from_str(&enabled).unwrap();
        assert_eq!(parsed["model"].as_str(), Some("gpt-6.3-astra"));
        assert!(parsed["marketplaces"][MARKETPLACE_NAME].is_table());
        assert_eq!(
            parsed["plugins"][PLUGIN_KEY]["enabled"].as_bool(),
            Some(true)
        );

        let disabled = build_updated_config_toml(&enabled, root, false).unwrap();
        let parsed_off: toml::Table = toml::from_str(&disabled).unwrap();
        assert_eq!(parsed_off["model"].as_str(), Some("gpt-6.3-astra"));
        assert!(parsed_off["marketplaces"].get(MARKETPLACE_NAME).is_none());
        assert!(parsed_off["plugins"].get(PLUGIN_KEY).is_none());

        let single_quoted = r#"model = "gpt-6.3-astra"

[marketplaces.'codex-observer-local']
source_type = "local"
source = 'C:\old'

[plugins.'codex-observer@codex-observer-local']
enabled = false
"#;
        let cleaned = build_updated_config_toml(single_quoted, root, false).unwrap();
        let parsed_cleaned: toml::Table = toml::from_str(&cleaned).unwrap();
        assert_eq!(parsed_cleaned["model"].as_str(), Some("gpt-6.3-astra"));
        assert!(parsed_cleaned.get("marketplaces").is_none());
        assert!(parsed_cleaned.get("plugins").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn shortcut_roundtrip_temp_lnk() {
        let dir = std::env::temp_dir();
        let lnk = dir.join(format!("observer-lnk-test-{}.lnk", std::process::id()));
        let target = Path::new(r"C:\Windows\System32\notepad.exe");
        create_shortcut(&lnk, target, Path::new(r"C:\Windows\System32"), target, "Test").unwrap();
        let got = read_shortcut_target(&lnk).unwrap();
        let _ = fs::remove_file(&lnk);
        assert!(got.eq_ignore_ascii_case(r"C:\Windows\System32\notepad.exe"), "got={got}");
    }
}

#[test]
fn qa_uninstall_dotted_config() {
    let orig = r#"plugins."codex-observer@codex-observer-local".enabled = true
plugins."other@local".enabled = true
[ marketplaces . "codex-observer-local" ] # managed
source_type = "local"
"#;
    let root = Path::new(r"C:\local");
    let off = build_updated_config_toml(orig, root, false).unwrap();
    let parsed: toml::Table = toml::from_str(&off).unwrap();
    assert!(parsed["plugins"].get(PLUGIN_KEY).is_none());
    assert!(parsed.get("marketplaces").is_none());
    let on = build_updated_config_toml(orig, root, true).unwrap();
    let parsed: toml::Table = toml::from_str(&on).unwrap();
    assert_eq!(parsed["plugins"]["other@local"]["enabled"].as_bool(), Some(true));
    assert_eq!(parsed["marketplaces"][MARKETPLACE_NAME]["source"].as_str(), root.to_str());
}

#[test]
fn qa_config_inline_and_multiline_preserved() {
    let root = Path::new(r"C:\目录\A B");
    let orig = "\u{feff}plugins = { other = { enabled = true } }\r\nnote = '''\r\n[marketplaces.codex-observer-local]\r\nkeep this\r\n'''\r\n";
    let on = build_updated_config_toml(orig, root, true).unwrap();
    assert!(on.starts_with('\u{feff}'));
    assert!(on.contains("keep this"));
    assert_eq!(build_updated_config_toml(&on, root, true).unwrap(), on);
    let off = build_updated_config_toml(&on, root, false).unwrap();
    assert!(!off.contains(PLUGIN_KEY));
    assert!(off.contains("other"));
}
