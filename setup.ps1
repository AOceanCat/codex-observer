param(
    [switch]$Uninstall,
    [switch]$Kill,
    [switch]$Relaunch
)

$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$CodexHome = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $env:USERPROFILE ".codex" }
$ConfigToml = Join-Path $CodexHome "config.toml"
$ConfigBak = Join-Path $CodexHome "config.toml.before-codex-observer.bak"

$MarketplaceName = "codex-observer-local"
$PluginName = "codex-observer"
$PluginKey = "$PluginName@$MarketplaceName"

$LocalMarketplacesRoot = Join-Path $CodexHome "plugins\local-marketplaces"
$DeployedRoot = Join-Path $LocalMarketplacesRoot $MarketplaceName
$PluginCacheDir = Join-Path $CodexHome "plugins\cache\$MarketplaceName"
$DeployedRuntimeDir = Join-Path $DeployedRoot "plugins\$PluginName\runtime"
$DeployedExe = Join-Path $DeployedRuntimeDir "Codex launcher.exe"
$DeployedIcon = Join-Path $DeployedRuntimeDir "app.ico"

$LegacyDir = Join-Path $env:LOCALAPPDATA "CodexObserverLauncher"
$LegacyExe = Join-Path $LegacyDir "Codex launcher.exe"
$LegacyIcon = Join-Path $LegacyDir "app.ico"
$LegacyBak = Join-Path $LegacyDir "ChatGPT.lnk.orig.bak"

$DesktopDir = [Environment]::GetFolderPath("Desktop")
$ShortcutPath = Join-Path $DesktopDir "ChatGPT.lnk"
$DesktopLauncher = Join-Path $DesktopDir "Codex launcher.exe"
$ShortcutBackup = Join-Path $DeployedRoot "ChatGPT.lnk.orig.bak"

function Refresh-ShellIcons {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class CodexObsShellNotify {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(uint wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@ -ErrorAction SilentlyContinue
    try {
        [CodexObsShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    } catch {}
}

function Stop-LauncherAndCodex([bool]$StopCodex) {
    Get-Process -Name "Codex launcher" -ErrorAction SilentlyContinue | Where-Object { $_.Path -in @($DeployedExe,$LegacyExe) } | Stop-Process -Force
    if ($StopCodex) {
        Get-Process -Name "ChatGPT", "codex" -ErrorAction SilentlyContinue | Where-Object {
            $_.Path -like "*\WindowsApps\OpenAI.Codex_*\*"
        } | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 800
    } else {
        Start-Sleep -Milliseconds 300
    }
}

function Remove-TomlSection([string]$Text, [string]$Header) {
    $escaped = [regex]::Escape($Header)
    $pattern = "(?ms)^[ \t]*" + $escaped + "[ \t]*(?:#[^\r\n]*)?(?:\r?\n|\z).*?(?=^[ \t]*\[|\z)"
    return [regex]::Replace($Text, $pattern, "")
}

function Test-TomlValid([string]$Path) {
    $py = Get-Command python -ErrorAction SilentlyContinue
    if (-not $py) { throw "Python 3.11+ is required to validate config.toml" }
    $check = @'
import sys, tomllib, pathlib
def load(path):
    cfg = tomllib.loads(pathlib.Path(path).read_text(encoding='utf-8-sig'))
    for section,key in [('plugins',sys.argv[3]),('marketplaces',sys.argv[4])]:
        if section in cfg:
            cfg[section].pop(key,None)
            if not cfg[section]: del cfg[section]
    return cfg
if load(sys.argv[1]) != load(sys.argv[2]):
    raise ValueError('Unrelated configuration would change')
'@
    & $py.Source -c $check $ConfigToml $Path $PluginKey $MarketplaceName
    return ($LASTEXITCODE -eq 0)
}

function Update-CodexConfig([bool]$Enable) {
    if (-not (Test-Path -LiteralPath $ConfigToml)) {
        if (-not $Enable) { return }
        New-Item -ItemType Directory -Force -Path $CodexHome | Out-Null
        Set-Content -LiteralPath $ConfigToml -Value "" -Encoding UTF8
    }

    if ($Enable -and (-not (Test-Path -LiteralPath $ConfigBak))) {
        Copy-Item -LiteralPath $ConfigToml -Destination $ConfigBak -Force
    }

    $orig = [System.IO.File]::ReadAllText($ConfigToml, [System.Text.Encoding]::UTF8)
    $updated = $orig
    $updated = Remove-TomlSection $updated "[marketplaces.$MarketplaceName]"
    $updated = Remove-TomlSection $updated "[plugins.`"$PluginKey`"]"
    $updated = $updated.TrimEnd()

    if ($Enable) {
        $literalPath = ConvertTo-Json -InputObject $DeployedRoot -Compress
        $block = @"


[marketplaces.$MarketplaceName]
source_type = "local"
source = $literalPath

[plugins."$PluginKey"]
enabled = true
"@
        $updated = $updated + $block + "`r`n"
    } else {
        $updated = $updated + "`r`n"
    }

    if ($updated -ceq $orig) { return }
    $tmp = "$ConfigToml.$([guid]::NewGuid()).tmp"
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($tmp, $updated, $utf8NoBom)

    if (-not (Test-TomlValid $tmp)) {
        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
        throw "Updated config.toml failed TOML validation; aborted without modifying $ConfigToml"
    }
    if ([IO.File]::ReadAllText($ConfigToml) -cne $orig) {
        Remove-Item -LiteralPath $tmp -Force
        throw "config.toml changed during update. Please retry."
    }
    [IO.File]::Replace($tmp,$ConfigToml,"$ConfigToml.observer-last.bak")
}

if ($Uninstall) {
    if (!(Test-Path -LiteralPath $ShortcutBackup -PathType Leaf) -and !(Test-Path -LiteralPath $LegacyBak -PathType Leaf)) {
        throw "Original shortcut backup missing. No changes made."
    }
    Write-Host "[1/4] 停止运行中的 Codex Observer 启动器..."
    Stop-LauncherAndCodex ([bool]$Kill)

    Write-Host "[2/4] 从 ~/.codex/config.toml 移除插件注册..."
    Update-CodexConfig $false

    Write-Host "[3/4] 恢复原始桌面 ChatGPT.lnk..."
    if (Test-Path -LiteralPath $ShortcutBackup) {
        Copy-Item -LiteralPath $ShortcutBackup -Destination $ShortcutPath -Force
        Write-Host "  已恢复: $ShortcutPath"
    } elseif (Test-Path -LiteralPath $LegacyBak) {
        Copy-Item -LiteralPath $LegacyBak -Destination $ShortcutPath -Force
        Write-Host "  已从旧备份恢复: $ShortcutPath"
    } else {
        Write-Host "  未找到原始快捷方式备份，跳过恢复。"
    }

    Write-Host "[4/4] 清理已部署插件目录与缓存..."
    foreach ($dir in @($DeployedRoot, $PluginCacheDir)) {
        if (Test-Path -LiteralPath $dir) {
            $resolved = (Resolve-Path -LiteralPath $dir).Path
            if ($resolved -notin @([IO.Path]::GetFullPath($DeployedRoot),[IO.Path]::GetFullPath($PluginCacheDir)) -or
                ((Get-Item -LiteralPath $dir).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Unsafe cleanup path" }
            Remove-Item -LiteralPath $resolved -Recurse -Force
            Write-Host "  已移除: $dir"
        }
    }
    Refresh-ShellIcons

    if ($Relaunch -and (Test-Path -LiteralPath $ShortcutPath)) {
        Start-Process -FilePath $ShortcutPath
    }
    Write-Host "[OK] 卸载完成，已恢复原版 Codex。"
    exit 0
}

# === INSTALL MODE ===
$SrcAgents = Join-Path $RepoRoot ".agents"
$SrcPlugins = Join-Path $RepoRoot "plugins"
$SrcExe = Join-Path $RepoRoot "plugins\$PluginName\runtime\Codex launcher.exe"
if (-not (Test-Path -LiteralPath $SrcExe)) {
    throw "未找到插件运行时内核: $SrcExe"
}

Write-Host "[1/5] 停止运行中的启动器..."
Stop-LauncherAndCodex ([bool]$Kill)

Write-Host "[2/5] 保留原始快捷方式备份并部署插件包..."
New-Item -ItemType Directory -Force -Path $LocalMarketplacesRoot | Out-Null
New-Item -ItemType Directory -Force -Path $DeployedRoot | Out-Null
if (!(Test-Path -LiteralPath $ShortcutBackup)) {
    if (Test-Path -LiteralPath $LegacyBak) {
        Copy-Item -LiteralPath $LegacyBak -Destination $ShortcutBackup
    } elseif ((Test-Path -LiteralPath $ShortcutPath) -and
        ((New-Object -ComObject WScript.Shell).CreateShortcut($ShortcutPath).TargetPath -notin @($DeployedExe,$LegacyExe))) {
        Copy-Item -LiteralPath $ShortcutPath -Destination $ShortcutBackup
    } else { throw "Cannot preserve original shortcut. Deployment stopped." }
}
# Merge into the existing marketplace. Do not delete the original shortcut or unrelated files.
foreach ($source in @($SrcAgents,$SrcPlugins)) {
    Copy-Item -LiteralPath $source -Destination $DeployedRoot -Recurse -Force
}
if ((Get-FileHash -LiteralPath $DeployedExe).Hash -ne (Get-FileHash -LiteralPath $SrcExe).Hash) { throw "Runtime copy failed" }
Write-Host "  已部署至: $DeployedRoot"

Write-Host "[3/5] 在 ~/.codex/config.toml 注册并启用插件 $PluginKey ..."
Update-CodexConfig $true

Write-Host "[4/5] 绑定桌面 ChatGPT.lnk 到插件内置运行时..."
$Shell = New-Object -ComObject WScript.Shell
$NewLink = Join-Path $DesktopDir ("Observer-" + [guid]::NewGuid() + ".lnk")
$Shortcut = $Shell.CreateShortcut($NewLink)
$Shortcut.TargetPath = $DeployedExe
$Shortcut.WorkingDirectory = $DeployedRuntimeDir
if (Test-Path -LiteralPath $DeployedIcon) {
    $Shortcut.IconLocation = "$DeployedIcon,0"
} else {
    $Shortcut.IconLocation = "$DeployedExe,0"
}
$Shortcut.Description = "Codex (with Codex Observer)"
$Shortcut.WindowStyle = 1
$Shortcut.Save()

if (Test-Path -LiteralPath $ShortcutPath) {
    $PrevLinkTmp = Join-Path $DesktopDir ("Observer-prev-" + [guid]::NewGuid() + ".lnk.tmp")
    [IO.File]::Replace($NewLink,$ShortcutPath,$PrevLinkTmp)
    Remove-Item -LiteralPath $PrevLinkTmp -Force -ErrorAction SilentlyContinue
} else { [IO.File]::Move($NewLink,$ShortcutPath) }
Write-Host "[5/5] 清理旧版散落文件并刷新桌面图标..."
foreach ($f in @($DesktopLauncher, $LegacyExe, $LegacyIcon)) {
    if (Test-Path -LiteralPath $f) {
        Remove-Item -LiteralPath $f -Force -ErrorAction SilentlyContinue
        Write-Host "  已清理旧文件: $f"
    }
}
Refresh-ShellIcons

if ($Relaunch) {
    Write-Host "正在重启 Codex..."
    Start-Process -FilePath $ShortcutPath
}
Write-Host "[OK] Codex Observer 插件安装完成！以后直接点击桌面 ChatGPT.lnk 即可使用。"
