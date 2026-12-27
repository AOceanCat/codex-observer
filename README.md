**简体中文** · [English](README.en.md)　|　[版本发布](https://github.com/AOceanCat/codex-observer/releases) · [更新日志](CHANGELOG.md) · [从源码构建](docs/BUILD.md)

![Codex Observer 观察窗 · 白龙娘桌宠与实时额度监控](docs/media/social-preview.png)

[![下载 Windows x64 安装包 v1.1.5](docs/media/download.svg)](https://github.com/AOceanCat/codex-observer/releases/download/v1.1.5/codex-observer-v1.1.5-windows-x64.zip) [![AGPL-3.0-only](docs/media/license.svg)](LICENSE)

**Codex Observer** 是 Windows 版 Codex 的非官方本地插件。点一下白龙娘，就能看到 **5 小时和本周还剩多少额度**。想一直看着数字变化，可以把额度固定在输入框下方。

<img align="right" width="238" src="docs/media/dragon.gif" alt="Windows 实机演示，点击白龙娘后弹出 5 小时和每周剩余额度">

## 让白龙娘帮你盯着额度

- **完成气泡**显示本轮 5h 额度消耗估算、两档剩余额度、本轮 token 数和上下文占比。点击关闭，默认 10 秒后收起。同一 5h 窗口内读数未变时显示“额度 <0.1%”。账户读数精度和并行任务会影响估算。
- **单击**白龙娘看额度，再点一次看她的台词，第三次收起气泡。
- **右键**打开用量卡片和挂件设置，能换立绘、调音量，也能关闭提醒。拖动她就能换位置。
- **中键**直接打开观察窗。点击统计栏也能打开，勾选「常显剩余额度」即可把两档额度放在输入框下方。
- 等待确认或任务完成时，白龙娘会用不同表情和气泡提醒你。

动图录自 Windows 桌面客户端。为保护隐私，录制时放大了桌宠，并遮住了背后的对话。

<br clear="right">

## 从统计栏找到用量变化的原因

![输入框下方的实机统计栏，显示轮次、速度、累计用量、缓存命中率、上下文占比与两档额度](docs/media/strip.png)

**上下文占用和剩余额度是两个不同的数字。** 下图中，当前对话用了约 61% 的上下文窗口，账号的 5 小时额度还剩 94%，周额度还剩 78%。两档额度下方分别显示重置倒计时。

![观察窗实机截图，展示上下文构成、缓存命中率、生成速度和两档额度的重置倒计时](docs/media/metrics.png)

如果上下文突然变长，先看「上下文构成」。这次录制里，工具调用和返回内容占已分类文本的约 88%。继续向下滚动，可以查看开销最大的模型请求或工具步骤，以及高频读写文件。

<details>
<summary>这些数字怎么算？为什么有时显示「待更新」？</summary>

- 启动器通过随客户端安装的 Codex CLI 在后台每分钟查询一次 5 小时和每周额度，重置后会提前重查，无需发送消息。两档分别采用较新的账户查询或本地会话记录。观察窗标明数据来源。查询失败时会重试并回退到本地记录，过期或缺失时显示「待更新」。多账号共用日志目录时，记录可能混用。额度历史和本轮变化仍按会话日志计算。
- 生成速度按整轮耗时计算，包括工具等待。缓存命中率按缓存输入占总输入的比例计算。
- 带 ≈ 的数字是本地估算。构成占比以最近一次压缩后可识别的文本为基数，不包含图片、隐藏指令等开销。截图与动图录于不同时间。

</details>

## 安装与更新

适用于 **Windows x64 上的 MSIX 版 ChatGPT / Codex**。桌面需已有原始 `ChatGPT.lnk` 快捷方式。安装包内含编译好的启动器，无需安装 Python 或 Rust。

> [!IMPORTANT]
> 安装和卸载都会关闭并重启客户端，请先保存工作。启动器会打开本机调试端口 `9229`，本机其他程序也可能通过它访问客户端内容。只在可信电脑上使用，不要将端口暴露到网络。

1. [下载 v1.1.5 Windows x64 ZIP](https://github.com/AOceanCat/codex-observer/releases/download/v1.1.5/codex-observer-v1.1.5-windows-x64.zip)，完整解压，保留 `.agents` 和 `.codex-plugin` 隐藏目录。
2. 进入 `codex-observer` 目录，双击 **`双击安装观察窗插件.bat`**。从旧版本更新时直接运行新版安装脚本即可。
3. 重启后打开一个对话，在输入框下方找统计栏。以后仍从原来的桌面快捷方式启动。

**卸载**时，从解压目录运行 **`双击卸载观察窗插件.bat`**。脚本会恢复原始快捷方式，移除插件注册、部署目录和缓存，保留个人会话。

<details>
<summary>安装器会改哪些文件？怎样核对启动器？</summary>

- 默认部署到 `%USERPROFILE%\.codex\plugins\local-marketplaces\codex-observer-local`，原始快捷方式备份为该目录下的 `ChatGPT.lnk.orig.bak`。如设置了 `CODEX_HOME`，以该目录作为 Codex 配置根目录。
- 在 `config.toml` 中注册本地市场并启用插件，将桌面快捷方式指向插件里的 `runtime\Codex launcher.exe`。启动器通过本机调试连接加载界面，无需修改 WindowsApps 中的签名文件。
- 在解压目录打开 PowerShell，运行以下命令，与同版本的 [SHA256SUMS](https://github.com/AOceanCat/codex-observer/blob/v1.1.5/SHA256SUMS) 比对。也可以[自行编译](docs/BUILD.md)。

```powershell
Get-FileHash -Algorithm SHA256 'plugins/codex-observer/runtime/Codex launcher.exe'
```

</details>

## 许可与致谢

项目按 [AGPL-3.0-only](LICENSE) 发布。启动与连接功能源自 [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus)，观察窗与桌宠交互改编自 [Antigravity Observer](https://github.com/yunjuanyunshu114-byte/antigravity-observer)。见 [MIT 许可](LICENSE-Antigravity-Observer) 和 [第三方声明](THIRD_PARTY_NOTICES.md)。
