<p align="center">
  <a href="https://erogz.github.io/CommitQuill/"><img src="docs/banner.png" alt="CommitQuill" /></a>
</p>

<p align="center">
  <a href="https://erogz.github.io/CommitQuill/"><img src="https://img.shields.io/badge/website-live-0f766e?style=flat-square" alt="Website" /></a>
  <a href="https://apps.microsoft.com/detail/9NF2CWT604ZB"><img src="https://img.shields.io/badge/Microsoft%20Store-available-0f766e?style=flat-square&logo=microsoft" alt="Microsoft Store" /></a>
  <a href="https://github.com/Erogz/CommitQuill/releases"><img src="https://img.shields.io/badge/version-1.15.0-0f766e?style=flat-square" alt="Version" /></a>
  <img src="https://img.shields.io/badge/Windows-11-0078d4?style=flat-square" alt="Windows 11" />
  <img src="https://img.shields.io/badge/Linux-x64-fcc624?style=flat-square&logo=linux&logoColor=black" alt="Linux" />
  <img src="https://img.shields.io/badge/Rust-1.100-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Slint-1.19-2379f4?style=flat-square" alt="Slint" />
  <img src="https://img.shields.io/badge/inference-local-000000?style=flat-square" alt="Local inference" />
  <img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat-square" alt="MIT" />
</p>

## <img src="docs/icons/quill.png" width="22" height="22" alt="" align="absmiddle" /> What is CommitQuill?

**CommitQuill is a small Windows 11 and Linux tray app that writes commit messages from your git diff with a local model server.**

It is for developers who want a quick, clean Conventional Commits message without opening an editor, paying for a subscription, or sending code to a cloud service.

The short version, with the app window, message examples and the measured numbers, is at **[erogz.github.io/CommitQuill](https://erogz.github.io/CommitQuill/)**.

- <img src="docs/icons/monitor.png" width="20" height="20" alt="" align="absmiddle" /> **Native desktop.** Rust and Slint on Windows 11 and Linux. No WebView, no Electron, no background timers.
- <img src="docs/icons/lock.png" width="20" height="20" alt="" align="absmiddle" /> **Local by design.** Model requests go to local servers on `127.0.0.1`. One HTTPS request checks GitHub Releases for updates; the Store build skips it.
- <img src="docs/icons/keyboard.png" width="20" height="20" alt="" align="absmiddle" /> **One shortcut.** `Ctrl+Alt+G` opens the panel anywhere.
- <img src="docs/icons/quill.png" width="20" height="20" alt="" align="absmiddle" /> **Fits the workflow.** Works with a terminal, another editor, GitHub Desktop, or a folder that has no git repository yet.
- <img src="docs/icons/target.png" width="20" height="20" alt="" align="absmiddle" /> **Your choice of style.** A strict 50/72 message or a detailed message with optional emoji.

## <img src="docs/icons/play.png" width="22" height="22" alt="" align="absmiddle" /> Video

https://github.com/user-attachments/assets/74d1bead-f45f-44dd-a97a-e936be146600

38 second tour with on-screen captions and sound effects. It also works with sound off and is available on the [project site](https://erogz.github.io/CommitQuill/#video).

## <img src="docs/icons/download.png" width="22" height="22" alt="" align="absmiddle" /> Install

On Windows, install from the [Microsoft Store](https://apps.microsoft.com/detail/9NF2CWT604ZB), or run the setup file below. The Store build is signed, updates through the Store, and skips the GitHub update check.

1. Download **`CommitQuill-setup.exe`** with the [direct link](https://github.com/Erogz/CommitQuill/releases/latest/download/CommitQuill-setup.exe), or pick the versioned file on [Releases](https://github.com/Erogz/CommitQuill/releases). Both are the same build.
2. Run the setup. It installs for the current Windows account and does not need administrator rights. You can change the install folder before you continue.
3. The setup creates a Start Menu shortcut and, if selected, a desktop shortcut.
4. Run one local model server. CommitQuill detects it automatically on its default port:
   - [Ollama](https://ollama.com/) on `11434`, with a model pulled:
     ```powershell
     ollama pull qwen2.5-coder:7b
     ```
   - [LM Studio](https://lmstudio.ai/) on `1234`, with the local server started.
   - [Jan](https://jan.ai/) on `1337`, with the local API server started.
   - [KoboldCpp](https://github.com/LostRuins/koboldcpp/releases) on `5001`, with a model loaded.
   - [llama.cpp](https://github.com/ggml-org/llama.cpp/releases) `llama-server` on `8080`.

5. Start CommitQuill from the tray, the Start Menu, or with `Ctrl+Alt+G`. On first launch, select your project folder.

Some releases also include a portable `CommitQuill-<version>.exe`. It runs without installation. The setup is recommended for most users because it creates shortcuts and an uninstall entry.

The setup file is not code-signed. Windows SmartScreen may ask you to confirm the publisher the first time. That is expected for an unsigned installer. The same app is also published on the [Microsoft Store](https://apps.microsoft.com/detail/9NF2CWT604ZB), which Microsoft reviewed, signed, and serves under the CommitQuill name. If the warning worries you, install from the Store instead.

The installed app lives in `%LOCALAPPDATA%\Programs\CommitQuill` by default. You can choose another folder in setup. Uninstall it from **Settings > Apps > Installed apps**.

### Linux

Download **[`CommitQuill-amd64.deb`](https://github.com/Erogz/CommitQuill/releases/latest/download/CommitQuill-amd64.deb)** and install it:

```sh
sudo apt install ./CommitQuill-amd64.deb
```

On RPM based systems (Fedora, openSUSE) use the [`.rpm`](https://github.com/Erogz/CommitQuill/releases/latest/download/CommitQuill-x86_64.rpm) instead:

```sh
sudo dnf install ./CommitQuill-x86_64.rpm
```

Any other distribution can use the [`CommitQuill-x86_64.AppImage`](https://github.com/Erogz/CommitQuill/releases/latest/download/CommitQuill-x86_64.AppImage) or the [`CommitQuill-linux-x86_64.tar.gz`](https://github.com/Erogz/CommitQuill/releases/latest/download/CommitQuill-linux-x86_64.tar.gz) archive. The AppImage is one executable file. The archive contains the binary, desktop entry and icon under `usr/`. The files on the release page carry the version in their name; these links always point at the newest build.

Then start CommitQuill from the app grid and pick a project folder the same way.

The `Ctrl+Alt+G` shortcut is registered through the desktop portal on Wayland, so the system asks for permission once. Start the app from the app menu, not from a terminal: a process started from a shell has no desktop identity, and the portal refuses the shortcut. The app shows a footer note when that happens. Ubuntu 25.10 and newer only ship a Wayland session, because Xorg was removed upstream.

## <img src="docs/icons/pull-request.png" width="22" height="22" alt="" align="absmiddle" /> Contributing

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
- Keep Windows 11 x64 and Linux x64 as the targets. macOS is out of scope.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full guide, and [SECURITY.md](SECURITY.md) for private vulnerability reporting.

## <img src="docs/icons/shield.png" width="22" height="22" alt="" align="absmiddle" /> Trust and safety

<p align="center">
  <img src="docs/trust.png" width="980" alt="Trust and safety: 0 of 93 VirusTotal engines flagged the setup, the Store build is signed by Microsoft, every release ships SHA256 checksums, and there is no telemetry" />
</p>

The Windows download for 1.15.0 was scanned on [VirusTotal](https://www.virustotal.com/gui/url/f2ecc130baa132ec918fe69235d5e3e0b71a2d1117127fb9e5680a19a7fc6cf8): **0 of 93 engines** flagged it.

- **Signed Store package.** Windows installs from the Microsoft Store arrive signed by Microsoft and update through the Store.
- **Checksums.** Every release publishes `SHA256SUMS.txt`. After a download, run `sha256sum -c SHA256SUMS.txt` on Linux, or `Get-FileHash .\CommitQuill-setup.exe` on Windows, and compare the output.
- **Build it yourself.** `.\build-setup.ps1` builds the same setup from this repository. No step is hidden.
- **No telemetry.** No account, no analytics, no crash upload. Model calls stay on `127.0.0.1`. See [Privacy](#-privacy).
- **Unsigned setup.** The setup file is not code signed, so SmartScreen may warn. The Store package or a hash check is the safer route.

SHA256 of `CommitQuill-1.15.0-setup.exe`: `A7DDDD1841005149AFA96FDC6B4D69D18100523EF4061FBC9498DA03C989AAE9`

## <img src="docs/icons/sparkles.png" width="22" height="22" alt="" align="absmiddle" /> What it does

<p align="center">
  <img src="docs/what-it-does.png" width="980" alt="CommitQuill feature overview: shortcut, local model, message rules, progress, timeline, and languages" />
</p>

- <img src="docs/icons/monitor.png" width="20" height="20" alt="" align="absmiddle" /> Tray icon and a global `Ctrl+Alt+G` shortcut.
- <img src="docs/icons/rocket.png" width="20" height="20" alt="" align="absmiddle" /> First-run guide with one clear project folder action. No sample data.
- <img src="docs/icons/folder.png" width="20" height="20" alt="" align="absmiddle" /> Full-width project selector in a custom Windows title bar.
- <img src="docs/icons/square-pen.png" width="20" height="20" alt="" align="absmiddle" /> Commit composer that grows with the message. No inner scrollbar.
- <img src="docs/icons/bars.png" width="20" height="20" alt="" align="absmiddle" /> Live generation stages, elapsed time, and a percentage bar that finishes with a check mark.
- <img src="docs/icons/list.png" width="20" height="20" alt="" align="absmiddle" /> Changed-file list with VS Code-style status colors. Files and recent commits refresh by themselves after edits and git commits.
- <img src="docs/icons/clock.png" width="20" height="20" alt="" align="absmiddle" /> Recent commits timeline with hash and relative time. The section starts closed and opens from its header.
- <img src="docs/icons/package.png" width="20" height="20" alt="" align="absmiddle" /> First-commit support for untracked files and folders that are not git repositories yet.
- <img src="docs/icons/chip.png" width="20" height="20" alt="" align="absmiddle" /> Local model server picker with auto-detect, plus online, missing-model, empty, and offline states. Auto picks the server that has your selected model.
- <img src="docs/icons/play.png" width="20" height="20" alt="" align="absmiddle" /> `Start Ollama` on the setup screen when Ollama is installed but stopped. The app runs `ollama serve` and refreshes itself when the server answers.
- <img src="docs/icons/plug.png" width="20" height="20" alt="" align="absmiddle" /> The footer model button shows the active server next to the model.
- <img src="docs/icons/bell.png" width="20" height="20" alt="" align="absmiddle" /> A footer badge appears when a newer GitHub release is available. The check can be turned off in settings.
- <img src="docs/icons/text-lines.png" width="20" height="20" alt="" align="absmiddle" /> 50/72 and Detailed message styles.
- <img src="docs/icons/globe.png" width="20" height="20" alt="" align="absmiddle" /> Five languages for the interface and the commit message, set separately: English, Turkish, German, Spanish, and French.
- <img src="docs/icons/gear.png" width="20" height="20" alt="" align="absmiddle" /> General settings from the title bar gear or `Ctrl+,`.
- <img src="docs/icons/copy.png" width="20" height="20" alt="" align="absmiddle" /> One-click copy.

## <img src="docs/icons/ruler.png" width="22" height="22" alt="" align="absmiddle" /> Message rules

### 50/72

- Subject: at most 50 characters.
- Body: each line at most 72 characters.
- The counter turns red and the footer names the exact line and overflow amount.
- Copy remains available, but the warning stays visible.

### Detailed

- No character limit.
- Type and scope are still validated.
- The subject gets an emoji, and every body bullet gets its own relevant emoji. Repeated emojis are varied, and the same emoji is never used more than twice. The `Emoji in detailed messages` switch turns all of it off.
- Invalid model output is retried once with a correction request. A second failure is shown as an error.

Types and scopes are normalized: uppercase is lowercased, spaces become hyphens, and common Turkish characters are transliterated. `feat(UI/Theme)` becomes `feat(ui/theme)`.

A `docs` subject is retried when the diff also changes code, and a scope that only repeats the repository name is dropped before the message is shown.

## <img src="docs/icons/image.png" width="22" height="22" alt="" align="absmiddle" /> Screenshots

<p align="center">
  <img src="docs/screenshot.png" width="700" alt="CommitQuill source control panel" />
</p>

<p align="center">
  <img src="docs/generating.png" width="700" alt="CommitQuill generating a message" />
</p>

## <img src="docs/icons/workflow.png" width="22" height="22" alt="" align="absmiddle" /> How it works

<p align="center">
  <img src="docs/how-it-works.png" width="940" alt="CommitQuill pipeline: git diff, context builder, local model, validator, copy or commit" />
</p>

The validator accepts Conventional Commits, strips code fences, normalizes the scope, and checks the selected character rules. If the first result is invalid, the request is repeated once with the validation error. A second failure is returned as an error.

## <img src="docs/icons/bolt.png" width="22" height="22" alt="" align="absmiddle" /> Performance

Measured on the target Windows 11 machine with the Release build:

<p align="center">
  <img src="docs/performance.png" width="940" alt="CommitQuill memory, startup, and idle CPU against its budgets" />
</p>

The software renderer keeps the binary small and avoids a WebView process tree.

## <img src="docs/icons/wrench.png" width="22" height="22" alt="" align="absmiddle" /> Build from source

Requirements:

- Windows 11 x64
- [Rust](https://rustup.rs/) 1.100 or newer
- Visual Studio Build Tools with the C++ workload. `build.cmd` loads it for you.
- A local model server: [Ollama](https://ollama.com/), [LM Studio](https://lmstudio.ai/), [Jan](https://jan.ai/), [KoboldCpp](https://github.com/LostRuins/koboldcpp/releases), or llama.cpp `llama-server`

```powershell
git clone https://github.com/Erogz/CommitQuill.git
cd CommitQuill/rust/CommitQuill

.\build.cmd run
.\build.cmd test
.\build.cmd build --release
```

`build.cmd` adds `%USERPROFILE%\.cargo\bin` and loads `vcvars64.bat` before calling Cargo. The release executable is `target\release\CommitQuill.exe`.

On Linux, install the toolchain and the desktop libraries first:

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libssl-dev libfontconfig1-dev
cargo build --release
```

`sh packaging/build-linux.sh` builds a `.deb`, a `.rpm`, a `.tar.gz` and an `.AppImage` into `dist/`. The script needs `rpmbuild` for the RPM and `mksquashfs` for the AppImage (`sudo apt install rpm squashfs-tools`).

## <img src="docs/icons/sliders.png" width="22" height="22" alt="" align="absmiddle" /> Usage

| Action | How |
| --- | --- |
| Open or hide the panel | `Ctrl+Alt+G` |
| Choose a project folder | Project selector in the title bar |
| Refresh changes and history | Automatic when files or git state change. Click `RECENT COMMITS` to show or hide the timeline. |
| Change the message style | Message style button next to Copy |
| Change the app or commit language | Settings, or `Ctrl+,` |
| Turn the update check on or off | Settings, `Check for updates` |
| Choose a model | Model button in the footer, with the active server next to the model |
| Generate a message | `Ctrl+Enter` or `Generate` |
| Copy the message | `Copy` |
| Move the window | Drag the empty title bar area |
| Minimize, maximize, close | Title bar controls |
| Open the panel | Tray icon or tray menu |
| Exit | Tray menu, `Exit` |

The app remembers the last project folder in its settings file.

## <img src="docs/icons/gear.png" width="22" height="22" alt="" align="absmiddle" /> Settings

Open settings with the gear in the title bar or `Ctrl+,`. Every change is saved as soon as you make it.

<p align="center">
  <img src="docs/settings.png" width="700" alt="CommitQuill settings screen" />
</p>

| Setting | What it does |
| --- | --- |
| App language | Language of the buttons, labels, and status messages in the app. Defaults to English. |
| Commit language | Language of the generated message. `Auto` follows the language of the recent commits in the repository. |
| Emoji in detailed messages | Starts the subject and every bullet with a relevant emoji in the detailed style. The `50/72` style keeps its optional emoji either way. |
| Model server | Where the prompt is sent. `Auto` probes every local server and picks the one that serves the selected model, falling back to Ollama. |
| Check for updates | One request to GitHub Releases at startup. Turn it off and the app makes no network request at all. |

## <img src="docs/icons/braces.png" width="22" height="22" alt="" align="absmiddle" /> Configuration

Settings live in `%APPDATA%\CommitQuill\settings.json` on Windows and `~/.local/share/CommitQuill/settings.json` on Linux:

```json
{
  "LastRepo": "C:\\path\\to\\repo",
  "Model": "qwen2.5-coder:7b",
  "Language": "auto",
  "CommitStyle": "50/72",
  "UiLanguage": "en",
  "Provider": "auto",
  "CheckUpdates": true,
  "Emoji": true
}
```

- `Language`: commit message language. `auto`, `en`, `tr`, `de`, `es`, or `fr`.
- `UiLanguage`: interface language. `en`, `tr`, `de`, `es`, or `fr`.
- `CommitStyle`: `50/72` or `detailed`.
- `Emoji`: `true` adds emoji to the subject and bullets of detailed messages. `false` keeps them out. The `50/72` style is not affected.
- `Provider`: `auto`, `ollama`, `lmstudio`, `jan`, `koboldcpp`, or `llamacpp`.
- `CheckUpdates`: `true` asks GitHub Releases for the latest version at startup. `false` skips the request.
- `Model`: any model exposed by the selected local server.

## <img src="docs/icons/lock.png" width="22" height="22" alt="" align="absmiddle" /> Privacy

- The only model requests go to local servers on `127.0.0.1`: Ollama `11434`, LM Studio `1234`, Jan `1337`, KoboldCpp `5001`, llama.cpp `8080`.
- At startup the app checks GitHub Releases once for a newer version. The request goes to `api.github.com` and sends no personal data. The Microsoft Store build skips this check.
- Diffs are held in memory and discarded after generation. They are never logged or written to disk.
- No analytics, crash reporting, or update checks.
- No account, API key, or cloud fallback.

## <img src="docs/icons/folder.png" width="22" height="22" alt="" align="absmiddle" /> Repository layout

```text
rust/CommitQuill/    Rust + Slint application
docs/                Logo, banner, screenshots, and attribution assets
```

## <img src="docs/icons/mark.png" width="22" height="22" alt="" align="absmiddle" /> Logo

The app icon and primary logo are the teal circle with a cream C: [docs/logo.png](docs/logo.png). A raw transparent alternate is available in [black](docs/logo-raw-black.png).

## <img src="docs/icons/file-text.png" width="22" height="22" alt="" align="absmiddle" /> License

[MIT](LICENSE)

The interface is built with [Slint](https://slint.dev) under the Slint Royalty-free 2.0 license.

Icons in the documentation images come from [Font Awesome Free](https://fontawesome.com/license/free). The VirusTotal mark is a trademark of its owner and appears only to link the scan report.

<p>
  <a href="https://slint.dev"><img src="docs/made-with-slint.png" alt="Made with Slint" height="48" /></a>
</p>
