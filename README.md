<p align="center">
  <img src="docs/banner.png" alt="CommitQuill" />
</p>

<p align="center">
  <a href="https://github.com/Erogz/CommitQuill/releases"><img src="https://img.shields.io/badge/version-1.7.4-37e0c8?style=flat-square" alt="Version" /></a>
  <img src="https://img.shields.io/badge/Windows-11-0078d4?style=flat-square" alt="Windows 11" />
  <img src="https://img.shields.io/badge/Rust-1.100-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Slint-1.19-2379f4?style=flat-square" alt="Slint" />
  <img src="https://img.shields.io/badge/inference-local-000000?style=flat-square" alt="Local inference" />
  <img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat-square" alt="MIT" />
</p>

## 🪶 What is CommitQuill?

**CommitQuill is a small Windows tray app that writes commit messages from your git diff with a local Ollama model.**

It is for developers who want a quick, clean Conventional Commits message without opening an editor, paying for a subscription, or sending code to a cloud service.

- 🖥️ **Windows 11 native.** Rust and Slint. No WebView, no Electron, no background timers.
- 🔒 **Local by design.** The only network call goes to `127.0.0.1:11434`.
- ⌨️ **One shortcut.** `Ctrl+Alt+G` opens the panel anywhere.
- 🪶 **Fits the workflow.** Works with a terminal, another editor, GitHub Desktop, or a folder that has no git repository yet.
- 🎯 **Your choice of style.** A strict 50/72 message or a detailed, emoji-rich message.

## 📥 Install

1. Download the latest **`CommitQuill-<version>-setup.exe`** from [Releases](https://github.com/Erogz/CommitQuill/releases).
2. Run the setup. It installs for the current Windows account and does not need administrator rights.
3. The setup creates a Start Menu shortcut and, if selected, a desktop shortcut.
4. Install [Ollama](https://ollama.com/), then pull a model:

   ```powershell
   ollama pull qwen2.5-coder:7b
   ```

5. Start CommitQuill from the tray, the Start Menu, or with `Ctrl+Alt+G`.

Some releases also include a portable `CommitQuill-<version>.exe`. It runs without installation. The setup is recommended for most users because it creates shortcuts and an uninstall entry.

The installer is not code-signed. Windows SmartScreen may ask you to confirm the publisher the first time.

The installed app lives in `%LOCALAPPDATA%\Programs\CommitQuill`. Uninstall it from **Settings > Apps > Installed apps**.

## 🤝 Contributing

Issues and focused pull requests are welcome. Please open an issue before a larger pull request so the scope is clear.

```powershell
git clone https://github.com/Erogz/CommitQuill.git
cd CommitQuill/rust/CommitQuill
.\build.cmd run
.\build.cmd test
```

Before opening a pull request:

- Keep the change focused and explain the user-facing reason.
- Run `.\build.cmd test` and make sure all tests pass.
- Follow Conventional Commits for commit messages.
- Do not add cloud services, telemetry, or a WebView.
- Keep Windows 11 x64 as the target.

See [Build from source](#-build-from-source) for the full toolchain.

## ✨ What it does

- 🖥️ Tray icon and a global `Ctrl+Alt+G` shortcut.
- 📁 Full-width project selector in a custom Windows title bar.
- 📝 Commit composer that grows with the message. No inner scrollbar.
- 📊 Live generation stages, elapsed time, and a percentage bar that finishes with a check mark.
- 🌿 Changed-file list with VS Code-style status colors.
- 🕘 Recent commits with hash and relative time.
- 📦 First-commit support for untracked files and folders that are not git repositories yet.
- 🤖 Ollama model picker with online, missing-model, empty, and offline states.
- 📏 50/72 and Detailed message styles.
- 📋 One-click copy.

## 📏 Message rules

### 50/72

- Subject: at most 50 characters.
- Body: each line at most 72 characters.
- The counter turns red and the footer names the exact line and overflow amount.
- Copy remains available, but the warning stays visible.

### Detailed

- No character limit.
- Type and scope are still validated.
- The subject gets an emoji, and every body bullet gets its own relevant emoji.
- Invalid model output is retried once with a correction request. A second failure is shown as an error.

Types and scopes are normalized: uppercase is lowercased, spaces become hyphens, and common Turkish characters are transliterated. `feat(UI/Theme)` becomes `feat(ui/theme)`.

## 🖼️ Screenshots

<p align="center">
  <img src="docs/screenshot.png" width="700" alt="CommitQuill source control panel" />
</p>

<p align="center">
  <img src="docs/generating.png" width="700" alt="CommitQuill generating a message" />
</p>

## ⚙️ How it works

```text
git diff -> context builder -> Ollama (localhost) -> validator -> copy or commit
```

The validator accepts Conventional Commits, strips code fences, normalizes the scope, and checks the selected character rules. If the first result is invalid, the request is repeated once with the validation error. A second failure is returned as an error.

## ⚡ Performance

Measured on the target Windows 11 machine with the Release build:

| Metric | Value |
| --- | --- |
| Private memory | 7.2 MB |
| Working set | 28.2 MB |
| Warm start | 483 ms |
| Idle CPU | 0.00% |
| Processes | 1 |

The software renderer keeps the binary small and avoids a WebView process tree.

## 🛠️ Build from source

Requirements:

- Windows 11 x64
- [Rust](https://rustup.rs/) 1.100 or newer
- Visual Studio Build Tools with the C++ workload. `build.cmd` loads it for you.
- [Ollama](https://ollama.com/) for running the app

```powershell
git clone https://github.com/Erogz/CommitQuill.git
cd CommitQuill/rust/CommitQuill

.\build.cmd run
.\build.cmd test
.\build.cmd build --release
```

`build.cmd` adds `%USERPROFILE%\.cargo\bin` and loads `vcvars64.bat` before calling Cargo. The release executable is `target\release\CommitQuill.exe`.

## 🎛️ Usage

| Action | How |
| --- | --- |
| Open or hide the panel | `Ctrl+Alt+G` |
| Choose a project folder | Project selector in the title bar |
| Refresh changes and history | Refresh button next to `Changes` |
| Change the message style | Gear button in the commit message header |
| Choose an Ollama model | Model button in the footer |
| Generate a message | `Generate` |
| Copy the message | `Copy` |
| Move the window | Drag the empty title bar area |
| Minimize, maximize, close | Title bar controls |
| Open the panel | Tray icon or tray menu |
| Exit | Tray menu, `Exit` |

The app remembers the last project folder in its settings file.

## 🔧 Configuration

Settings live in `%APPDATA%\CommitQuill\settings.json`:

```json
{
  "LastRepo": "C:\\path\\to\\repo",
  "Model": "qwen2.5-coder:7b",
  "Language": "auto",
  "CommitStyle": "50/72"
}
```

- `Language`: `auto`, `en`, or `tr`.
- `CommitStyle`: `50/72` or `detailed`.
- `Model`: any model installed in Ollama.

## 🔒 Privacy

- The only network call is to `http://127.0.0.1:11434` (Ollama).
- Diffs are held in memory and discarded after generation. They are never logged or written to disk.
- No analytics, crash reporting, or update checks.
- No account, API key, or cloud fallback.

## 📁 Repository layout

```text
rust/CommitQuill/    Rust + Slint application
docs/                Logo, banner, screenshots, and attribution assets
```

## 🎨 Logo

The app icon and primary logo are the tiled teal C: [docs/logo.png](docs/logo.png). A raw transparent alternate is available in [black](docs/logo-raw-black.png).

## 📄 License

[MIT](LICENSE)

The interface is built with [Slint](https://slint.dev) under the Slint Royalty-free 2.0 license.

<p>
  <a href="https://slint.dev"><img src="docs/made-with-slint.png" alt="Made with Slint" height="48" /></a>
</p>

