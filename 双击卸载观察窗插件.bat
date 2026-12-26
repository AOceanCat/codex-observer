@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo ======================================================
echo   Codex Observer 观察窗 · 一键安全卸载程序
echo ======================================================
echo.
echo 正在移除插件注册、清理部署目录并恢复原版桌面 ChatGPT 快捷方式...
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup.ps1" -Uninstall -Kill -Relaunch
if errorlevel 1 (
  echo.
  echo [!] 卸载遇到问题，请关闭 Codex 后重试。
  pause
  exit /b 1
)
echo.
echo [✓] 已卸载并恢复原版 Codex！
timeout /t 3 >nul
