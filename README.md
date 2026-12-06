<p align="center">
  <img src="docs/logo.png" width="112" alt="CommitQuill logo" />
</p>

# CommitQuill

**A local-first commit message writer for Windows.**

CommitQuill reads your git diff and turns it into a clean [Conventional Commits](https://www.conventionalcommits.org/) message with a model running on your own machine. No account, no API key, no subscription, and no code leaving your PC.

![Rust 1.100](https://img.shields.io/badge/Rust-1.100-000000?logo=rust&logoColor=white)
![Slint 1.19](https://img.shields.io/badge/Slint-1.19-2379F4)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
![Version](https://img.shields.io/badge/version-1.7.2-2ea043)
![Local inference](https://img.shields.io/badge/inference-local-black)
![Status](https://img.shields.io/badge/status-early%20development-orange)

> **Status:** early development. Windows builds are available from [Releases](https://github.com/Erogz/CommitQuill/releases).

## Why

Commit messages are the part of git everyone skips. The convenient generators are either tied to an editor subscription or send your diff to someone else's server.

CommitQuill takes a different route:

- **Any workflow.** Terminal, another editor, GitHub Desktop. If it is a project folder, it works.
- **Nothing leaves the machine.** The diff goes to a local Ollama model over `localhost`.
- **One keystroke.** `Ctrl+Alt+G` toggles a compact panel on the repo you used last.
- **Small and fast.** Rust and Slint, with no WebView and no background timers.

## What works today

- Tray icon and `Ctrl+Alt+G` toggle a compact panel on the last repository.
- Custom title bar with a full-width project selector, drag region, and window controls.
- Commit composer at the top, followed by changed files and recent commits.
- The composer grows with the message. Long commit messages never get an inner scrollbar.
- Generation shows live stages and elapsed seconds, then reaches 100 percent with a check mark.
- The footer model picker lists installed Ollama models and handles offline, missing-model, and no-model states.
- Reads staged changes; falls back to the working tree when nothing is staged.
- Works with a first commit: untracked files and folders without git are read as new files.
- Generates a Conventional Commits message with a local Ollama model.
- Two message styles: 50/72 rule or a detailed message with no character limit and guaranteed emoji in the subject and body.
- The message is editable and can be copied with one click.
- Shows the repository, branch, change count, file statuses, and the active model.
- Skips lock and generated files, caps large diffs, and says when it truncated.
- Clear errors when Ollama or the model is missing, with the exact command to fix it.

## Message rules

- **50/72 style:** the subject is limited to 50 characters and body lines to 72 characters. The counter turns red and the footer names the line and the overflow amount when a limit is exceeded.
- **Detailed style:** there is no character limit. The type and scope must still be valid, and emojis are added when the model omits them.
- Generated output that fails validation is retried once with the validation error used as a correction request. If it still fails, the error is shown and the message stays empty.
- Types and scopes are normalized: uppercase is lowercased, spaces become hyphens, and common Turkish characters are transliterated.

## Screenshot

<p align="center">
  <img src="docs/screenshot.png" width="680" alt="CommitQuill source control panel" />
</p>

<p align="center">
  <img src="docs/generating.png" width="680" alt="CommitQuill generating a message" />
</p>

## How it works

```
git diff -> context builder -> Ollama (localhost) -> validator -> you copy / commit
```

The validator rejects anything that is not a valid Conventional Commit and strips code fences. If the first result is invalid, the request is repeated once with the validation error. A second failure is shown as an error.

## Performance

Measured on the target machine with the Release build:

| Metric | Value |
| --- | --- |
| Private memory | 7.2 MB |
| Working set | 28.2 MB |
| Warm start | 483 ms |
| Idle CPU | 0.00% |
| Processes | 1 |

The software renderer keeps the binary small and avoids a WebView process tree.

## Install

Download the latest `CommitQuill-<version>-setup.exe` from [Releases](https://github.com/Erogz/CommitQuill/releases). The setup installs for the current Windows account under `%LOCALAPPDATA%\Programs\CommitQuill`, creates a Start Menu shortcut, and optionally a desktop shortcut. It does not require administrator rights.

[Ollama](https://ollama.com/) must be running locally for message generation, with at least one model installed:

```powershell
ollama pull qwen2.5-coder:7b
```

## Requirements

To build from source:

- Windows 11 (x64)
- [Rust](https://rustup.rs/) 1.100 or newer
- Visual Studio Build Tools with the C++ workload. `build.cmd` loads it for you.

## Build from source

```powershell
git clone https://github.com/Erogz/CommitQuill.git
cd CommitQuill/rust/CommitQuill

.\build.cmd run
.\build.cmd test
.\build.cmd build --release
```

`build.cmd` adds `%USERPROFILE%\.cargo\bin` and loads `vcvars64.bat` before calling Cargo. The Release executable is `target\release\CommitQuill.exe`.

## Usage

| Action | How |
| --- | --- |
| Open or hide the panel | `Ctrl+Alt+G` |
| Choose a project folder | Full-width folder selector in the title bar |
| Refresh changes and history | Refresh button next to `Changes` |
| Change the message style | Gear button in the commit message header |
| Choose an Ollama model | Model button in the footer |
| Generate a message | `Generate` |
| Copy the message | Copy button beside `Generate` |
| Move the window | Drag the title bar |
| Minimize, maximize, close | Title bar controls |
| Open the panel | Tray icon or tray menu |
| Exit | Tray menu, `Exit` |

The app remembers the last project folder in its settings file.

## Configuration

Settings live in `%APPDATA%\CommitQuill\settings.json`:

```json
{
  "LastRepo": "C:\\path\\to\\repo",
  "Model": "qwen2.5-coder:7b",
  "Language": "auto",
  "CommitStyle": "50/72"
}
```

`Language` accepts `auto` (match repo history), `en`, or `tr`. `CommitStyle` accepts `50/72` (50 character subject, 72 character body lines) or `detailed` (no length limit, richer body, emojis). A settings window is planned for model, language, and hotkey; for now edit the file and restart the app.

## Privacy

- The only network call is to `http://127.0.0.1:11434` (Ollama).
- Diffs are held in memory and discarded after generation; they are never logged or written to disk.
- No analytics, crash reporting, or update checks.

## Repository layout

```
rust/CommitQuill/    active Rust + Slint app
docs/                logo and attribution assets
```

## Contributing

The project is in its early stage, so please open an issue before a pull request to agree on scope. This repository follows Conventional Commits. See [CHANGELOG.md](CHANGELOG.md) for the release history. Versioning follows [Semantic Versioning 2.0.0](https://semver.org/).

## Logo

The app icon and primary logo are the tiled teal C: [docs/logo.png](docs/logo.png). A raw transparent alternate is available in [black](docs/logo-raw-black.png).

## License

[MIT](LICENSE)

The interface is built with [Slint](https://slint.dev) under the Slint Royalty-free 2.0 license.

<p>
  <a href="https://slint.dev"><img src="docs/made-with-slint.png" alt="Made with Slint" height="48" /></a>
</p>








