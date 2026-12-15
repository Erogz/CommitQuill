# <img src="docs/icons/tag.png" width="28" height="28" alt="" align="absmiddle" />&nbsp;Changelog

All notable changes to CommitQuill are documented here. The project adheres to [Semantic Versioning 2.0.0](https://semver.org/).

## [1.15.0] - 2026-12-15

### Added

- Recent commits is now collapsible. The section starts closed, and clicking the header opens or closes the timeline.

### Fixed

- After committing in VS Code or another tool, the changes list and recent commits now refresh right away. Git writes commit and staging state under `.git`, and the folder watcher skipped that folder before.

## [1.14.1] - 2026-12-15

### Security

- Git runs with repository config hooks disabled: `core.fsmonitor`, external diff drivers and textconv filters from an opened repo no longer execute commands. Diff calls also pass `--no-textconv` and git inherits `GIT_OPTIONAL_LOCKS=0`.
- Untracked symlinks are not followed when building the synthetic diff, so files outside the repository stay out of the prompt.
- Model requests only go to a loopback listener owned by the current user. Another local process on the port blocks the request with a clear message instead of receiving the diff.
- The update check accepts only `https://github.com/Erogz/CommitQuill/` links, the `COMMITQUILL_UPDATE_URL` override is gone from release builds, and opening a URL requires `https://`.
- GitHub Actions are pinned to full commit hashes, the CI toolchain is installed with a pinned rustup version, and `build-msix.ps1 -InstallTools` checks the SDK package sha256.
- The site sends a Content-Security-Policy, loads its copy script from `site.js`, and uses CSS classes for the meter widths instead of inline styles.

## [1.14.0] - 2026-12-15

### Added

- The changes list and recent commits now refresh by themselves when files in the project folder change. The folder is watched, an edit or git command burst settles before one refresh runs, and a hidden window skips the work.

### Changed

- The refresh button in the changes header is gone.

### Fixed

- A large diff no longer hides most of the changes from the model. When the diff passes the 40k character limit, every changed file gets an equal share of the budget, and the prompt also carries the full list of changed paths. Before, the first one or two big files could fill the limit, so a repo with 43 changed files still got a one-line message about one file.
- The system prompt tells the model not to repeat or lightly edit a recent commit subject, after a truncated diff made it copy an older subject word for word.

## [1.13.3] - 2026-12-15

### Fixed

- New files that are not added to git yet now reach the model. Before, a working tree with both modified and untracked files sent only the modified files, so the message ignored the new ones even though the changes list showed them. Lock files and minified files stay out of the diff when they are untracked.

## [1.13.2] - 2026-12-09

### Fixed

- Linux gets the single instance behavior Windows already had. A second launch no longer opens a second copy. The running window comes up, from the tray as well, and the second process exits.

## [1.13.1] - 2026-12-09

### Fixed

- Launching CommitQuill while it is already running no longer opens a second copy. The running window comes to the front, from the tray as well.

## [1.13.0] - 2026-12-08

### Added

- An installed Ollama that is not running now gets its own setup screen: `Ollama is not running` with a `Start Ollama` button. The button runs `ollama serve`, the footer shows the start, and the screen refreshes itself once the server answers.
- The other local servers keep their start hints. They are GUI apps or need a model path on the command line, so CommitQuill does not start them.

## [1.12.0] - 2026-12-07

### Added

- An `Emoji in detailed messages` switch. Turning it off keeps emoji out of the subject and body of detailed messages. The `50/72` style is unchanged.
- German for the interface and for generated commit messages, next to English and Turkish.
- Spanish and French for the interface and for generated commit messages.
- CommitQuill is published in the Microsoft Store. The Store package is signed and never runs the GitHub update check.

### Changed

- The message box has a single focus frame. The extra underline under the text is gone, and the frame fades in instead of snapping.

### Changed

- The prompts now carry a type table, scope guidance, one worked example per style, and a rule that treats the diff as data instead of instructions.
- A `docs` subject is rejected and retried when the diff also changes code, and a scope that only repeats the repository name is dropped.

## [1.11.0] - 2026-12-07

### Changed

- New app icon: a circular teal tile with a calligraphic cream C. The glyph is optically centered and the tile has a single clean edge.
- The banner, MSIX assets, store art, and screenshots use the new icon.
- The generation panel is reworked: the percentage sits at the right edge, the elapsed time is a chip, and the step list has clearer contrast.

## [1.10.0] - 2026-12-07

### Added

- The settings screen is rebuilt as a row list: an icon, a title, a description, and a dropdown or switch on the right of each row.
- A `Check for updates` switch. Turning it off removes the GitHub request at startup. The `CheckUpdates` setting is new and defaults to `true`.

### Changed

- Settings rows follow the Windows 11 settings pattern and the screen scrolls when the window is short.
- A dropdown opens in place of its button, with the selected option occupying the button position and the rest extending below.

## [1.9.1] - 2026-12-07

### Added

- `Ctrl+O` opens the project folder picker.
- A `Set up a local server` row in the model menu reopens the setup screen after it was dismissed.

### Changed

- Reduced motion follows the system setting. The progress bar, the settings slide, and the composer resize turn off when the system asks for less motion.
- Generate is disabled when there are no changes, and Copy is disabled when the message is empty.
- Closing the window hides it. The tray menu exits the app.
- The footer no longer repeats the empty repository message.
- The update badge reads `Update available: vX`.

### Fixed

- Interface text, runtime errors, and accessible names follow the selected interface language.
- Validation and model errors are localized instead of staying English.
- The progress bar no longer lags behind the stage text.

## [1.9.0] - 2026-12-07

### Added

- Linux x64 support: tray icon, global `Ctrl+Alt+G`, file picker, clipboard, and the same model providers. A `.deb` package is available for Debian and Ubuntu based systems.
- The `Ctrl+Alt+G` shortcut is registered through the desktop portal on Wayland and through `RegisterHotKey` style X11 handling on Xorg. When the portal cannot grant the shortcut, the footer says so.
- Automatic update check against GitHub Releases. A footer badge appears when a newer release exists and opens the release page. Store builds skip the check.
- A monochrome icon set replaces the Segoe Fluent glyphs, so the interface looks the same on Windows and Linux.

### Changed

- The app makes one HTTPS request to GitHub at startup for the update check. It is skipped in the Store build.
- Windows only dependencies are limited to the Windows target build.

### Removed

- macOS is no longer a target. Windows 11 x64 and Linux x64 are the supported platforms.

### Fixed

- Auto-detect prefers the server that has the selected model, so a second running server does not take over the selection.
- The update check no longer panics on Linux when TLS support is selected.

## [1.8.0] - 2026-12-07

### Added

- Local model server support: Ollama, LM Studio, Jan, KoboldCpp, and llama.cpp (`llama-server`).
- Auto-detect: the app picks the first running server on its default port.
- Model server picker in settings, with `Auto` as the default.
- The startup screen lists every supported local server with a download link and model instructions.

### Changed

- CommitQuill no longer requires Ollama. Any supported local server works, and the model list comes from the selected server.
- The model menu and the setup screen are provider-neutral.
- The footer model button shows the active server next to the model.
- The model menu header names the active server.

## [1.7.7] - 2026-12-07

### Changed

- Recent commits shows the last 5 commits only.
- The changes list shows staged files only when staged changes exist, otherwise it shows every change.

### Fixed

- Selecting Turkish as the commit language now produces a Turkish message. The local model output is translated after generation.
- When the local model keeps returning an invalid message, the output is shown with a warning instead of being discarded.
- The setup and uninstall windows open in the center of the screen.
- The icon in the Ollama check row is vertically centered with its text.

## [1.7.6] - 2026-12-07

### Fixed

- Uninstall removes the whole install folder, including `Uninstall.exe`, when the uninstaller runs from inside that folder.
- Uninstall cleanup runs on every close path, and it waits longer before giving up on a locked file.

## [1.7.5] - 2026-12-07

### Added

- First-run onboarding with a single-page, three-step guide and a large project folder action.
- Install folder can be edited or browsed in the setup installer.
- Generate panel uses the setup progress style with a 6 px bar, percentage, and four-step checklist.
- Recent commits use a vertical timeline with connected nodes.
- General settings screen with app language and commit language, opened from the title bar gear or `Ctrl+,`.
- English and Turkish interface labels.
- README pipeline, performance, and feature overview diagrams generated with Python.

### Changed

- README diagrams use transparent PNG backgrounds.
- Recent commits timeline is continuous, with lines touching each node.
- The title bar settings gear has a visible border.
- Composer actions use a 50/30/20 layout: Generate, Copy, Message style.
- Message style moved from the commit header to the new bottom action.
- The project selector leaves a gap before the window controls and gains a settings gear on its left.
- Detailed messages vary body emojis and never repeat the same emoji more than twice.
- Setup shows an invalid install path inline instead of switching to the error screen.
- Setup progress starts at 0% and visibly fills to 100% before the success screen.
- Open from setup brings the app to the front and centers it once.
- Setup topbar and install location icons are vertically centered with their text.
- Browse button is sized to match the install path field.
- Result screens place the status icon beside the heading instead of above it.
- README version badge uses a darker teal for readable text.

### Fixed

- Progress fill is anchored to the left edge.
- Uninstall removes the full install folder, including Uninstall.exe and custom install locations.
- Uninstall cleanup waits for the uninstaller process to exit and retries locked files.
- Performance diagram footer text is fully visible.

## [1.7.4] - 2026-12-07

### Added

- Custom uninstall window with app, shortcut, and optional settings removal.
- Install progress checklist for copying files, shortcuts, uninstall registration, and final setup.
- Percentage progress and stage list in the setup installer.

### Changed

- Launching `Uninstall.exe` directly now opens the uninstall window instead of the setup window.

## [1.7.3] - 2026-12-07

### Added

- Custom per-user Windows setup with welcome, progress, success, and error screens.
- Start Menu shortcut, optional desktop shortcut, and Apps & Features uninstall entry.
- Version label centered in the application footer.

### Changed

- Detailed messages now give every body bullet its own relevant emoji.
- README reorganized around the product, installation, and contribution path.
- Setup typography and spacing were enlarged and aligned.

## [1.7.2] - 2026-12-07

### Changed

- The title bar drag handle is now an empty area; the three dots were removed.

## [1.7.1] - 2026-12-06

### Changed

- Invalid model output is retried once with the validator error included in the correction request.
- Conventional Commit types and scopes are normalized instead of rejected. Uppercase, spaces, and common Turkish characters are converted to valid values.
- 50/72 limit warnings now name the subject or body line and the number of characters over the limit.
- The generation bar fills from the left and shows the current percentage.
- The model status dot is centered in the footer model button.

## [1.7.0] - 2026-12-06

### Added

- Ollama model picker in the footer. It lists installed models from `/api/tags` and saves the selected model.
- Online, missing-model, no-models, and offline states with exact recovery commands.
- Determinate generation progress that reaches 100 percent and turns into a check mark before closing.

### Changed

- Rule and character indicators swapped places in the commit message header.
- The message style control now has a visible button border and background.
- Recent commits use one line: subject on the left, hash and relative time on the right.
- A drag grip now sits between the project selector and the window controls.
- The model status dot updates when generation detects an offline Ollama server or a missing model.

## [1.6.0] - 2026-12-06

### Added

- Elapsed seconds and a moving shimmer in the generation panel, so long local-model calls visibly stay active.
- Separate rule and character icons in the commit message header.
- Guaranteed subject and body emoji for Detailed messages when the model omits them.

### Changed

- The commit message is cleared before each generation request.
- File status colors now follow VS Code defaults: modified, added, deleted, renamed, and untracked.
- Generate and Copy now use a 70/30 split. Copy has a text label.
- File icons and status letters are vertically aligned with file names.
- The branch badge and the commit message header icon are vertically centered.

## [1.5.0] - 2026-12-06

### Added

- Live generation stages: reading changes, preparing the request, contacting the local model, and validating the message.
- Indeterminate progress panel inside the composer while generation runs.

### Changed

- The commit message composer grows with its content. The message editor no longer uses an inner scrollbar.
- The project selector in the title bar fills the space between the app name and the window controls.
- The project selector now shows the project name, branch, a `Change` label, and a chevron.

## [1.4.0] - 2026-12-06

### Added

- Message generation for a repository with no commits yet. Untracked files are included as new-file diffs.
- Message generation for folders without a git repository. The selected folder's files are read as a new project.
- First-commit context in the request, including the active message style.

### Changed

- The folder picker now accepts project folders that are not git repositories.
- File discovery skips common build and dependency folders and caps the first-commit diff at 40,000 characters.

## [1.3.0] - 2026-12-06

### Added

- Message style menu in the commit message header.
- 50/72 style: 50 character subject and 72 character body lines.
- Detailed style: no character limit, a richer body, and emoji-rich output.
- `CommitStyle` setting with `50/72` and `detailed` values.
- Selected style label and a larger copy button in the composer.

### Changed

- The subject counter now follows the selected style instead of always using 72 characters.

## [1.2.0] - 2026-12-06

### Added

- Custom frameless title bar with a repository switcher, drag region, minimize, maximize, and close controls.
- Source control layout with a commit composer, changed-file list, and recent commit history.
- File status indicators and commit hash plus relative time in the history list.
- Refresh action for changes and history.
- Dedicated scrollbar rail that keeps all content clear of the scrollbar.
- Panel focus handling that clears the editor when clicking outside it.
- Icons on the commit message, changes, and recent commits headers.

### Changed

- Window size is now 760 by 700 pixels, with denser spacing for the source control layout.
- The status footer shows the active model and reports errors inline.
- Git commands run without opening console windows.

## [1.1.0] - 2026-12-06

### Added

- Windows 11 Settings-style interface with a page header, card rows, Segoe Fluent icons, and hover states.
- Error styling for status messages.

### Changed

- Repository selection is now a clickable settings-style row.
- Commit message editor and actions are grouped into a settings-style card and footer.
- Restore the tiled teal C logo for the app, tray, and README.
- Remove the duplicate app title and logo from the content area; the native title bar carries the app identity.

## [1.0.1] - 2026-12-06

### Changed

- Use the raw teal gradient C logo in the README, app header, Windows icon, and tray icon.

### Fixed

- Launch as a GUI executable without a console window.
- Use the CommitQuill logo for the window, taskbar, and Alt+Tab icons.
- Remove the black background from the Slint attribution badge.

## [1.0.0] - 2026-12-06

### Added

- Native Windows 11 tray app built with Rust and Slint.
- Global shortcut `Ctrl+Alt+G` and a tray menu.
- Repository picker with last repository memory.
- Staged diff with working tree fallback.
- Local Ollama generation with `qwen2.5-coder:7b`.
- Conventional Commits validation with one retry.
- Lock and generated file filters, 40k character diff cap.
- Editable commit message and clipboard copy.
- Settings file at `%APPDATA%\CommitQuill\settings.json`.
- Teal C quill logo, tray icon, and executable icon.
- 16 Rust tests.

### Performance

- 5.2 MB private memory, 36.2 MB working set, 596 ms warm start, 0% idle CPU.

