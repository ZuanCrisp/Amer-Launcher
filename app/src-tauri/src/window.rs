//! Amer's window: a Tauri web view on larp-more-better's launcher state.
//!
//! The state (`gui::AppState`) lives on one thread of its own, as in larp-more-better, which runs it on its
//! window's thread. The page sends it work through a channel and gets the new state back as an event.
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use larp_launcher::{self as core, launch, updater};
use serde_json::{Value, json};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;

use crate::{
    amer::{
        self, addons, clean,
        saves::{self, TITLE, backup, find},
    },
    gui::{
        Action, AppState, CloseGate,
        amer::{Picked, search},
    },
};

type Reply<T> = Result<T, String>;
type Work = Box<dyn FnOnce(&mut Desk) + Send>;

fn text(error: anyhow::Error) -> String {
    format!("{error:#}")
}

/// What the page's commands reach.
#[derive(Clone)]
struct Link {
    root: PathBuf,
    send: Sender<Work>,
    emotes: Arc<Mutex<Emotes>>,
}

/// The download of VI Emotes, which runs beside everything else.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
struct Emotes {
    step: Option<String>,
    fraction: Option<f32>,
    error: Option<String>,
}

/// The launcher's state, and what it needs to act on the window.
struct Desk {
    app: AppState,
    exit: CloseGate,
    handle: AppHandle,
    link: Link,
    settings: amer::Settings,
    /// Whether VI Emotes is in place. It is hundreds of files, so they are not looked at for every drawing.
    emotes: bool,
    shown: String,
}

impl Link {
    /// Runs `work` on the state's thread and waits for its answer.
    fn ask<T: Send + 'static>(&self, work: impl FnOnce(&mut Desk) -> Result<T> + Send + 'static) -> Reply<T> {
        let (send, answer) = channel();
        self.send
            .send(Box::new(move |desk| {
                let _ = send.send(work(desk));
            }))
            .map_err(|_| "The launcher is closing".to_owned())?;
        answer.recv().map_err(|_| "The launcher is closing".to_owned())?.map_err(text)
    }
}

impl Desk {
    fn state(&self) -> Value {
        let mut state = self.app.amer_state();
        let emotes = self.link.emotes.lock().map(|e| e.clone()).unwrap_or_default();
        state["amer"] = json!({
            "settings": self.settings,
            "emotes": { "job": emotes, "ready": self.emotes,
                "size": addons::emotes_pin(&self.link.root).ok().map(|p| p.size), "vise": self.app.amer_vise() },
        });
        state
    }

    fn publish(&mut self) {
        let state = self.state();
        let now = state.to_string();
        if now != self.shown {
            self.shown = now;
            let _ = self.handle.emit("state", state);
        }
    }

    /// Carries out what larp-more-better's code asks of its window. An error becomes a message in the window.
    fn finish(&mut self, effect: Result<Action>) {
        if let Err(error) = effect.and_then(|action| self.act(action)) {
            self.app.log(&format!("Action failed: {error:#}"));
            self.app.toast(format!("{error:#}"), None);
        }
    }

    fn act(&mut self, action: Action) -> Result<()> {
        let window = self.handle.get_webview_window("main");
        match action {
            Action::None => {}
            Action::Pick => self.pick(Picked::Game, "Select the game folder", &[]),
            Action::PickNativeSource => self.pick(Picked::NativeSource, "Select the folder with your title files", &[]),
            Action::PickNativeInstall => self.pick(Picked::NativeInstall, "Select the install folder", &[]),
            Action::PickSm86Fg => self.pick(Picked::Sm86, "Select the SM86 frame generation package", &["zip"]),
            Action::Copy(text) => self.handle.emit("copy", text)?,
            Action::PickCache => self.pick(Picked::Cache, "Select a shader cache folder", &[]),
            Action::PickSave => self.app.amer_page("saves")?,
            Action::PickModFiles => self.pick(Picked::Mods, "Select mod files or ZIP archives", &["*"]),
            Action::PickViseZip => self.pick(Picked::Vise, "Select the VISE runner bundle", &["zip"]),
            Action::PickMfgUnlocker => self.pick(Picked::Unlocker, "Select the MFG Unlocker", &["dll", "zip"]),
            Action::PickPresetImport => self.pick(Picked::Preset, "Import a preset", &["toml"]),
            Action::Reveal(path) => amer::reveal(&path)?,
            Action::Open(path) => amer::open(&path.to_string_lossy())?,
            Action::DeveloperMode => amer::open("ms-settings:developers")?,
            Action::PagefileSettings => amer::open("SystemPropertiesPerformance.exe")?,
            Action::PowerSettings => amer::open("ms-settings:powersleep")?,
            Action::Draft(url) => {
                ensure!(url.starts_with("https://"), "Unexpected address");
                amer::open(&url)?;
            }
            Action::Hide => {
                if let Some(window) = window {
                    window.minimize()?;
                }
            }
            Action::Restore => {
                if let Some(window) = window {
                    window.unminimize()?;
                    window.set_focus()?;
                }
            }
            Action::Play => {
                ensure!(!self.app.busy(), "Wait for the current operation");
                let step = self.link.emotes.lock().ok().and_then(|e| e.step.clone());
                ensure!(step.is_none(), "Wait for VI Emotes to finish, or turn it off");
                self.app.preflight()?;
                let child = handoff(self.app.root(), &self.app.hw).context(crate::GameStart)?;
                self.app.begin_launch(Box::new(child));
            }
            action @ (Action::Restart(_) | Action::Quit) => {
                if self.exit.request(&mut self.app, action, updater::relaunch_launcher) {
                    self.handle.exit(0);
                }
            }
        }
        Ok(())
    }

    /// Opens the system's picker. Its answer arrives as new work, so nothing waits for it.
    fn pick(&self, what: Picked, title: &str, extensions: &[&str]) {
        let send = self.link.send.clone();
        let done = move |paths: Vec<PathBuf>| {
            if !paths.is_empty() {
                let _ = send.send(Box::new(move |desk| {
                    let result = desk.app.amer_picked(what, paths);
                    desk.finish(result);
                }));
            }
        };
        let mut dialog = self.handle.dialog().file().set_title(title);
        if let Some(window) = self.handle.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        let path = |p: tauri_plugin_dialog::FilePath| p.into_path().ok();
        match extensions {
            [] => dialog.pick_folder(move |p| done(p.and_then(path).into_iter().collect())),
            ["*"] => dialog.pick_files(move |p| done(p.into_iter().flatten().filter_map(path).collect())),
            list => dialog
                .add_filter("Files", list)
                .pick_file(move |p| done(p.and_then(path).into_iter().collect())),
        }
    }

    fn refresh(&mut self) {
        self.emotes = addons::emotes_ready(&self.link.root);
        self.app.amer_refresh();
    }

    fn close(&mut self) {
        self.finish(Ok(Action::Quit));
    }
}

/// Starts the game in a process of its own, as larp-more-better does, so it outlives this window.
fn handoff(root: &Path, hardware: &core::discover::Hardware) -> Result<std::process::Child> {
    Ok(std::process::Command::new(std::env::current_exe()?)
        .args(["--play", "--hardware"])
        .arg(serde_json::to_string(hardware)?)
        .env("LMB_LAUNCHER_PARENT", "1")
        .current_dir(root)
        .spawn()?)
}

/// The state's thread: does the work that arrives, and larp-more-better's own polling in between.
fn work(mut desk: Desk, receive: Receiver<Work>) {
    #[cfg(windows)]
    unsafe {
        // Shortcuts and the folder of the desktop go through COM.
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let mut looked = Instant::now();
    loop {
        let wait = if desk.app.polling() || desk.exit.closing() { 60 } else { 250 };
        match receive.recv_timeout(Duration::from_millis(wait)) {
            Ok(job) => {
                job(&mut desk);
                while let Ok(job) = receive.try_recv() {
                    job(&mut desk);
                }
            }
            Err(RecvTimeoutError::Timeout) if !desk.app.polling() && looked.elapsed() < Duration::from_millis(750) => continue,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if desk.app.polling() || looked.elapsed() > Duration::from_millis(750) {
            looked = Instant::now();
            let effect = desk.app.poll();
            if !desk.exit.closing() {
                desk.finish(effect);
            }
        }
        if desk.exit.settle(&mut desk.app, updater::relaunch_launcher) {
            desk.handle.exit(0);
            return;
        }
        desk.publish();
    }
}

pub fn run(root: &Path) -> Result<()> {
    let root = core::resolved_root(root)?;
    let (send, receive) = channel::<Work>();
    let link = Link { root: root.clone(), send, emotes: Arc::default() };
    let managed = link.clone();
    amer::home::tidy(&root);
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(managed)
        .invoke_handler(tauri::generate_handler![
            boot, page, act, dismiss, set, reset, find_settings, bind, keys_preset, window_action, amer_look, addon,
            truekeys_keys, saves_now, saves_find, saves_pick, saves_preview, saves_import, saves_backup,
            saves_restore, saves_open, clean_sizes, clean_run, open_backup, open_link, window_zoom
        ])
        .on_window_event(|window, event| {
            let link = window.state::<Link>().inner().clone();
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = link.send.send(Box::new(Desk::close));
                }
                WindowEvent::Focused(true) => {
                    let _ = link.send.send(Box::new(|desk| desk.app.activated()));
                }
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                    let paths = paths.clone();
                    let _ = link.send.send(Box::new(move |desk| {
                        let result = desk.app.amer_page("mods").and_then(|()| desk.app.amer_picked(Picked::Mods, paths));
                        desk.finish(result);
                    }));
                }
                _ => {}
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            let (ready, opened) = channel();
            std::thread::Builder::new().name("launcher".into()).spawn(move || {
                let state = core::state_dir().and_then(|dir| AppState::open(&link.root, dir.join("art"), false));
                match state {
                    Ok(app) => {
                        let _ = ready.send(Ok(()));
                        let settings = amer::load(&link.root);
                        let exit = CloseGate::default();
                        let emotes = addons::emotes_ready(&link.root);
                        work(Desk { app, exit, handle, link, settings, emotes, shown: String::new() }, receive);
                    }
                    Err(error) => {
                        let _ = ready.send(Err(error));
                    }
                }
            })?;
            opened.recv().context("The launcher stopped while it opened")??;
            let config = app.config().app.windows.first().context("No window")?.clone();
            let files = amer::home::webview(&app.state::<Link>().root);
            let window = WebviewWindowBuilder::from_config(app.handle(), &config)?.data_directory(files).build()?;
            // Small screens and a large Windows text size: never larger than the screen.
            if let Ok(Some(monitor)) = window.current_monitor() {
                let scale = monitor.scale_factor();
                let screen = monitor.size().to_logical::<f64>(scale);
                if screen.width < 1300. || screen.height < 860. {
                    let _ = window.maximize();
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .context("Could not open the window. Amer LARP needs Microsoft Edge WebView2")
}

// ---- commands ----

async fn aside<T: Send + 'static>(work: impl FnOnce() -> Reply<T> + Send + 'static) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

/// A change to the launcher's state; the page gets the new state as the answer.
async fn change(link: State<'_, Link>, work: impl FnOnce(&mut Desk) -> Result<()> + Send + 'static) -> Reply<Value> {
    let link = link.inner().clone();
    aside(move || {
        link.ask(move |desk| {
            work(desk)?;
            let state = desk.state();
            desk.shown = state.to_string();
            Ok(state)
        })
    })
    .await
}

#[tauri::command]
async fn boot(link: State<'_, Link>) -> Reply<Value> {
    let link = link.inner().clone();
    aside(move || {
        link.ask(|desk| {
            let mut out = desk.app.amer_catalogue();
            out["state"] = desk.state();
            out["build"] = json!(amer::BUILD);
            Ok(out)
        })
    })
    .await
}

#[tauri::command]
async fn page(link: State<'_, Link>, name: String) -> Reply<Value> {
    change(link, move |desk| desk.app.amer_page(&name)).await
}

#[tauri::command]
async fn act(link: State<'_, Link>, id: u32, dir: Option<i32>, sure: Option<bool>) -> Reply<Value> {
    change(link, move |desk| {
        let effect = desk.app.amer_activate(id, dir.unwrap_or(1).signum(), sure == Some(true));
        desk.finish(effect);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn dismiss(link: State<'_, Link>) -> Reply<Value> {
    change(link, |desk| {
        desk.app.amer_dismiss();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn set(link: State<'_, Link>, key: String, value: String) -> Reply<Value> {
    change(link, move |desk| desk.app.amer_set(&key, &value)).await
}

#[tauri::command]
async fn reset(link: State<'_, Link>, keys: Vec<String>) -> Reply<Value> {
    change(link, move |desk| desk.app.amer_reset(&keys)).await
}

#[tauri::command]
fn find_settings(query: String) -> Vec<&'static str> {
    search(&query)
}

#[tauri::command]
async fn bind(link: State<'_, Link>, action: String, keys: String) -> Reply<Value> {
    change(link, move |desk| desk.app.amer_bind(&action, &keys)).await
}

#[tauri::command]
async fn keys_preset(link: State<'_, Link>, name: String) -> Reply<Value> {
    change(link, move |desk| desk.app.amer_keys_preset(&name)).await
}

#[tauri::command]
fn window_action(window: tauri::WebviewWindow, name: String) -> Reply<()> {
    let result = match name.as_str() {
        "min" => window.minimize(),
        "max" if window.is_maximized().unwrap_or(false) => window.unmaximize(),
        "max" => window.maximize(),
        "close" => window.close(),
        _ => return Err("Unknown window action".into()),
    };
    result.map_err(|e| e.to_string())
}

#[tauri::command]
fn window_zoom(window: tauri::WebviewWindow, factor: f64) -> Reply<()> {
    window.set_zoom(factor.clamp(0.5, 2.0)).map_err(|e| e.to_string())
}

/// The theme, colours and interface size.
#[tauri::command]
async fn amer_look(link: State<'_, Link>, look: Value) -> Reply<Value> {
    change(link, move |desk| {
        ensure!(look.to_string().len() < 16 << 10, "Too many colours");
        desk.settings.look = look;
        amer::save(&desk.link.root, &desk.settings)
    })
    .await
}

#[tauri::command]
async fn addon(link: State<'_, Link>, name: String, on: bool) -> Reply<Value> {
    change(link, move |desk| {
        desk.app.amer_idle()?;
        let mut settings = desk.settings.clone();
        *(match name.as_str() {
            "richPresence" => &mut settings.rich_presence,
            "kerosene" => &mut settings.kerosene,
            "trueKeys" => &mut settings.true_keys,
            "viEmotes" => &mut settings.vi_emotes,
            _ => anyhow::bail!("Unknown add-on"),
        }) = on;
        if name == "viEmotes" {
            vi_emotes(desk, on)?;
        }
        amer::save(&desk.link.root, &settings)?;
        desk.settings = settings;
        Ok(())
    })
    .await
}

/// Collects a download and tells how far it is.
struct Download<'a> {
    max: usize,
    out: Vec<u8>,
    total: u64,
    tell: &'a mut dyn FnMut(u64, u64),
}

impl updater::ResponseSink for Download<'_> {
    fn head(&mut self, head: &updater::ResponseHead) -> Result<()> {
        ensure!(head.status == 200, "The download answered HTTP {}", head.status);
        self.total = head.content_length.unwrap_or(self.max as u64).max(1);
        ensure!(self.total <= self.max as u64, "The download is larger than expected");
        self.out.clear();
        Ok(())
    }

    fn chunk(&mut self, bytes: &[u8]) -> Result<()> {
        ensure!(self.out.len() + bytes.len() <= self.max, "The download is larger than expected");
        self.out.extend_from_slice(bytes);
        (self.tell)(self.out.len() as u64, self.total);
        Ok(())
    }
}

/// VI Emotes is large, so it is fetched when it is turned on, with its progress in the window.
fn vi_emotes(desk: &mut Desk, on: bool) -> Result<()> {
    let link = desk.link.clone();
    let mut job = link.emotes.lock().map_err(|_| anyhow::anyhow!("The launcher needs a restart"))?;
    ensure!(job.step.is_none(), "Wait for VI Emotes to finish");
    *job = Emotes::default();
    if !on {
        addons::emotes_remove(&link.root)?;
        desk.refresh();
        return Ok(());
    }
    let vise = desk.app.amer_vise();
    if vise && addons::emotes_ready(&link.root) {
        return Ok(());
    }
    job.step = Some("Starting".into());
    drop(job);
    let (config, _) = desk.app.amer_config();
    let http = desk.app.amer_http();
    std::thread::spawn(move || {
        let tell = |step: Option<String>, fraction: Option<f32>, error: Option<String>| {
            if let Ok(mut job) = link.emotes.lock() {
                *job = Emotes { step, fraction, error };
            }
        };
        let result = (|| -> Result<()> {
            if !vise {
                tell(Some("Installing VISE, which VI Emotes runs on".into()), None, None);
                core::mods::vise::install_vise_online(&link.root, &config, &*http, None)?;
            }
            if !addons::emotes_ready(&link.root) {
                addons::emotes_install(&link.root, |url, max| {
                    let mut into = Download { max, out: Vec::new(), total: max as u64, tell: &mut |done, total| {
                        let step = format!("Downloading VI Emotes: {} of {} MB", done / 1_000_000, total / 1_000_000);
                        tell(Some(step), Some(done as f32 / total as f32), None);
                    } };
                    http.stream(url, max, &[], &mut into, &updater::CancelToken::default())?;
                    Ok(into.out)
                })?;
            }
            Ok(())
        })();
        if let Err(error) = &result {
            launch::launcher_log(&link.root, &format!("VI Emotes: {error:#}"));
        }
        tell(None, None, result.err().map(|e| format!("{e:#}")));
        let _ = link.send.send(Box::new(|desk| desk.refresh()));
    });
    Ok(())
}

#[tauri::command]
async fn truekeys_keys(link: State<'_, Link>) -> Reply<Value> {
    change(link, |desk| {
        ensure!(desk.settings.true_keys, "Turn on TrueKeys first");
        addons::truekeys_editor(&desk.link.root, desk.app.amer_game_dir())
    })
    .await
}

fn data(link: &Link) -> PathBuf {
    link.root.join("data")
}

#[tauri::command]
async fn saves_now(link: State<'_, Link>) -> Reply<Value> {
    let link = link.inner().clone();
    aside(move || {
        let current = saves::current_saves(&data(&link)).map_err(text)?;
        let backups = backup::list(&data(&link).join(TITLE)).map_err(text)?;
        // larp-more-better's own backups, made before mods run, are saves folders too.
        let others = core::saves::list_backups(&link.root, TITLE).unwrap_or_default();
        let others: Vec<Value> = others
            .iter()
            .take(20)
            .map(|dir| {
                let (slots, newest, _) = saves::shown_slots(dir);
                json!({ "path": dir, "name": dir.file_name().map(|n| n.to_string_lossy()), "slots": slots, "newest": newest })
            })
            .filter(|b| b["slots"].as_u64() > Some(0))
            .collect();
        Ok(json!({ "current": current, "backups": backups, "others": others }))
    })
    .await
}

#[tauri::command]
async fn saves_find(link: State<'_, Link>, folder: Option<PathBuf>) -> Reply<Vec<find::Source>> {
    let link = link.inner().clone();
    aside(move || Ok(find::sources(&link.root, folder.as_deref(), &amer::save_places()))).await
}

#[tauri::command]
async fn saves_pick(app: AppHandle) -> Reply<Option<PathBuf>> {
    aside(move || {
        let mut dialog = app.dialog().file().set_title("Select a folder with saves");
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        Ok(dialog.blocking_pick_folder().and_then(|p| p.into_path().ok()))
    })
    .await
}

#[tauri::command]
async fn saves_preview(link: State<'_, Link>, source: PathBuf) -> Reply<saves::ImportPreview> {
    let link = link.inner().clone();
    aside(move || saves::preview(&source, &data(&link)).map_err(text)).await
}

/// Refuses while the game or another operation runs, and keeps the launcher from starting one meanwhile.
async fn with_saves<T: Send + 'static>(
    link: State<'_, Link>,
    work: impl FnOnce(&Path) -> Result<T> + Send + 'static,
) -> Reply<T> {
    let link = link.inner().clone();
    aside(move || {
        link.ask(move |desk| {
            desk.app.amer_idle()?;
            work(&data(&desk.link))
        })
    })
    .await
}

#[tauri::command]
async fn saves_import(link: State<'_, Link>, preview: saves::ImportPreview, label: String) -> Reply<saves::Imported> {
    with_saves(link, move |data| saves::import(&preview.source, data, Some(&preview), Some(&label))).await
}

#[tauri::command]
async fn saves_backup(link: State<'_, Link>) -> Reply<backup::Backup> {
    with_saves(link, |data| backup::snapshot(&data.join(TITLE), saves::Reason::Manual)).await
}

#[tauri::command]
async fn saves_restore(link: State<'_, Link>, id: String) -> Reply<Option<String>> {
    with_saves(link, move |data| backup::restore(&data.join(TITLE), &id)).await
}

#[tauri::command]
async fn saves_open(link: State<'_, Link>, id: Option<String>) -> Reply<()> {
    let title = data(&link).join(TITLE);
    let open = || -> Result<()> {
        let path = match id {
            Some(id) => backup::lookup(&title, &id)?.path,
            None => title.join("saves"),
        };
        ensure!(path.is_dir(), "There are no saves yet");
        amer::open(&path.to_string_lossy())
    };
    open().map_err(text)
}

#[tauri::command]
async fn clean_sizes(link: State<'_, Link>) -> Reply<clean::Sizes> {
    let link = link.inner().clone();
    aside(move || {
        let (config, cache) = link.ask(|desk| Ok(desk.app.amer_config()))?;
        let places = clean::Places { root: &link.root, cache: &cache, config: &config };
        Ok(clean::sizes(&places, amer::downloads().unwrap_or_default()))
    })
    .await
}

/// After it, only a restart is offered: the launcher's state is from before.
#[tauri::command]
async fn clean_run(link: State<'_, Link>, items: clean::Items, date: String) -> Reply<clean::Outcome> {
    with_desk(link, move |desk| {
        desk.app.amer_idle()?;
        let busy = desk.link.emotes.lock().ok().is_some_and(|e| e.step.is_some());
        ensure!(!busy, "Wait for VI Emotes to finish");
        let (config, cache) = desk.app.amer_config();
        let root = desk.link.root.clone();
        let downloads = amer::downloads().context("Your Downloads folder was not found. Nothing was deleted")?;
        let places = clean::Places { root: &root, cache: &cache, config: &config };
        let outcome = clean::run(&places, items, &downloads, &date)?;
        desk.settings = amer::load(&root);
        desk.refresh();
        desk.app.check_external();
        desk.app.log(&format!("Clean install: {outcome:?}"));
        Ok(outcome)
    })
    .await
}

async fn with_desk<T: Send + 'static>(
    link: State<'_, Link>,
    work: impl FnOnce(&mut Desk) -> Result<T> + Send + 'static,
) -> Reply<T> {
    let link = link.inner().clone();
    aside(move || link.ask(work)).await
}

/// Opens a backup that Clean install made in Downloads, nothing else.
#[tauri::command]
fn open_backup(path: PathBuf) -> Reply<()> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if path.parent() != amer::downloads().as_deref() || !name.starts_with("Amer Backup ") || !path.is_dir() {
        return Err("The backup folder is not there any more".into());
    }
    amer::open(&path.to_string_lossy()).map_err(text)
}

#[tauri::command]
fn open_link(name: String) -> Reply<()> {
    let url = match name.as_str() {
        "amer" => "https://github.com/ZuanCrisp/Amer-Launcher",
        "larp" => "https://github.com/larp-more-better/larp-more-better",
        "kerosene" => "https://github.com/ACDevkit/Kerosene",
        "discord-rpc" => "https://github.com/michaelpopi1/GTA-VI-Rich-Presence",
        "truekeys" => "https://github.com/FiveNine/truekeys",
        "vi-emotes" => "https://github.com/skicarver522/VI-Emotes",
        "vise" => "https://github.com/letilav0/VISE",
        _ => return Err("Unknown link".into()),
    };
    amer::open(url).map_err(text)
}
