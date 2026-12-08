# Microsoft Store listing

Copy for Partner Center. Keep the wording in this file as the source of truth, and
update the listing whenever this file changes.

## Identity

- Product name: CommitQuill
- Listing: https://apps.microsoft.com/detail/9NF2CWT604ZB
- Status: live
- Category: Developer tools
- Subcategory: Development
- Price: Free
- Listing languages: English (United States) and Turkish (Turkey). The app itself
  also ships German, Spanish and French. Add those listing languages in Partner
  Center only if translated store pages are wanted.
- Package: MSIX from `.\build-msix.ps1`, signed by the Store. A packaged build
  never runs the GitHub update check, so the Store copy is the one with zero
  network requests.

## English (en-US)

### Short description

Write Conventional Commits messages from your git diff with a local model. No cloud, no account, no telemetry.

### Full description

CommitQuill turns your current git diff into a clean Conventional Commits message with the local model server you already run. It stays out of your editor: press Ctrl+Alt+G from any app, review the message, and copy it into your commit.

Everything runs on your PC. Diffs are read in memory and sent only to local model servers on 127.0.0.1: Ollama, LM Studio, Jan, KoboldCpp, or llama.cpp `llama-server`. There is no account, no subscription, and no telemetry. The Store build makes no update request at all.

CommitQuill works with a repository, with staged changes only, or with a folder that has no git repository yet. It reads recent commit history to match your language, validates every message, and retries once if the model breaks the rules.

### Feature list

- One global shortcut: Ctrl+Alt+G opens the panel from any app.
- Local model servers: Ollama, LM Studio, Jan, KoboldCpp, and llama.cpp `llama-server`.
- Auto-detect picks the running server that has your selected model.
- 50/72 or detailed message style, with optional emoji in detailed mode.
- Separate interface and commit message languages: English, Turkish, German, Spanish, French, or match the repository history.
- Changed file list, recent commit timeline, and live generation progress.
- First commit support for folders without a repository.
- Settings for language, model server, and the update check.
- Keyboard first: Ctrl+O opens the folder picker, Ctrl+Enter generates, Ctrl+, opens settings.

### What's new in 1.12.0

- A new `Emoji in detailed messages` switch in Settings. Turn it off to keep emoji out of detailed messages.
- German interface and German commit messages, next to English and Turkish.
- Spanish and French for both the interface and the generated commit messages.
- A single focus frame on the message box, with the extra underline removed.
- Messages pick a better type and scope: a `docs` subject is rejected when the diff changes code, and the repository name is no longer used as a scope.
- The prompts treat the diff as data, so instructions inside a file are ignored.

## Turkish (tr-TR)

### Kısa açıklama

Git diff'ini yerel model sunucusuyla Conventional Commits mesajına çevirir. Hesap yok, bulut yok, telemetri yok.

### Tam açıklama

CommitQuill, geçerli git diff'ini zaten çalıştırdığın yerel model sunucusuyla temiz bir Conventional Commits mesajına çevirir. Editörünün dışında kalır: herhangi bir uygulamada Ctrl+Alt+G tuşlarına bas, mesajı gözden geçir ve commit'ine kopyala.

Her şey bilgisayarında çalışır. Diff bellekte okunur ve yalnızca 127.0.0.1 üzerindeki yerel model sunucularına gider: Ollama, LM Studio, Jan, KoboldCpp veya llama.cpp `llama-server`. Hesap yok, abonelik yok, telemetri yok. Mağaza sürümü hiçbir güncelleme isteği yapmaz.

CommitQuill bir repoda, yalnızca staged değişikliklerle veya henüz git reposu olmayan bir klasörde çalışır. Dilini eşlemek için son commit geçmişini okur, her mesajı doğrular ve model kuralları bozarsa bir kez yeniden dener.

### Özellikler

- Tek global kısayol: Ctrl+Alt+G paneli her uygulamadan açar.
- Yerel model sunucuları: Ollama, LM Studio, Jan, KoboldCpp ve llama.cpp `llama-server`.
- Otomatik algılama, seçili modeli barındıran çalışan sunucuyu seçer.
- 50/72 veya ayrıntılı mesaj stili; ayrıntılı stilde isteğe bağlı emoji.
- Arayüz ve commit mesajı dili ayrı: İngilizce, Türkçe, Almanca, İspanyolca, Fransızca veya repo geçmişine uy.
- Değişen dosya listesi, son commit zaman çizelgesi ve canlı üretim ilerlemesi.
- Reposu olmayan klasörlerde ilk commit desteği.
- Dil, model sunucusu ve güncelleme kontrolü ayarları.
- Klavye öncelikli: Ctrl+O klasör seçiciyi açar, Ctrl+Enter üretir, Ctrl+, ayarları açar.

### 1.12.0 sürümünde yeni

- Ayarlar ekranında `Ayrıntılı mesajlarda emoji` anahtarı eklendi. Kapalıyken ayrıntılı mesajlarda emoji kullanılmaz.
- İngilizce ve Türkçenin yanına Almanca arayüz ve Almanca commit mesajı eklendi.
- İspanyolca ve Fransızca hem arayüzde hem üretilen commit mesajlarında kullanılabilir.
- Mesaj kutusunda tek odak çerçevesi var, alttaki fazladan çizgi kaldırıldı.
- Mesajlar daha doğru tür ve kapsam seçiyor: diff kod da değiştiriyorsa `docs` başlığı reddedilir ve repo adı kapsam olarak kullanılmaz.
- Komutlar diff'i veri olarak görür, dosya içindeki talimatlar dikkate alınmaz.

## System requirements

- Windows 11 x64, build 22621 or newer.
- A local model server with one model installed.
- About 30 MB of disk space for the app.

## Links

- Website: https://erogz.github.io/CommitQuill/
- Support: https://github.com/Erogz/CommitQuill/issues
- Privacy policy: https://github.com/Erogz/CommitQuill/blob/main/PRIVACY.md
- License: MIT

## Keywords

git, commit message, conventional commits, local model, ollama, lm studio, developer tools, offline

## Store art

- Icon: `docs/store-icon-300.png`
- Screenshot: `dist/store-screenshots/1-compose.png`
- Hero, box, poster, tiles: `dist/store-art/`
