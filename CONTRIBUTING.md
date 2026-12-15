# <img src="docs/icons/quill.png" width="22" height="22" alt="" />&nbsp;Contributing to CommitQuill

Thanks for taking the time to help. CommitQuill is a small desktop app with a narrow scope, so a short readable change is worth more than a large one.

## <sub><img src="docs/icons/heart.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Ways to help

- Report a bug with the [bug report form](https://github.com/Erogz/CommitQuill/issues/new?template=bug_report.yml).
- Suggest an idea with the [feature request form](https://github.com/Erogz/CommitQuill/issues/new?template=feature_request.yml).
- Improve the docs, a translation or the [website](https://erogz.github.io/CommitQuill/).
- Send a focused pull request.
- Report an accessibility barrier. See [ACCESSIBILITY.md](ACCESSIBILITY.md).
- Report a security problem privately. See [SECURITY.md](SECURITY.md).

## <sub><img src="docs/icons/info.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Before you start

Open an issue before a larger pull request so the scope is clear and nobody duplicates work. Small fixes, like a typo, a broken link or an obvious bug, can go straight to a pull request.

## <sub><img src="docs/icons/shield.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Project rules

These are not preferences. A change that breaks one of them will not be merged.

- **Local only.** Model calls go to a model server on localhost. No cloud service, no telemetry, no crash upload, no account.
- **The app never commits or pushes.** It generates a message, and the user copies it into their own tool.
- **No WebView, Electron or Tauri.** The interface is Rust and Slint with the software renderer.
- **Windows 11 x64 and Linux x64 only.** Windows 10 and macOS are out of scope.
- **New dependencies need a reason.** If the standard library or an existing crate can do the job, use that.
- **Diffs are never logged and never written to disk.** They are held in memory and dropped.
- **The UI thread never blocks.** Git and HTTP work runs on short lived threads.

## <sub><img src="docs/icons/bolt.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Performance budget

The app is a tray tool, so it has to stay small and quiet. On a Release build, after 10 seconds idle:

- Warm start at most 800 ms. First start after a reboot at most 1500 ms.
- Private memory at most 80 MB while visible, 70 MB while hidden.
- Idle CPU at most 0.5 percent averaged over 5 seconds, and 0 percent while hidden.
- No polling, no timer and no background loop. Work is event driven.

The 1.13 baseline is 483 ms warm start, 7.2 MB private memory and 15.7 MB for the executable. A change that pushes past the budget is not accepted, even when it is convenient.

## <sub><img src="docs/icons/wrench.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Development setup

Requirements:

- Rust 1.85 or newer, which is the minimum for edition 2024.
- Windows: Visual Studio Build Tools with the C++ workload. The MSVC linker is required.
- Linux: the usual Slint build dependencies for your distribution.

On Windows:

```powershell
git clone https://github.com/Erogz/CommitQuill.git
cd CommitQuill/rust/CommitQuill
.\build.cmd run
.\build.cmd test
```

`build.cmd` adds `%USERPROFILE%\.cargo\bin` to PATH and loads `vcvars64.bat`, so it works even when `cargo` is not on PATH. Use it instead of calling `cargo` directly.

On Linux:

```bash
cd rust/CommitQuill
cargo build --release
cargo test
```

Linux packages are built from the repository root with `sh packaging/build-linux.sh`.

## <sub><img src="docs/icons/square-pen.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Writing style

These rules apply to every file: code comments, UI text, README, docs and commit messages.

- English, short sentences, one idea per sentence.
- Conventional Commits for commit messages, with a subject of at most 72 characters.
- One topic per commit. A code change and a settings change are separate commits.
- No em dash and no en dash. Use a comma, a colon, a period or parentheses.
- Say what the user sees, not what the code does internally.

## <sub><img src="docs/icons/pull-request.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Pull requests

- Keep the change focused. One problem per pull request.
- Explain the user facing reason in the description.
- Run `.\build.cmd test` and make sure every test passes.
- Add a screenshot or a recording when the interface changes.
- Reference the issue the pull request closes.

A pull request is closed without merge when it adds macOS or Windows 10 support, a cloud fallback, telemetry, an account system, a WebView, or a bundled model server.

## <sub><img src="docs/icons/globe.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Translations

English is the source language. The other languages live in `rust/CommitQuill/src/i18n.rs`, and the matching strings are generated into `ui/app.slint`. The `cargo test` suite checks that every key in the table appears in the Slint file, so a missing string fails the build. Keep the key order and the sentence length close to the original, because the menus have fixed heights.

## <sub><img src="docs/icons/file-text.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;License

Contributions are accepted under the MIT license, the same as the project. See [LICENSE](LICENSE).
