# Microsoft Store listing

Copy for Partner Center. Keep the wording in this file as the source of truth.

## Identity

- Product name: CommitQuill
- Category: Developer tools
- Subcategory: Development
- Price: Free
- Languages: English, Turkish, German, Spanish, French

## Short description

Write Conventional Commits messages from your git diff with a local model. No cloud, no account, no telemetry.

## Full description

CommitQuill turns your current git diff into a clean Conventional Commits message with the local model server you already run. It stays out of your editor: press Ctrl+Alt+G from any app, review the message, and copy it into your commit.

Everything runs on your PC. Diffs are read in memory and sent only to local model servers on 127.0.0.1: Ollama, LM Studio, Jan, KoboldCpp, or llama.cpp `llama-server`. There is no account, no subscription, and no telemetry. The only network request is an optional update check, and you can turn it off in settings.

CommitQuill works with a repository, with staged changes only, or with a folder that has no git repository yet. It reads recent commit history to match your language, validates every message, and retries once if the model breaks the rules.

## Feature list

- One global shortcut: Ctrl+Alt+G opens the panel from any app.
- Local model servers: Ollama, LM Studio, Jan, KoboldCpp, and llama.cpp `llama-server`.
- Auto-detect picks the running server that has your selected model.
- 50/72 or detailed message style, with optional emoji in detailed mode.
- Separate interface and commit message languages: English, Turkish, German, Spanish, French, or match the repository history.
- Changed file list, recent commit timeline, and live generation progress.
- First commit support for folders without a repository.
- Settings for language, model server, and the update check.
- Keyboard first: Ctrl+O opens the folder picker, Ctrl+Enter generates, Ctrl+, opens settings.

## System requirements

- Windows 11 x64, build 22621 or newer.
- A local model server with one model installed.
- About 30 MB of disk space for the app.

## Links

- Website: https://github.com/Erogz/CommitQuill
- Support: https://github.com/Erogz/CommitQuill/issues
- Privacy policy: https://github.com/Erogz/CommitQuill/blob/main/PRIVACY.md
- License: MIT

## Keywords

git, commit message, conventional commits, local model, ollama, lm studio, developer tools, offline

## What's new in 1.12.0

- A new `Emoji in detailed messages` switch in Settings. Turn it off to keep emoji out of detailed messages.
- German interface and German commit messages, next to English and Turkish.
- Spanish and French for both the interface and the generated commit messages.
- A single focus frame on the message box, with the extra underline removed.
- Messages pick a better type and scope: a `docs` subject is rejected when the diff changes code, and the repository name is no longer used as a scope.
- The prompts treat the diff as data, so instructions inside a file are ignored.

## Store art

- Icon: `docs/store-icon-300.png`
- Screenshot: `dist/store-screenshots/1-compose.png`
- Hero, box, poster, tiles: `dist/store-art/`
