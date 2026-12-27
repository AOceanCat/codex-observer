[简体中文](README.md) · **English**　|　[Releases](https://github.com/AOceanCat/codex-observer/releases) · [Changelog (中文)](CHANGELOG.md) · [Build guide (中文)](docs/BUILD.md)

![Codex Observer for Windows · Live quota tracking with a white dragon desktop companion](docs/media/social-preview.png)

[![Download v1.1.5 for Windows x64](docs/media/download.svg)](https://github.com/AOceanCat/codex-observer/releases/download/v1.1.5/codex-observer-v1.1.5-windows-x64.zip) [![AGPL-3.0-only](docs/media/license.svg)](LICENSE)

**Codex Observer** is an unofficial local plugin for the Codex desktop app on Windows. Click the white dragon to see **your remaining five-hour and weekly quotas**. Pin both percentages below the message box to watch them change as you work.

<img align="right" width="238" src="docs/media/dragon.gif" alt="Live Windows capture of the white dragon showing five-hour and weekly remaining quota">

## Meet the white dragon

- **After each turn**, the bubble shows estimated 5-hour quota usage, both remaining quotas, tokens for the turn and context usage. Click to dismiss it or wait 10 seconds by default. Unchanged readings in the same 5-hour window appear as “<0.1%”. Concurrent tasks and rounding can affect the estimate.
- **Click** to see both quotas. Click again for a line of dialogue, then once more to dismiss the bubble.
- **Right-click** for usage details and settings. Change the artwork, adjust the sound or turn off alerts. Drag the dragon to move her.
- **Middle-click** the dragon or click the stats bar to open the inspector. Select **常显剩余额度** to keep both quotas visible.
- The dragon changes expression when a task needs approval or finishes.

The GIF shows the Windows app in action. We enlarged the dragon and covered the conversation behind her for privacy. The plugin interface is in Chinese.

<br clear="right">

## Read the stats bar

![Live stats bar showing turns, steps, speed, tokens, cache hits, context occupancy and remaining quota](docs/media/strip.png)

**Context usage and account limits are separate.** In this screenshot the conversation fills about 61% of the context window. The account still has 94% of its five-hour allowance and 78% of its weekly allowance. Each quota has its own reset countdown.

![Inspector with context breakdown, cache hit rate, generation speed and reset countdowns](docs/media/metrics.png)

If the conversation grows unexpectedly, check the context breakdown first. Here, tool calls and their results account for about 88% of the classified text. Scroll down to find the most expensive model requests or tool operations and the most frequently accessed files.

<details>
<summary>How are these figures calculated?</summary>

- The launcher uses the bundled Codex CLI to check both quotas every minute, even between turns. It checks again after a reset. Each window uses the newer of the account reading and local session data. The inspector shows the source. Failed requests are retried with backoff. History and per-turn changes still use local logs. **待更新** means the reading is missing or has expired. Accounts sharing a log directory can mix readings.
- Generation speed includes the entire turn, including time spent waiting for tools. Cache hit rate is the share of input tokens served from cache.
- Figures marked ≈ are local estimates. The breakdown covers recognizable text since the last compaction and excludes images and hidden instructions. The GIF and screenshots were recorded at different times.

</details>

## Install or update

Designed for the **Windows x64 MSIX build of ChatGPT / Codex**. The original `ChatGPT.lnk` shortcut must be on your desktop. The ZIP includes a compiled launcher. You do not need Python or Rust to install it.

> [!IMPORTANT]
> Save your work first. Installation and removal both close and restart the app. The launcher opens local debugging port `9229`. Other programs on your machine may be able to access app contents through it. Use this plugin only on a trusted computer and keep the port off the network.

1. [Download the Windows x64 ZIP for v1.1.5](https://github.com/AOceanCat/codex-observer/releases/download/v1.1.5/codex-observer-v1.1.5-windows-x64.zip) and extract the entire archive, including the hidden `.agents` and `.codex-plugin` folders.
2. In the `codex-observer` folder, double-click **`双击安装观察窗插件.bat`**. Use the same installer to upgrade an existing copy.
3. After the app restarts, open a conversation and look below the message box. Keep using your original desktop shortcut.

**To uninstall**, run **`双击卸载观察窗插件.bat`** from the extracted folder. It restores your original shortcut and removes the plugin registration, deployed files and cache. Your personal sessions remain on disk.

<details>
<summary>What changes on my computer? How can I verify the launcher?</summary>

- The default installation folder is `%USERPROFILE%\.codex\plugins\local-marketplaces\codex-observer-local`. The original shortcut is saved there as `ChatGPT.lnk.orig.bak`. If set, `CODEX_HOME` replaces the default `.codex` root.
- The installer registers the local marketplace and enables the plugin in `config.toml`. It points the desktop shortcut to the plugin’s `runtime\Codex launcher.exe`. The launcher loads the interface over a local debugging connection without modifying signed files in WindowsApps.
- Run this command in PowerShell from the extracted folder and compare the result with [SHA256SUMS for v1.1.5](https://github.com/AOceanCat/codex-observer/blob/v1.1.5/SHA256SUMS). You can also [build from source](docs/BUILD.md).

```powershell
Get-FileHash -Algorithm SHA256 'plugins/codex-observer/runtime/Codex launcher.exe'
```

</details>

## License and credits

Released under [AGPL-3.0-only](LICENSE). The launcher and connection code are based on [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus). The inspector and pet interactions are adapted from [Antigravity Observer](https://github.com/yunjuanyunshu114-byte/antigravity-observer). See the [MIT license](LICENSE-Antigravity-Observer) and [third-party notices](THIRD_PARTY_NOTICES.md).
