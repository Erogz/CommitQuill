#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod git;
mod llm;
mod prompt;
mod settings;
mod update;
mod validate;

slint::include_modules!();

use prompt::Language;
use settings::CommitStyle;
use slint::{ComponentHandle, ModelRc, VecModel, Weak};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn main() -> anyhow::Result<()> {
    let ui = AppWindow::new()?;
    let settings = Rc::new(RefCell::new(settings::Settings::load()));
    let repo: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

    let initial = settings
        .borrow()
        .last_repo
        .as_deref()
        .and_then(|path| git::find_root(Path::new(path)));

    ui.set_model(settings.borrow().model.clone().into());
    ui.set_ui_language(settings.borrow().ui_language.clone().into());
    ui.set_commit_language(settings.borrow().language.clone().into());
    ui.set_provider_setting(settings.borrow().provider.clone().into());
    ui.set_app_version(concat!("v", env!("CARGO_PKG_VERSION")).into());
    let initial_style = settings.borrow().commit_style;
    ui.set_detailed_mode(initial_style == CommitStyle::Detailed);
    let (counter, over) = counter_for("", initial_style);
    ui.set_counter(counter.into());
    ui.set_counter_over(over);

    if let Some(root) = initial {
        *repo.borrow_mut() = Some(root.clone());
        let model = settings.borrow().model.clone();
        ui.set_first_run(false);
        ui.set_repo_name(repo_name(&root).into());
        refresh(ui.as_weak(), root, model);
    } else {
        ui.set_status("Choose a project folder to start.".into());
    }

    ui.on_choose_repo({
        let ui = ui.as_weak();
        let settings = settings.clone();
        let repo = repo.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let Some(folder) = rfd::FileDialog::new()
                .set_title("Choose a project folder")
                .pick_folder()
            else {
                return;
            };

            let Some(root) = git::find_root(&folder) else {
                set_status(&ui, "That folder is not inside a git repository.", true);
                return;
            };

            *repo.borrow_mut() = Some(root.clone());

            let model = {
                let mut settings = settings.borrow_mut();
                settings.last_repo = Some(root.to_string_lossy().into_owned());
                settings.save();
                settings.model.clone()
            };

            ui.set_first_run(false);
            ui.set_repo_name(repo_name(&root).into());
            ui.set_branch("".into());
            ui.set_changes(ModelRc::new(VecModel::from(Vec::<ChangeItem>::new())));
            ui.set_commits(ModelRc::new(VecModel::from(Vec::<CommitItem>::new())));
            set_status(&ui, "Loading...", false);
            refresh(ui.as_weak(), root, model);
        }
    });

    ui.on_generate({
        let ui = ui.as_weak();
        let settings = settings.clone();
        let repo = repo.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            if ui.get_busy() {
                return;
            }

            let Some(path) = repo.borrow().clone() else {
                set_status(&ui, "Choose a repository first.", true);
                return;
            };

            let (model, provider, language, style) = {
                let settings = settings.borrow();
                (
                    settings.model.clone(),
                    settings.provider.clone(),
                    language(&settings.language),
                    settings.commit_style,
                )
            };

            let (counter, over) = counter_for("", style);
            ui.set_message("".into());
            ui.set_counter(counter.into());
            ui.set_counter_over(over);
            ui.set_generating_stage("Reading changes".into());
            ui.set_generating_elapsed("0s".into());
            ui.set_generating_percent("0%".into());
            ui.set_generating_progress(0.12);
            ui.set_generating_step(0);
            ui.set_generating_done(false);
            ui.set_busy(true);
            set_status(&ui, "Generating...", false);

            let ui_weak = ui.as_weak();
            std::thread::spawn(move || {
                let stop_progress = Arc::new(AtomicBool::new(false));
                let timer_ui = ui_weak.clone();
                let timer_stop = stop_progress.clone();
                std::thread::spawn(move || {
                    let mut ticks = 0u32;
                    while !timer_stop.load(Ordering::Relaxed) {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        if timer_stop.load(Ordering::Relaxed) {
                            break;
                        }
                        ticks += 1;
                        let elapsed = format!("{}s", ticks / 10);
                        let ui = timer_ui.clone();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui.upgrade()
                                && !ui.get_generating_done()
                            {
                                ui.set_generating_elapsed(elapsed.into());
                            }
                        });
                    }
                });

                let progress_ui = ui_weak.clone();
                let result = generate_message(
                    &path,
                    &provider,
                    &model,
                    language,
                    style,
                    move |stage, value| {
                        let ui = progress_ui.clone();
                        let stage = stage.to_string();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui.upgrade() {
                                let step = if value < 0.3 {
                                    0
                                } else if value < 0.5 {
                                    1
                                } else if value < 0.9 {
                                    2
                                } else {
                                    3
                                };
                                ui.set_generating_stage(stage.into());
                                ui.set_generating_progress(value);
                                ui.set_generating_percent(
                                    format!("{}%", (value * 100.0).round() as i32).into(),
                                );
                                ui.set_generating_step(step);
                            }
                        });
                    },
                );
                stop_progress.store(true, Ordering::Relaxed);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = ui_weak.upgrade() else {
                        return;
                    };

                    match result {
                        Ok((message, warning)) => {
                            let (counter, over) = counter_for(&message, style);
                            ui.set_message(message.into());
                            ui.set_counter(counter.into());
                            ui.set_counter_over(over);
                            ui.set_generating_done(true);
                            ui.set_generating_progress(1.0);
                            ui.set_generating_percent("100%".into());
                            ui.set_generating_step(3);
                            ui.set_generating_elapsed("".into());
                            ui.set_generating_stage("Message ready".into());
                            match warning {
                                Some(warning) => set_status(&ui, &warning, true),
                                None => set_status(&ui, "Ready", false),
                            }

                            let ui_weak = ui.as_weak();
                            slint::Timer::single_shot(
                                std::time::Duration::from_millis(1100),
                                move || {
                                    if let Some(ui) = ui_weak.upgrade() {
                                        ui.set_busy(false);
                                    }
                                },
                            );
                        }
                        Err(error) => {
                            ui.set_busy(false);
                            if error.contains("not running") {
                                ui.set_model_status("offline".into());
                            } else if error.contains("not installed") {
                                ui.set_model_status("missing".into());
                            }
                            set_status(&ui, &error, true);
                        }
                    }
                });
            });
        }
    });

    ui.on_copy_message({
        let ui = ui.as_weak();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let message = ui.get_message().to_string();
            if message.trim().is_empty() {
                set_status(&ui, "Nothing to copy.", true);
                return;
            }

            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(message)) {
                Ok(()) => set_status(&ui, "Copied to clipboard.", false),
                Err(_) => set_status(&ui, "Could not access the clipboard.", true),
            }
        }
    });

    ui.on_message_edited({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let style = settings.borrow().commit_style;
            let message = ui.get_message();
            let (counter, over) = counter_for(&message, style);
            ui.set_counter(counter.into());
            ui.set_counter_over(over);

            match limit_issue(&message, style) {
                Some(issue) => set_status(&ui, &issue, true),
                None => set_status(&ui, "Ready", false),
            }
        }
    });

    ui.on_commit_style_changed({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move |detailed| {
            let style = if detailed {
                CommitStyle::Detailed
            } else {
                CommitStyle::FiftySeventy
            };

            {
                let mut settings = settings.borrow_mut();
                settings.commit_style = style;
                settings.save();
            }

            if let Some(ui) = ui.upgrade() {
                ui.set_detailed_mode(detailed);
                let (counter, over) = counter_for(&ui.get_message(), style);
                ui.set_counter(counter.into());
                ui.set_counter_over(over);
            }
        }
    });

    ui.on_commit_language_changed({
        let settings = settings.clone();

        move |language| {
            let mut settings = settings.borrow_mut();
            settings.language = language.to_string();
            settings.save();
        }
    });

    ui.on_refresh_models({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let (configured, current) = {
                let settings = settings.borrow();
                (settings.provider.clone(), settings.model.clone())
            };
            ui.set_models_loading(true);
            let ui_weak = ui.as_weak();

            std::thread::spawn(move || {
                let result = resolve_models(&configured, &current).map(|(provider, models)| {
                    let model = if models.contains(&current) {
                        current.clone()
                    } else {
                        models.first().cloned().unwrap_or_default()
                    };
                    (provider, models, model)
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = ui_weak.upgrade() else {
                        return;
                    };

                    ui.set_models_loading(false);

                    match result {
                        Ok((provider, models, model)) => {
                            let status = if models.is_empty() { "empty" } else { "online" };
                            ui.set_provider_id(provider.id().into());
                            ui.set_provider_label(provider.label().into());
                            ui.set_model(model.into());
                            ui.set_model_count(models.len() as i32);
                            ui.set_model_list(ModelRc::new(VecModel::from(
                                models
                                    .into_iter()
                                    .map(slint::SharedString::from)
                                    .collect::<Vec<_>>(),
                            )));
                            ui.set_model_status(status.into());
                            ui.set_models_error("".into());
                        }
                        Err(error) => {
                            ui.set_model_count(0);
                            ui.set_model_list(ModelRc::new(VecModel::from(
                                Vec::<slint::SharedString>::new(),
                            )));
                            ui.set_model_status("offline".into());
                            ui.set_models_error(error.clone().into());
                            match llm::Provider::from_id(&configured) {
                                Some(provider) => {
                                    ui.set_provider_id(provider.id().into());
                                    ui.set_provider_label(provider.label().into());
                                }
                                None => {
                                    ui.set_provider_id("".into());
                                    ui.set_provider_label("".into());
                                }
                            }
                            set_status(&ui, &error, true);
                        }
                    }
                });
            });
        }
    });

    ui.on_open_provider_download({
        move |provider| {
            if let Some(provider) = llm::Provider::from_id(&provider) {
                open_url(provider.download_url());
            }
        }
    });

    ui.on_open_update({
        let ui = ui.as_weak();

        move || {
            if let Some(ui) = ui.upgrade() {
                let url = ui.get_update_url().to_string();
                if !url.is_empty() {
                    open_url(&url);
                }
            }
        }
    });

    ui.on_provider_changed({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move |provider| {
            let provider = provider.to_string();
            {
                let mut settings = settings.borrow_mut();
                settings.provider = provider.clone();
                settings.save();
            }

            if let Some(ui) = ui.upgrade() {
                ui.set_provider_setting(provider.into());
                ui.set_models_error("".into());
                ui.invoke_refresh_models();
            }
        }
    });

    ui.on_copy_ollama_command({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move || {
            let command = format!("ollama pull {}", settings.borrow().model);
            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(command)) {
                Ok(()) => {
                    if let Some(ui) = ui.upgrade() {
                        set_status(&ui, "Pull command copied.", false);
                    }
                }
                Err(_) => {
                    if let Some(ui) = ui.upgrade() {
                        set_status(&ui, "Could not access the clipboard.", true);
                    }
                }
            }
        }
    });

    ui.on_choose_model({
        let ui = ui.as_weak();
        let settings = settings.clone();

        move |model| {
            let model = model.to_string();
            {
                let mut settings = settings.borrow_mut();
                settings.model = model.clone();
                settings.save();
            }

            if let Some(ui) = ui.upgrade() {
                ui.set_model(model.into());
                ui.set_model_status("online".into());
                set_status(&ui, "Ready", false);
            }
        }
    });

    ui.on_refresh({
        let ui = ui.as_weak();
        let settings = settings.clone();
        let repo = repo.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let Some(path) = repo.borrow().clone() else {
                if ui.get_first_run() {
                    set_status(&ui, "Choose a project folder to start.", false);
                } else {
                    set_status(&ui, "Choose a repository first.", true);
                }
                return;
            };

            let model = settings.borrow().model.clone();
            set_status(&ui, "Refreshing...", false);
            refresh(ui.as_weak(), path, model);
        }
    });

    let tray = TrayIcon::new()?;
    tray.set_ui_language(settings.borrow().ui_language.clone().into());
    ui.on_ui_language_changed({
        let settings = settings.clone();
        let tray = tray.as_weak();

        move |language| {
            let mut settings = settings.borrow_mut();
            settings.ui_language = language.to_string();
            settings.save();
            if let Some(tray) = tray.upgrade() {
                tray.set_ui_language(language.clone());
            }
        }
    });
    tray.on_open_window({
        let ui = ui.as_weak();
        move || {
            if let Some(ui) = ui.upgrade() {
                let _ = ui.show();
                ui.invoke_refresh();
            }
        }
    });
    tray.on_exit_app(|| {
        let _ = slint::quit_event_loop();
    });

    let center = ui.get_first_run() || std::env::args().any(|arg| arg == "--center");
    ui.show()?;
    slint::Timer::single_shot(std::time::Duration::from_millis(220), move || {
        configure_window();
        if center {
            center_window();
        }
        focus_window();
    });
    ui.invoke_refresh_models();
    spawn_hotkey(ui.as_weak());

    if !is_packaged() {
        let ui_weak = ui.as_weak();
        std::thread::spawn(move || {
            if let Some(update) = update::check(env!("CARGO_PKG_VERSION")) {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_weak.upgrade() {
                        ui.set_update_version(update.version.into());
                        ui.set_update_url(update.url.into());
                    }
                });
            }
        });
    }

    slint::run_event_loop()?;
    Ok(())
}

fn is_packaged() -> bool {
    std::env::current_exe()
        .map(|path| path.to_string_lossy().contains("\\WindowsApps\\"))
        .unwrap_or(false)
}

#[cfg(windows)]
fn spawn_hotkey(ui: Weak<AppWindow>) {
    std::thread::spawn(move || unsafe {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, TranslateMessage, MSG, WM_HOTKEY,
        };

        let hwnd: HWND = std::ptr::null_mut();
        if RegisterHotKey(hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x47) == 0 {
            let _ = slint::invoke_from_event_loop({
                let ui = ui.clone();
                move || {
                    if let Some(ui) = ui.upgrade() {
                        set_status(&ui, "Ctrl+Alt+G is already used by another app.", true);
                    }
                }
            });
            return;
        }

        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, hwnd, 0, 0) > 0 {
            if message.message == WM_HOTKEY {
                let ui = ui.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui.upgrade() {
                        if ui.window().is_visible() {
                            let _ = ui.hide();
                        } else {
                            let _ = ui.show();
                            ui.invoke_refresh();
                        }
                    }
                });
            }

            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    });
}

#[cfg(target_os = "linux")]
fn spawn_hotkey(ui: Weak<AppWindow>) {
    if std::env::var("XDG_SESSION_TYPE")
        .map(|value| value.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
    {
        spawn_wayland_hotkey(ui);
    } else {
        spawn_x11_hotkey(ui);
    }
}

#[cfg(target_os = "linux")]
fn report_hotkey_failure(ui: &Weak<AppWindow>, message: String) {
    eprintln!("hotkey: {message}");
    let ui = ui.clone();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = ui.upgrade() {
            set_status(
                &ui,
                "Global shortcut unavailable. Start CommitQuill from the app menu.",
                true,
            );
        }
    });
}

#[cfg(target_os = "linux")]
fn spawn_wayland_hotkey(ui: Weak<AppWindow>) {
    use ashpd::desktop::CreateSessionOptions;
    use ashpd::desktop::global_shortcuts::{
        BindShortcutsOptions, GlobalShortcuts, NewShortcut,
    };
    use futures_lite::{StreamExt, future::block_on};

    std::thread::spawn(move || {
        block_on(async move {
            let proxy = match GlobalShortcuts::new().await {
                Ok(proxy) => proxy,
                Err(error) => {
                    report_hotkey_failure(&ui, format!("global shortcuts portal unavailable: {error}"));
                    return;
                }
            };
            let session = match proxy.create_session(CreateSessionOptions::default()).await {
                Ok(session) => session,
                Err(error) => {
                    report_hotkey_failure(&ui, format!("portal session failed: {error}"));
                    return;
                }
            };
            let shortcut = NewShortcut::new("toggle", "Show or hide CommitQuill")
                .preferred_trigger("CTRL+ALT+g");
            let request = match proxy
                .bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default())
                .await
            {
                Ok(request) => request,
                Err(error) => {
                    report_hotkey_failure(&ui, format!("portal bind failed: {error}"));
                    return;
                }
            };
            if let Err(error) = request.response() {
                report_hotkey_failure(&ui, format!("portal shortcut request not granted: {error}"));
                return;
            }
            let mut activated = match proxy.receive_activated().await {
                Ok(activated) => activated,
                Err(error) => {
                    report_hotkey_failure(&ui, format!("portal activation stream failed: {error}"));
                    return;
                }
            };
            while let Some(event) = activated.next().await {
                if event.shortcut_id() != "toggle" {
                    continue;
                }
                let ui = ui.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui.upgrade() {
                        if ui.window().is_visible() {
                            let _ = ui.hide();
                        } else {
                            let _ = ui.show();
                            ui.invoke_refresh();
                        }
                    }
                });
            }
        });
    });
}

#[cfg(target_os = "linux")]
fn spawn_x11_hotkey(ui: Weak<AppWindow>) {
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

    // The manager must be created on the main thread before the event loop on X11.
    let Ok(manager) = GlobalHotKeyManager::new() else {
        return;
    };
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyG);
    if manager.register(hotkey).is_err() {
        let _ = slint::invoke_from_event_loop({
            let ui = ui.clone();
            move || {
                if let Some(ui) = ui.upgrade() {
                    set_status(&ui, "Ctrl+Alt+G is already used by another app.", true);
                }
            }
        });
        return;
    }

    // Keep the manager alive for the whole process.
    Box::leak(Box::new(manager));

    std::thread::spawn(move || {
        let receiver = GlobalHotKeyEvent::receiver();
        while let Ok(event) = receiver.recv() {
            if event.state != HotKeyState::Pressed || event.id != hotkey.id() {
                continue;
            }

            let ui = ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui.upgrade() {
                    if ui.window().is_visible() {
                        let _ = ui.hide();
                    } else {
                        let _ = ui.show();
                        ui.invoke_refresh();
                    }
                }
            });
        }
    });
}

fn set_status(ui: &AppWindow, message: &str, is_error: bool) {
    ui.set_status(message.into());
    ui.set_status_error(is_error);
}

fn refresh(ui: Weak<AppWindow>, path: PathBuf, model: String) {
    std::thread::spawn(move || {
        let result: Result<_, String> = (|| {
            let snapshot = git::snapshot(&path)?;
            let changes = git::changes(&snapshot.repo);
            let commits = git::recent_commits(&snapshot.repo, 5);
            Ok((snapshot, changes, commits))
        })();

        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            match result {
                Ok((snapshot, changes, commits)) => {
                    let change_total = changes.len();
                    let commit_total = commits.len();

                    ui.set_branch(
                        if snapshot.branch == "unknown" {
                            "no commits".into()
                        } else {
                            snapshot.branch.as_str().into()
                        },
                    );
                    ui.set_model(model.into());
                    ui.set_change_total(change_total as i32);
                    ui.set_commit_total(commit_total as i32);
                    ui.set_changes_label(label("CHANGES", change_total).into());
                    ui.set_commits_label(label("RECENT COMMITS", commit_total).into());
                    ui.set_changes(model_from_changes(changes));
                    ui.set_commits(model_from_commits(commits));
                    set_status(
                        &ui,
                        if snapshot.files == 0 {
                            if snapshot.branch == "no git" {
                                "No files in this folder."
                            } else if change_total == 0 {
                                "No changes in this repository."
                            } else {
                                "No tracked changes to generate from."
                            }
                        } else {
                            "Ready"
                        },
                        false,
                    );
                }
                Err(error) => set_status(&ui, &error, true),
            }
        });
    });
}

fn model_from_changes(changes: Vec<git::Change>) -> ModelRc<ChangeItem> {
    ModelRc::new(VecModel::from(
        changes
            .into_iter()
            .map(|change| ChangeItem {
                name: change.name.into(),
                status: change.status.to_string().into(),
            })
            .collect::<Vec<_>>(),
    ))
}

fn model_from_commits(commits: Vec<git::Commit>) -> ModelRc<CommitItem> {
    ModelRc::new(VecModel::from(
        commits
            .into_iter()
            .map(|commit| CommitItem {
                hash: commit.hash.into(),
                subject: commit.subject.into(),
                when: commit.when.into(),
            })
            .collect::<Vec<_>>(),
    ))
}

fn label(name: &str, count: usize) -> String {
    format!("{name} · {count}")
}

fn resolve_models(
    configured: &str,
    selected: &str,
) -> Result<(llm::Provider, Vec<String>), String> {
    match llm::Provider::from_id(configured) {
        Some(provider) => llm::models(provider)
            .map(|models| (provider, models))
            .map_err(|error| error.to_string()),
        None => llm::detect(selected)
            .ok_or_else(|| "No local model server is running.".to_string()),
    }
}

fn generate_message(
    path: &Path,
    provider: &str,
    model: &str,
    language: Language,
    style: CommitStyle,
    progress: impl Fn(&str, f32),
) -> Result<(String, Option<String>), String> {
    progress("Reading changes", 0.15);
    let snapshot = git::snapshot(path)?;
    if snapshot.text.trim().is_empty() {
        return Err("No tracked changes found. Stage files or edit tracked files first.".to_string());
    }

    progress("Preparing prompt", 0.35);
    let (provider, model) = {
        let (provider, models) = resolve_models(provider, model)?;
        let model = if models.contains(&model.to_string()) {
            model.to_string()
        } else {
            models
                .first()
                .cloned()
                .ok_or_else(|| format!("{} has no models loaded.", provider.label()))?
        };
        (provider, model)
    };
    let subjects = git::recent_commits(&snapshot.repo, 10)
        .into_iter()
        .map(|commit| commit.subject)
        .collect::<Vec<_>>();
    let mut user_prompt = prompt::user_prompt(&snapshot, &subjects, language);
    let system_prompt = prompt::system_prompt(style);
    let mut attempt = 0;

    loop {
        progress(
            if attempt == 0 {
                "Contacting local model"
            } else {
                "Retrying message"
            },
            if attempt == 0 { 0.55 } else { 0.92 },
        );
        let raw = llm::complete(provider, &model, &system_prompt, &user_prompt)
            .map_err(|error| error.to_string())?;

        let raw = if language == Language::Turkish {
            progress("Translating message", 0.82);
            llm::complete(
                provider,
                &model,
                &prompt::translation_system_prompt(style),
                &raw,
            )
            .map_err(|error| error.to_string())?
        } else {
            raw
        };

        progress("Validating message", 0.92);
        match validate::validate(&raw, style) {
            Ok(message) => {
                let message = if style == CommitStyle::Detailed {
                    validate::ensure_detailed_emoji(message)
                } else {
                    message
                };
                progress("Ready", 1.0);
                return Ok((message, None));
            }
            Err(error) if attempt == 0 => {
                attempt = 1;
                user_prompt.push_str(&format!(
                    "\n\nYour previous reply was rejected: {error}\nReturn only a corrected commit message that follows every rule."
                ));
            }
            Err(error) => return Ok((raw.trim().to_string(), Some(error))),
        }
    }
}

fn repo_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repository")
        .to_string()
}

fn language(value: &str) -> Language {
    match value.to_lowercase().as_str() {
        "en" | "english" => Language::English,
        "tr" | "turkish" => Language::Turkish,
        _ => Language::Auto,
    }
}

fn limit_issue(text: &str, style: CommitStyle) -> Option<String> {
    if style != CommitStyle::FiftySeventy {
        return None;
    }

    let subject = text.lines().next().unwrap_or("");
    let subject_length = subject.chars().count();
    if subject_length > 50 {
        let over = subject_length - 50;
        return Some(format!(
            "Subject exceeds the 50 character limit by {over} {}.",
            if over == 1 { "character" } else { "characters" }
        ));
    }

    for (index, line) in text.lines().skip(1).enumerate() {
        let length = line.chars().count();
        if length > 72 {
            let over = length - 72;
            return Some(format!(
                "Body line {} exceeds the 72 character limit by {over} {}.",
                index + 1,
                if over == 1 { "character" } else { "characters" }
            ));
        }
    }

    None
}

fn counter_for(text: &str, style: CommitStyle) -> (String, bool) {
    match style {
        CommitStyle::FiftySeventy => {
            let count = text.lines().next().unwrap_or("").chars().count();
            (format!("{count}/50"), count > 50)
        }
        CommitStyle::Detailed => (format!("{} chars", text.chars().count()), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_tracks_the_50_character_subject() {
        assert_eq!(counter_for("feat: add x", CommitStyle::FiftySeventy), ("11/50".into(), false));
        assert_eq!(
            counter_for(&"a".repeat(51), CommitStyle::FiftySeventy),
            ("51/50".into(), true)
        );
    }

    #[test]
    fn detailed_counter_has_no_limit() {
        assert_eq!(
            counter_for("line one\nline two", CommitStyle::Detailed),
            ("17 chars".into(), false)
        );
    }

    #[test]
    fn reports_the_subject_limit() {
        let issue = limit_issue(&"a".repeat(51), CommitStyle::FiftySeventy).expect("limit issue");
        assert!(issue.contains("by 1 character"));
        assert_eq!(limit_issue(&"a".repeat(1000), CommitStyle::Detailed), None);
    }

    #[test]
    fn reports_the_body_limit() {
        let issue = limit_issue(
            &format!("feat: add x\n\n{}", "a".repeat(75)),
            CommitStyle::FiftySeventy,
        )
        .expect("limit issue");
        assert!(issue.contains("Body line 2"));
        assert!(issue.contains("by 3 characters"));
    }
}

#[cfg(windows)]
fn app_window() -> windows_sys::Win32::Foundation::HWND {
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    };

    static FOUND: AtomicIsize = AtomicIsize::new(0);

    unsafe extern "system" fn callback(hwnd: HWND, _: LPARAM) -> BOOL {
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }

        let pid_matches = pid == unsafe { GetCurrentProcessId() };
        let visible = unsafe { IsWindowVisible(hwnd) } != 0;
        let has_title = unsafe { GetWindowTextLengthW(hwnd) } > 0;

        if pid_matches && visible && has_title {
            FOUND.store(hwnd as isize, Ordering::SeqCst);
            return 0;
        }

        1
    }

    unsafe {
        FOUND.store(0, Ordering::SeqCst);
        EnumWindows(Some(callback), 0);
        FOUND.load(Ordering::SeqCst) as HWND
    }
}

#[cfg(windows)]
fn configure_window() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows_sys::Win32::UI::Shell::ExtractIconExW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{HICON, ICON_BIG, ICON_SMALL, SendMessageW, WM_SETICON};

    let hwnd = app_window();
    if hwnd.is_null() {
        return;
    }

    unsafe {
        let dark: i32 = 1;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        let corner: i32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        let border: u32 = 0x002b2b2b;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }

    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let wide: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut large: HICON = std::ptr::null_mut();
    let mut small: HICON = std::ptr::null_mut();

    unsafe {
        if ExtractIconExW(wide.as_ptr(), 0, &mut large, &mut small, 1) > 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, large as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize);
        }
    }
}

#[cfg(not(windows))]
fn configure_window() {}

fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(windows)]
fn center_window() {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowRect, HWND_TOP, SM_CXSCREEN, SM_CYSCREEN, SWP_NOSIZE, SetWindowPos,
    };

    let hwnd = app_window();
    if hwnd.is_null() {
        return;
    }

    unsafe {
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return;
        }

        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if width <= 0 || height <= 0 {
            return;
        }

        let x = (GetSystemMetrics(SM_CXSCREEN) - width) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - height) / 2;
        SetWindowPos(hwnd, HWND_TOP, x.max(0), y.max(0), 0, 0, SWP_NOSIZE);
    }
}

#[cfg(not(windows))]
fn center_window() {}

#[cfg(windows)]
fn focus_window() {
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
    };

    let hwnd = app_window();
    if hwnd.is_null() {
        return;
    }

    unsafe {
        let foreground = GetForegroundWindow();
        let foreground_thread = if foreground.is_null() {
            0
        } else {
            GetWindowThreadProcessId(foreground, std::ptr::null_mut())
        };
        let current_thread = GetCurrentThreadId();
        let attached = foreground_thread != 0 && foreground_thread != current_thread;

        if attached {
            AttachThreadInput(foreground_thread, current_thread, 1);
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        if attached {
            AttachThreadInput(foreground_thread, current_thread, 0);
        }
    }
}

#[cfg(not(windows))]
fn focus_window() {}

