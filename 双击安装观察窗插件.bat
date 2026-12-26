@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo ======================================================
echo   Codex Observer 观察窗 · 标准插件一键安装程序
echo ======================================================
echo.
echo 正在注册 Codex 本地插件并绑定桌面原 ChatGPT 快捷方式...
echo (纯 Rust 零依赖安装，自动备份 config.toml 与原快捷方式并安全重启 Codex)
echo.
"plugins\codex-observer\runtime\Codex launcher.exe" --install --source "%~dp0." --kill --relaunch
if errorlevel 1 (
  echo.
  echo [!] 安装遇到问题，请检查上方错误信息。
  pause
  exit /b 1
)
echo.
echo [✓] 安装完成！以后直接点击桌面 ChatGPT 图标即可使用观察窗与白龙娘挂件！
timeout /t 3 >nul
