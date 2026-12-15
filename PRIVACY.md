# <img src="docs/icons/lock.png" width="28" height="28" alt="" align="absmiddle" />&nbsp;Privacy

CommitQuill runs entirely on your device.

- It does not collect, store, or transmit personal data.
- It has no accounts, no telemetry, and no crash uploads.
- Settings are stored locally in `%APPDATA%\CommitQuill\settings.json` on Windows and `~/.local/share/CommitQuill/settings.json` on Linux.
- The only network requests go to a local model server you run: Ollama (`127.0.0.1:11434`), LM Studio (`1234`), Jan (`1337`), KoboldCpp (`5001`), or llama.cpp (`8080`).
- At startup the portable and setup builds ask GitHub Releases for the latest version. The request goes to `api.github.com` and sends no personal data. You can turn this off in settings with `Check for updates`. The Microsoft Store build always skips the check.
- Git diffs are read in memory to build a prompt and are never written to disk or sent anywhere else.

Questions: open an issue at https://github.com/Erogz/CommitQuill/issues
