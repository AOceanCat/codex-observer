# Codex Observer 观察窗

Windows x64 · Codex 本地插件 · AGPL-3.0-only

在输入框下方查看轮次、输出速率、缓存命中率、上下文占比、压缩次数和剩余额度。点击统计栏展开会话详情，点击白龙娘查看额度，右键可更换立绘和音效。

## 下载与准备

选择 **Code → Download ZIP**，完整解压后进入含 `双击安装观察窗插件.bat` 的目录。请保留 `.agents` 和 `.codex-plugin` 隐藏目录。仅支持本项目适配的 Windows MSIX 版 ChatGPT / Codex，请先确保桌面存在 `ChatGPT.lnk`。安装与卸载已内置为纯 Rust 零依赖实现，**不再需要 Python**。

> **安装前请保存工作。** 安装和卸载脚本会关闭并重启桌面客户端，修改本地 Codex 配置及桌面快捷方式。此项目为非官方社区工具，包含预编译的 Windows 程序，使用本机调试端口 9229 加载界面。本机其他程序也可能通过该端口访问客户端内容。请仅在可信电脑上使用，不要将端口暴露到网络。可按[构建说明](docs/BUILD.md)自行编译。

## 数据说明

统计来源为本机 Codex 会话日志。额度采用本地最新有效记录，可能滞后于服务端，多账号共用目录时可能混用。生成速率按整轮时间计算，包含工具等待。带 ≈ 的分项是本地估算。挂件设置保存在客户端，卸载不清除个人会话。

## 一键使用
- **安装 / 更新**：双击 `双击安装观察窗插件.bat`
  - 自动部署到 `%USERPROFILE%\.codex\plugins\local-marketplaces\codex-observer-local`
  - 自动在 `%USERPROFILE%\.codex\config.toml` 注册本地插件市场与启用 `codex-observer`
  - 自动备份原桌面 `ChatGPT.lnk` 并将其指向插件目录内的 `runtime\Codex launcher.exe`
  - 自动重启 Codex 生效（以后只需直接点桌面原 `ChatGPT.lnk` 图标）
- **卸载 / 恢复原版**：双击 `双击卸载观察窗插件.bat`
  - 移除 `config.toml` 中的插件注册
  - 恢复原始桌面 `ChatGPT.lnk`
  - 清理插件部署目录与缓存

## 目录结构
```text
codex-observer/
├── .agents/plugins/marketplace.json         # Codex 本地插件市场清单
├── plugins/codex-observer/
│   ├── .codex-plugin/plugin.json            # Codex 原生插件清单
│   ├── assets/                              # logo.svg / composer-icon.svg
│   ├── skills/codex-observer/SKILL.md       # 对话内排障与用量查询技能
│   └── runtime/
│       ├── Codex launcher.exe               # 内嵌无界面 CDP 注入内核
│       └── app.ico                          # 官方风格图标
├── setup.ps1                                # 安装 / 卸载主脚本
├── 双击安装观察窗插件.bat
├── 双击卸载观察窗插件.bat
└── LICENSE                                  # AGPL-3.0-only
```

## 技术说明
Windows 版 `OpenAI.Codex` 为只读 MSIX 签名包，无法像 Antigravity 那样直接修改 `app.asar`。因此本插件将无界面 CDP 注入内核打包在 `plugins/codex-observer/runtime/` 中，在安装时绑定原桌面 `ChatGPT.lnk`，实现无额外桌面图标、安装一次即长期使用的体验。
