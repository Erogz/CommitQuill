#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod git;
mod i18n;
mod llm;
mod prompt;
mod settings;
mod text;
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
use text::Lang;

fn main() -> anyhow::Result<()> {
    #[cfg(windows)]
    if single_instance_claim() {
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    let instance = single_instance_listener();

    let ui = AppWindow::new()?;
    let settings = Rc::new(RefCell::new(settings::Settings::load()));
    let repo: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
    let watch: WatchHandle = Rc::new(RefCell::new(None));

    let initial = settings
        .borrow()
        .last_repo
        .as_deref()
        .and_then(|path| git::find_root(Path::new(path)));

    ui.set_model(settings.borrow().model.clone().into());
    ui.set_ui_language(settings.borrow().ui_language.clone().into());
    ui.set_commit_language(settings.borrow().language.clone().into());
    ui.set_provider_setting(settings.borrow().provider.clone().into());
    ui.set_check_updates(settings.borrow().check_updates);
    ui.set_emoji(settings.borrow().emoji);
    ui.set_app_version(concat!("v", env!("CARGO_PKG_VERSION")).into());

    // Ask for the system motion preference off the startup path. Nothing animates
    // before the user interacts, so a late answer is safe.
    let motion_ui = ui.as_weak();
    std::thread::spawn(move || {
        if motion_enabled() {
            return;
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = motion_ui.upgrade() {
                ui.set_motion(false);
            }
        });
    });
    let initial_style = settings.borrow().commit_style;
    ui.set_detailed_mode(initial_style == CommitStyle::Detailed);
    let (counter, over) = counter_for("", initial_style, lang(&ui));
    ui.set_counter(counter.into());
    ui.set_counter_over(over);

    if let Some(root) = initial {
        *repo.borrow_mut() = Some(root.clone());
        let model = settings.borrow().model.clone();
        ui.set_first_run(false);
        ui.set_repo_name(repo_name(&root).into());
        refresh(ui.as_weak(), root, model);
    } else {
        ui.set_status(say(&ui, "Choose a project folder to start.", "Başlamak için proje klasörü seç.").into());
    }
    watch_repo(ui.as_weak(), repo.clone(), watch.clone());

    ui.on_choose_repo({
        let ui = ui.as_weak();
        let settings = settings.clone();
        let repo = repo.clone();
        let watch = watch.clone();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            let Some(folder) = rfd::FileDialog::new()
                .set_title(say(&ui, "Choose a project folder", "Proje klasörü seç"))
                .pick_folder()
            else {
                return;
            };

            let Some(root) = git::find_root(&folder) else {
                set_status(
                    &ui,
                    say(
                        &ui,
                        "That folder is not inside a git repository.",
                        "Bu klasör bir git deposunun içinde değil.",
                    ),
                    true,
                );
                return;
            };

            *repo.borrow_mut() = Some(root.clone());
            watch_repo(ui.as_weak(), repo.clone(), watch.clone());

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
            set_status(&ui, say(&ui, "Loading...", "Yükleniyor..."), false);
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
                set_status(
                    &ui,
                    say(
                        &ui,
                        "Choose a project folder first.",
                        "Önce bir proje klasörü seç.",
                    ),
                    true,
                );
                return;
            };

            let (model, provider, language, style, emoji) = {
                let settings = settings.borrow();
                (
                    settings.model.clone(),
                    settings.provider.clone(),
                    language(&settings.language),
                    settings.commit_style,
                    settings.emoji,
                )
            };

            let conversation_lang = lang(&ui);
            let (counter, over) = counter_for("", style, conversation_lang);
            ui.set_message("".into());
            ui.set_counter(counter.into());
            ui.set_counter_over(over);
            ui.set_generating_stage(
                say(&ui, "Reading changes", "Değişiklikler okunuyor").into(),
            );
            ui.set_generating_elapsed("0s".into());
            ui.set_generating_percent("0%".into());
            ui.set_generating_progress(0.12);
            ui.set_generating_step(0);
            ui.set_generating_done(false);
            ui.set_busy(true);
            set_status(&ui, say(&ui, "Generating...", "Üretiliyor..."), false);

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
                    emoji,
                    conversation_lang,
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
                            let (counter, over) = counter_for(&message, style, lang(&ui));
                            ui.set_message(message.into());
                            ui.set_counter(counter.into());
                            ui.set_counter_over(over);
                            ui.set_generating_done(true);
                            ui.set_generating_progress(1.0);
                            ui.set_generating_percent("100%".into());
                            ui.set_generating_step(3);
                            ui.set_generating_elapsed("".into());
                            ui.set_generating_stage(
                                say(&ui, "Message ready", "Mesaj hazır").into(),
                            );
                            match warning {
                                Some(warning) => set_status(&ui, &warning, true),
                                None => set_status(&ui, say(&ui, "Ready", "Hazır"), false),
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
                            if let Some(status) = error.model_status {
                                ui.set_model_status(status.into());
                            }
                            set_status(&ui, &error.message, true);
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
                set_status(&ui, say(&ui, "Nothing to copy.", "Kopyalanacak bir şey yok."), true);
                return;
            }

            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(message)) {
                Ok(()) => set_status(
                    &ui,
                    say(&ui, "Copied to clipboard.", "Panoya kopyalandı."),
                    false,
                ),
                Err(_) => set_status(
                    &ui,
                    say(
                        &ui,
                        "Could not copy. Select the message and press Ctrl+C.",
                        "Kopyalanamadı. Mesajı seç ve Ctrl+C'ye bas.",
                    ),
                    true,
                ),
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
            let (counter, over) = counter_for(&message, style, lang(&ui));
            ui.set_counter(counter.into());
            ui.set_counter_over(over);

            match limit_issue(&message, style, lang(&ui)) {
                Some(issue) => set_status(&ui, &issue, true),
                None => set_status(&ui, say(&ui, "Ready", "Hazır"), false),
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
                let (counter, over) = counter_for(&ui.get_message(), style, lang(&ui));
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

            let conversation_lang = lang(&ui);
            let (configured, current) = {
                let settings = settings.borrow();
                (settings.provider.clone(), settings.model.clone())
            };
            ui.set_models_loading(true);
            let ui_weak = ui.as_weak();

            std::thread::spawn(move || {
                let result = resolve_models(conversation_lang, &configured, &current).map(
                    |(provider, models)| {
                        let model = if models.contains(&current) {
                            current.clone()
                        } else {
                            models.first().cloned().unwrap_or_default()
                        };
                        (provider, models, model)
                    },
                );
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
                            ui.set_can_start(false);
                            ui.set_models_error("".into());
                        }
                        Err(error) => {
                            ui.set_model_count(0);
                            ui.set_model_list(ModelRc::new(VecModel::from(
                                Vec::<slint::SharedString>::new(),
                            )));
                            ui.set_model_status("offline".into());
                            let error = match llm::Provider::from_id(&configured) {
                                Some(provider) => {
                                    ui.set_provider_id(provider.id().into());
                                    ui.set_provider_label(provider.label().into());
                                    ui.set_can_start(llm::can_start(provider));
                                    error
                                }
                                // Nothing answered, but Ollama is installed: it is
                                // the one server we can start for the user.
                                None if llm::can_start(llm::Provider::Ollama) => {
                                    ui.set_provider_id("ollama".into());
                                    ui.set_provider_label("Ollama".into());
                                    ui.set_can_start(true);
                                    text::llm(
                                        conversation_lang,
                                        &llm::LlmError::Unavailable(llm::Provider::Ollama),
                                    )
                                }
                                None => {
                                    ui.set_provider_id("".into());
                                    ui.set_provider_label("".into());
                                    ui.set_can_start(false);
                                    error
                                }
                            };
                            ui.set_models_error(error.clone().into());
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

    ui.on_start_server({
        let ui = ui.as_weak();

        move || {
            let Some(ui) = ui.upgrade() else {
                return;
            };

            if !llm::start(llm::Provider::Ollama) {
                set_status(
                    &ui,
                    say(&ui, "Could not start Ollama.", "Ollama başlatılamadı."),
                    true,
                );
                return;
            }

            set_status(
                &ui,
                say(&ui, "Starting Ollama...", "Ollama başlatılıyor..."),
                false,
            );

            // The server needs a moment to bind its port. A bounded wait keeps the
            // UI thread free and needs no timer.
            let ui = ui.as_weak();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    if llm::models(llm::Provider::Ollama).is_ok() {
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui.upgrade() {
                                ui.invoke_refresh_models();
                            }
                        });
                        return;
                    }
                }
            });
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

    ui.on_updates_changed({
        let settings = settings.clone();

        move |enabled| {
            let mut settings = settings.borrow_mut();
            settings.check_updates = enabled;
            settings.save();
        }
    });

    ui.on_emoji_changed({
        let settings = settings.clone();

        move |enabled| {
            let mut settings = settings.borrow_mut();
            settings.emoji = enabled;
            settings.save();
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
                        set_status(
                            &ui,
                            say(
                                &ui,
                                "Pull command copied.",
                                "İndirme komutu kopyalandı.",
                            ),
                            false,
                        );
                    }
                }
                Err(_) => {
                    if let Some(ui) = ui.upgrade() {
                        set_status(
                            &ui,
                            say(
                                &ui,
                                "Could not copy. Select the message and press Ctrl+C.",
                                "Kopyalanamadı. Mesajı seç ve Ctrl+C'ye bas.",
                            ),
                            true,
                        );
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
                set_status(&ui, say(&ui, "Ready", "Hazır"), false);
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
                    set_status(
                        &ui,
                        say(
                            &ui,
                            "Choose a project folder to start.",
                            "Başlamak için proje klasörü seç.",
                        ),
                        false,
                    );
                } else {
                    set_status(
                        &ui,
                        say(
                            &ui,
                            "Choose a project folder first.",
                            "Önce bir proje klasörü seç.",
                        ),
                        true,
                    );
                }
                return;
            };

            let model = settings.borrow().model.clone();
            set_status(&ui, say(&ui, "Refreshing...", "Yenileniyor..."), false);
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

    #[cfg(target_os = "linux")]
    if let Some(listener) = instance {
        listen_for_second_launch(listener, ui.as_weak());
    }

    if settings.borrow().check_updates && !is_packaged() {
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

// A second launch connects to this socket and exits. The running instance shows itself.
#[cfg(target_os = "linux")]
fn single_instance_listener() -> Option<std::os::unix::net::UnixListener> {
    use std::os::unix::net::{UnixListener, UnixStream};

    let dir = dirs::runtime_dir().or_else(dirs::cache_dir)?;
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("commitquill.sock");

    if let Ok(listener) = UnixListener::bind(&path) {
        return Some(listener);
    }
    if UnixStream::connect(&path).is_ok() {
        std::process::exit(0);
    }
    // A crash leaves the file behind. Replace it once nobody answers on it.
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path).ok()
}

#[cfg(target_os = "linux")]
fn listen_for_second_launch(listener: std::os::unix::net::UnixListener, ui: Weak<AppWindow>) {
    std::thread::spawn(move || {
        for _ in listener.incoming() {
            let ui = ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui.upgrade() {
                    // Wayland needs an xdg-activation token to take focus, so a window that is
                    // already visible can stay behind. It comes up from the tray every time.
                    let _ = ui.show();
                    ui.invoke_refresh();
                }
            });
        }
    });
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
                        set_status(
                            &ui,
                            say(
                                &ui,
                                "Ctrl+Alt+G is taken by another app. Open the panel from the app menu or tray.",
                                "Ctrl+Alt+G başka bir uygulamada. Paneli uygulama menüsünden veya tepsi simgesinden aç.",
                            ),
                            true,
                        );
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
                say(
                    &ui,
                    "Global shortcut unavailable. Start CommitQuill from the app menu.",
                    "Global kısayol kullanılamıyor. CommitQuill'i uygulama menüsünden başlat.",
                ),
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
                    set_status(
                        &ui,
                        say(
                            &ui,
                            "Ctrl+Alt+G is taken by another app. Open the panel from the app menu or tray.",
                            "Ctrl+Alt+G başka bir uygulamada. Paneli uygulama menüsünden veya tepsi simgesinden aç.",
                        ),
                        true,
                    );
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

fn lang(ui: &AppWindow) -> Lang {
    Lang::from_setting(&ui.get_ui_language())
}

#[cfg(windows)]
fn motion_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };

    let mut animations: i32 = 1;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut animations as *mut i32 as *mut core::ffi::c_void,
            0,
        )
    };
    ok == 0 || animations != 0
}

#[cfg(target_os = "linux")]
fn motion_enabled() -> bool {
    use ashpd::desktop::settings::{ReducedMotion, Settings};
    use futures_lite::future::block_on;

    block_on(async {
        let Ok(portal) = Settings::new().await else {
            return true;
        };
        match portal
            .read::<ReducedMotion>("org.freedesktop.appearance", "reduced-motion")
            .await
        {
            Ok(ReducedMotion::ReducedMotion) => false,
            Ok(_) => true,
            Err(_) => true,
        }
    })
}

fn say(ui: &AppWindow, en: &'static str, tr: &'static str) -> &'static str {
    text::pick(lang(ui), en, tr)
}

type WatchHandle = Rc<RefCell<Option<notify::RecommendedWatcher>>>;
static WATCH_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

// Watches the repo folder and refreshes the panel after files settle. A hidden
// window skips the refresh; the next show refreshes anyway.
fn watch_repo(ui: Weak<AppWindow>, repo: Rc<RefCell<Option<PathBuf>>>, handle: WatchHandle) {
    use notify::{RecursiveMode, Watcher};
    use std::sync::atomic::Ordering;

    *handle.borrow_mut() = None;
    let generation = WATCH_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let Some(root) = repo.borrow().clone() else {
        return;
    };

    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let watched_root = root.clone();
    let Ok(mut watcher) =
        notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
            let Ok(event) = result else {
                return;
            };
            if matches!(event.kind, notify::EventKind::Access(_)) {
                return;
            }
            if event
                .paths
                .iter()
                .any(|path| meaningful_change(path, &watched_root))
            {
                let _ = tx.send(());
            }
        })
    else {
        return;
    };

    if watcher.watch(&root, RecursiveMode::Recursive).is_err() {
        return;
    }
    *handle.borrow_mut() = Some(watcher);

    let ui = ui.clone();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            // Editors and git write many events for one save. Wait for the burst to end,
            // but do not starve a repo that gets written to non-stop.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while std::time::Instant::now() < deadline
                && rx
                    .recv_timeout(std::time::Duration::from_millis(400))
                    .is_ok()
            {}
            let path = root.clone();
            let ui = ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if WATCH_GENERATION.load(Ordering::SeqCst) != generation {
                    return;
                }
                let Some(app) = ui.upgrade() else {
                    return;
                };
                if !app.window().is_visible() {
                    return;
                }
                let model = app.get_model().to_string();
                refresh(app.as_weak(), path, model);
            });
        }
    });
}

fn meaningful_change(path: &Path, root: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return true;
    };
    let mut parts = relative.components();
    let inside_git_dir = parts.next().is_some_and(|part| match part {
        std::path::Component::Normal(name) => name == ".git",
        _ => false,
    });
    if inside_git_dir {
        // Commits and staging touch only .git (index, HEAD, refs), while the
        // working tree stays unchanged. Keep those events so the panel clears.
        return true;
    }
    !relative.components().any(|part| match part {
        std::path::Component::Normal(name) => {
            git::SKIP_DIRS.contains(&name.to_string_lossy().as_ref())
        }
        _ => false,
    })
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

                    ui.set_branch(if snapshot.branch == "unknown" {
                        say(&ui, "no commits", "commit yok").into()
                    } else if snapshot.branch == "no git" {
                        say(&ui, "no git", "git yok").into()
                    } else {
                        snapshot.branch.as_str().into()
                    });
                    ui.set_model(model.into());
                    ui.set_change_total(change_total as i32);
                    ui.set_commit_total(commit_total as i32);
                    ui.set_changes(model_from_changes(changes));
                    ui.set_commits(model_from_commits(commits));
                    let message = if snapshot.files == 0 {
                        if snapshot.branch == "no git" {
                            say(&ui, "No files in this folder.", "Bu klasörde dosya yok.")
                        } else if change_total == 0 {
                            say(&ui, "Ready", "Hazır")
                        } else {
                            say(
                                &ui,
                                "No tracked changes to generate from.",
                                "Üretilecek değişiklik yok.",
                            )
                        }
                    } else {
                        say(&ui, "Ready", "Hazır")
                    };
                    set_status(&ui, message, false);
                }
                Err(error) => set_status(&ui, &text::git(lang(&ui), &error), true),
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

struct GenerateError {
    message: String,
    model_status: Option<&'static str>,
}

fn llm_failure(lang: Lang, error: llm::LlmError) -> GenerateError {
    let model_status = match &error {
        llm::LlmError::Unavailable(_) | llm::LlmError::Timeout(_) => Some("offline"),
        llm::LlmError::ModelMissing(_, _) => Some("missing"),
        llm::LlmError::Empty(_) => Some("empty"),
        _ => None,
    };
    GenerateError {
        message: text::llm(lang, &error),
        model_status,
    }
}

fn resolve_models(
    lang: Lang,
    configured: &str,
    selected: &str,
) -> Result<(llm::Provider, Vec<String>), String> {
    match llm::Provider::from_id(configured) {
        Some(provider) => llm::models(provider)
            .map(|models| (provider, models))
            .map_err(|error| text::llm(lang, &error)),
        None => llm::detect(selected).ok_or_else(|| {
            text::pick(
                lang,
                "No local model server is running.",
                "Çalışan yerel model sunucusu yok.",
            )
            .to_string()
        }),
    }
}

fn finalize_message(message: String, style: CommitStyle, emoji: bool) -> String {
    if style == CommitStyle::Detailed && emoji {
        validate::ensure_detailed_emoji(message)
    } else {
        message
    }
}

fn generate_message(
    path: &Path,
    provider: &str,
    model: &str,
    language: Language,
    style: CommitStyle,
    emoji: bool,
    lang: Lang,
    progress: impl Fn(&str, f32),
) -> Result<(String, Option<String>), GenerateError> {
    progress(
        text::pick(lang, "Reading changes", "Değişiklikler okunuyor"),
        0.15,
    );
    let snapshot = git::snapshot(path).map_err(|message| GenerateError {
        message: text::git(lang, &message),
        model_status: None,
    })?;
    if snapshot.text.trim().is_empty() {
        return Err(GenerateError {
            message: text::pick(
                lang,
                "No changes to generate from. Edit a tracked file or stage something first.",
                "Üretilecek değişiklik yok. Önce izlenen bir dosyayı değiştir veya stage'e ekle.",
            )
            .to_string(),
            model_status: None,
        });
    }

    let code_files = validate::code_files_changed(&snapshot.text);

    progress(
        text::pick(lang, "Preparing prompt", "İstem hazırlanıyor"),
        0.35,
    );
    let (provider, model) = {
        let (provider, models) = resolve_models(lang, provider, model).map_err(|message| {
            GenerateError {
                message,
                model_status: None,
            }
        })?;
        let model = if models.contains(&model.to_string()) {
            model.to_string()
        } else {
            models.first().cloned().ok_or_else(|| GenerateError {
                message: match lang {
                    Lang::En => format!("{} has no models loaded.", provider.label()),
                    Lang::Tr => format!("{} içinde model yüklü değil.", provider.label()),
                    Lang::De => format!("{} hat keine Modelle geladen.", provider.label()),
                    Lang::Es => format!("{} no tiene modelos cargados.", provider.label()),
                    Lang::Fr => format!("{} n'a chargé aucun modèle.", provider.label()),
                },
                model_status: Some("empty"),
            })?
        };
        (provider, model)
    };
    let subjects = git::recent_commits(&snapshot.repo, 10)
        .into_iter()
        .map(|commit| commit.subject)
        .collect::<Vec<_>>();
    let paths = git::changed_paths(&snapshot.repo);
    let mut user_prompt = prompt::user_prompt(&snapshot, &paths, &subjects, language);
    let system_prompt = prompt::system_prompt(style, emoji);
    let mut attempt = 0;

    loop {
        progress(
            if attempt == 0 {
                text::pick(lang, "Contacting local model", "Yerel modele bağlanılıyor")
            } else {
                text::pick(lang, "Retrying message", "Mesaj yeniden deneniyor")
            },
            if attempt == 0 { 0.55 } else { 0.92 },
        );
        let raw =
            llm::complete(provider, &model, &system_prompt, &user_prompt)
                .map_err(|error| llm_failure(lang, error))?;

        let raw = if !matches!(language, Language::Auto | Language::English) {
            progress(
                text::pick(lang, "Translating message", "Mesaj çevriliyor"),
                0.82,
            );
            llm::complete(
                provider,
                &model,
                &prompt::translation_system_prompt(style, language),
                &raw,
            )
            .map_err(|error| llm_failure(lang, error))?
        } else {
            raw
        };

        progress(
            text::pick(lang, "Validating message", "Mesaj doğrulanıyor"),
            0.92,
        );
        let checked = validate::validate(&raw, style).and_then(|message| {
            match validate::docs_type_mismatch(&message, code_files) {
                Some(problem) => Err(problem),
                None => Ok(message),
            }
        });

        match checked {
            Ok(message) => {
                let message = validate::drop_repository_scope(message, &repo_name(path));
                let message = finalize_message(message, style, emoji);
                progress(text::pick(lang, "Ready", "Hazır"), 1.0);
                return Ok((message, None));
            }
            Err(error) if attempt == 0 => {
                attempt = 1;
                user_prompt.push_str(&format!(
                    "\n\nYour previous reply was rejected: {error}\nReturn only a corrected commit message that follows every rule."
                ));
            }
            Err(error) => return Ok((raw.trim().to_string(), Some(text::rule(lang, &error)))),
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
        "de" | "german" => Language::German,
        "es" | "spanish" => Language::Spanish,
        "fr" | "french" => Language::French,
        _ => Language::Auto,
    }
}

fn limit_issue(text: &str, style: CommitStyle, lang: Lang) -> Option<String> {
    if style != CommitStyle::FiftySeventy {
        return None;
    }

    let subject = text.lines().next().unwrap_or("");
    let subject_length = subject.chars().count();
    if subject_length > 50 {
        let over = subject_length - 50;
        return Some(match lang {
            Lang::Es => format!("El asunto supera el límite de 50 caracteres en {over}."),
            Lang::Fr => format!("Le sujet dépasse la limite de 50 caractères de {over}."),
            Lang::De => format!("Der Betreff überschreitet das Limit von 50 Zeichen um {over}."),
            Lang::Tr => format!("Konu satırı 50 karakter sınırını {over} karakter aşıyor."),
            Lang::En => format!(
                "Subject exceeds the 50 character limit by {over} {}.",
                if over == 1 { "character" } else { "characters" }
            ),
        });
    }

    for (index, line) in text.lines().skip(1).enumerate() {
        let length = line.chars().count();
        if length > 72 {
            let over = length - 72;
            return Some(match lang {
                Lang::Es => format!(
                    "La línea {} del cuerpo supera el límite de 72 caracteres en {over}.",
                    index + 1
                ),
                Lang::Fr => format!(
                    "La ligne {} du corps dépasse la limite de 72 caractères de {over}.",
                    index + 1
                ),
                Lang::De => format!(
                    "Textzeile {} überschreitet das Limit von 72 Zeichen um {over}.",
                    index + 1
                ),
                Lang::Tr => format!(
                    "Gövde satırı {}, 72 karakter sınırını {over} karakter aşıyor.",
                    index + 1
                ),
                Lang::En => format!(
                    "Body line {} exceeds the 72 character limit by {over} {}.",
                    index + 1,
                    if over == 1 { "character" } else { "characters" }
                ),
            });
        }
    }

    None
}

fn counter_for(text: &str, style: CommitStyle, lang: Lang) -> (String, bool) {
    match style {
        CommitStyle::FiftySeventy => {
            let count = text.lines().next().unwrap_or("").chars().count();
            (format!("{count}/50"), count > 50)
        }
        CommitStyle::Detailed => (
            format!(
                "{} {}",
                text.chars().count(),
                text::pick(lang, "chars", "karakter")
            ),
            false,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_tracks_the_50_character_subject() {
        assert_eq!(counter_for("feat: add x", CommitStyle::FiftySeventy, Lang::En), ("11/50".into(), false));
        assert_eq!(
            counter_for(&"a".repeat(51), CommitStyle::FiftySeventy, Lang::En),
            ("51/50".into(), true)
        );
    }

    #[test]
    fn detailed_counter_has_no_limit() {
        assert_eq!(
            counter_for("line one\nline two", CommitStyle::Detailed, Lang::En),
            ("17 chars".into(), false)
        );
    }

    #[test]
    fn reports_the_subject_limit() {
        let issue = limit_issue(&"a".repeat(51), CommitStyle::FiftySeventy, Lang::En).expect("limit issue");
        assert!(issue.contains("by 1 character"));
        assert_eq!(limit_issue(&"a".repeat(1000), CommitStyle::Detailed, Lang::En), None);
    }

    #[test]
    fn reports_the_body_limit() {
        let issue = limit_issue(
            &format!("feat: add x\n\n{}", "a".repeat(75)),
            CommitStyle::FiftySeventy,
            Lang::En,
        )
        .expect("limit issue");
        assert!(issue.contains("Body line 2"));
        assert!(issue.contains("by 3 characters"));
    }

    #[test]
    fn adds_emoji_after_validation_only_when_the_setting_is_on() {
        let message = "feat: add x\n\n- first change\n- second change";

        let with_emoji = finalize_message(message.to_string(), CommitStyle::Detailed, true);
        assert_ne!(with_emoji, message);

        let without_emoji = finalize_message(message.to_string(), CommitStyle::Detailed, false);
        assert_eq!(without_emoji, message);
    }

    #[test]
    fn leaves_the_50_72_style_untouched() {
        let message = "feat: add x";
        assert_eq!(finalize_message(message.to_string(), CommitStyle::FiftySeventy, true), message);
    }

    #[test]
    fn git_metadata_changes_refresh_but_build_dirs_do_not() {
        let root = Path::new("/repo");
        assert!(meaningful_change(&root.join(".git/index"), root));
        assert!(meaningful_change(&root.join(".git/refs/heads/main"), root));
        assert!(meaningful_change(&root.join("src/main.rs"), root));
        assert!(!meaningful_change(&root.join("target/debug/app"), root));
        assert!(!meaningful_change(&root.join("node_modules/pkg/index.js"), root));
    }
}

// A second launch raises the running window instead of starting a duplicate.
#[cfg(windows)]
fn single_instance_claim() -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, SetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_SHOWNORMAL, ShowWindow};

    let name: Vec<u16> = "CommitQuill.SingleInstance\0".encode_utf16().collect();
    let handle = unsafe {
        SetLastError(0);
        CreateMutexW(std::ptr::null(), 0, name.as_ptr())
    };
    // The handle stays open for the process lifetime so the mutex lives as long as the app.
    if !handle.is_null() && unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return false;
    }

    let title: Vec<u16> = "CommitQuill\0".encode_utf16().collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if !hwnd.is_null() {
        unsafe {
            ShowWindow(hwnd, SW_SHOWNORMAL);
        }
        focus_hwnd(hwnd);
    }

    true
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
    if !url.starts_with("https://") {
        return;
    }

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
    focus_hwnd(app_window());
}

#[cfg(windows)]
fn focus_hwnd(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
    };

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

