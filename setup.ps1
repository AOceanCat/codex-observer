param(
    [switch]$Uninstall,
    [switch]$Kill,
    [switch]$Relaunch
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$Exe = Join-Path $RepoRoot "plugins\codex-observer\runtime\Codex launcher.exe"
if (-not (Test-Path -LiteralPath $Exe)) {
    throw "未找到插件运行时内核: $Exe"
}

$cliArgs = @()
if ($Uninstall) { $cliArgs += "--uninstall" } else { $cliArgs += "--install"; $cliArgs += "--source"; $cliArgs += $RepoRoot }
if ($Kill) { $cliArgs += "--kill" }
if ($Relaunch) { $cliArgs += "--relaunch" }

& $Exe @cliArgs
exit $LASTEXITCODE
