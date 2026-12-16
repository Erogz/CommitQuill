# <img src="docs/icons/shield.svg" width="22" height="22" alt="" />&nbsp;Security policy

## <sub><img src="docs/icons/tag.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;Supported versions

Security fixes land in the latest release. Older releases are not patched.

| Version | Supported |
| --- | --- |
| Latest release | Yes |
| Older releases | No |

Supported platforms are Windows 11 x64 and Linux x64. Windows 10 and macOS are out of scope.

## <sub><img src="docs/icons/bug.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;Reporting a vulnerability

Use GitHub private vulnerability reporting. Open the [Security tab](https://github.com/Erogz/CommitQuill/security) and click **Report a vulnerability**.

Do not open a public issue for a security problem. Public issues are for bugs, ideas, and questions.

A useful report includes:

- CommitQuill version and install method (setup, portable, deb, or Store)
- Operating system and version
- Steps to reproduce
- Expected result and actual result
- Impact, as you understand it
- A proof of concept, if you have one

## <sub><img src="docs/icons/clock.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;What to expect

This project is maintained by one person, so timelines are best effort.

- Acknowledgement within 7 days.
- An assessment within 30 days.
- A fix, or a written decision to not fix, in the next release when the report is valid.

There is no bug bounty. If you want credit, say so and the published advisory will list your name.

## <sub><img src="docs/icons/target.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;Scope

CommitQuill runs on your computer. It reads a git diff, sends it to a model server on localhost, and shows the generated commit message. It does not commit, push, or upload anything. The only request that leaves the machine is the optional update check to `api.github.com`, and that check can be turned off in settings.

In scope:

- The diff, the repository path, the repository name, or the settings file being sent anywhere other than the configured localhost model server.
- Command injection or path traversal through file names, branch names, repository names, or model output.
- Crashes or memory corruption caused by a crafted diff, repository, or model server response.
- The update check accepting a file from a host other than GitHub, or following an unvalidated redirect.
- Secrets or diffs written to disk or to logs.
- Windows tray, hotkey, or registry handling that lets a low-privilege process change the app.
- Linux portal, `.desktop` entry, or deb packaging that lets a local user escalate privileges.

Out of scope:

- SmartScreen or antivirus warnings caused by unsigned setup files. Releases are unsigned.
- A model returning a bad or malicious commit message. The message is validated and you choose whether to use it.
- Bugs in a third-party model server (Ollama, LM Studio, Jan, KoboldCpp, llama.cpp). Report those upstream. Dependabot tracks dependency updates in this repository.
- Scanner output with no reproducible proof of concept.
- Denial of service that needs a diff or a model server you already control.
- Missing hardening that requires administrator rights or physical access.
- Feature requests, questions, and general bugs. Use issues for those.

## <sub><img src="docs/icons/anchor.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;Safe harbor

Research that follows this policy is welcome. We will not pursue legal action for it. Do not access data that is not yours, do not attack other users, and give us time to ship a fix before publishing details.

## <sub><img src="docs/icons/workflow.svg" width="24" height="24" alt="" align="top" /></sub>&nbsp;Automated checks

Code scanning, Dependabot alerts, Dependabot security updates, and secret scanning are enabled on this repository.
