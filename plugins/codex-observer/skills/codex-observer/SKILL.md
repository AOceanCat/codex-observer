---
name: codex-observer
description: Inspect Codex Observer live status, runtime logs, session token usage, cache hit rate, context window usage, and 5h/weekly remaining quota.
---

# Codex Observer 观察窗

当用户询问当前 Codex 会话的用量统计、观察窗是否正常运行或需要排障/卸载时使用此技能。

## 运行位置与日志
- 插件安装目录：`%USERPROFILE%\.codex\plugins\local-marketplaces\codex-observer-local\plugins\codex-observer`
- 注入内核：`...\plugins\codex-observer\runtime\Codex launcher.exe`
- 启动与注入日志：`%LOCALAPPDATA%\CodexObserverLauncher\launcher.log`
- 桌面入口：`%USERPROFILE%\Desktop\ChatGPT.lnk`（指向插件目录内的 `runtime\Codex launcher.exe`）
- 原始快捷方式备份：`%USERPROFILE%\.codex\plugins\local-marketplaces\codex-observer-local\ChatGPT.lnk.orig.bak`

## 常用排查命令
- 查看日志：
  `Get-Content "$env:LOCALAPPDATA\CodexObserverLauncher\launcher.log" -Tail 30`
- 检查启动器进程：
  `Get-Process -Name "Codex launcher" -ErrorAction SilentlyContinue | Select-Object Id, Path, WorkingSet64`
- 检查本地 CDP 调试端口（默认 `9229`）：
  `Invoke-RestMethod "http://127.0.0.1:9229/json" | Select-Object id, type, title, url`
- 读取最新会话用量：`%USERPROFILE%\.codex\sessions\**\rollout-*.jsonl` 中的 `event_msg` (`token_count`、`task_started`、`task_complete`)。

## 安装与卸载
- 安装/更新：双击插件源目录的 `双击安装观察窗插件.bat`，或运行 `setup.ps1 -Kill -Relaunch`。
- 卸载/恢复原版：双击 `双击卸载观察窗插件.bat`，或运行 `setup.ps1 -Uninstall -Kill -Relaunch`。
