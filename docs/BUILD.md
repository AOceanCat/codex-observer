# 构建与验证

需要 Rust 2024 edition 兼容工具链、Visual Studio C++ Build Tools、Windows SDK 和 Node.js。使用 Windows x64，在项目根目录打开 PowerShell。

```powershell
$env:RUSTFLAGS="--remap-path-prefix=$HOME=build"
node --check src/observer.js
cargo test --release --locked
cargo build --release --locked
Copy-Item target/release/codex-launcher.exe 'plugins/codex-observer/runtime/Codex launcher.exe' -Force
Get-FileHash 'plugins/codex-observer/runtime/Codex launcher.exe'
```

构建后请更新 SHA256SUMS。核对运行程序的哈希后再安装。安装会更改桌面入口，测试卸载前确认原快捷方式备份存在。应用升级后若界面元素位置变化，先检查底栏、额度、挂件与完成气泡。

## 来源

- [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus/tree/500a6e0)，AGPL-3.0-only。保留启动与连接功能，移除管理界面，加入本地用量统计。上游第三方声明保留在 THIRD_PARTY_NOTICES.md，涵盖上游完整项目。
- [Antigravity Observer](https://github.com/yunjuanyunshu114-byte/antigravity-observer)，MIT。适配观察窗与桌宠交互，许可见 LICENSE-Antigravity-Observer。
- 修改版 Codex Observer 于 2026-12-26 整理发布。项目代码按 AGPL-3.0-only 分发。第三方标识及素材的权利归各自权利人所有。
