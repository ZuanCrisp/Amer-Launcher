//! Shows larp-more-better's launcher state to Amer's window, and passes on what the player does there.
//!
//! `gui.rs` and the files beside it are larp-more-better's own, copied unchanged by scripts/larp/prepare.py,
//! which adds `mod amer;` to gui.rs. As a child of that module this file can read its private state, and it
//! runs the same code for each button (`activate`). It holds no launcher logic of its own.
use super::native_setup_view::*;
use super::*;
use larp_launcher::mods::ViseStatus;
use serde_json::{Value, json};

/// The pages Amer's window shows, by the name it uses.
const NAMES: [(&str, Page); 15] = [
    ("home", Page::Home),
    ("native", Page::NativeSetup),
    ("graphics", Page::Graphics),
    ("display", Page::Display),
    ("controls", Page::Controls),
    ("overlay", Page::Overlay),
    ("experimental", Page::Experimental),
    ("prelaunch", Page::PreLaunch),
    ("mods", Page::Mods),
    ("tools", Page::Tools),
    ("achievements", Page::Achievements),
    ("shader", Page::Shader),
    ("saves", Page::Saves),
    ("snapshots", Page::Snapshots),
    ("launching", Page::Launching),
];

/// The buttons that Amer's window places itself, by name. The others arrive with their number and label.
const IDS: &[(&str, u32)] = &[
    ("cancel", CANCEL),
    ("undo", UNDO),
    ("back", BACK),
    ("next", NEXT),
    ("play", PLAY),
    ("done", DONE),
    ("browse", BROWSE),
    ("game", GAME),
    ("steam", STEAM),
    ("account", ACCOUNT),
    ("consent", CONSENT),
    ("desktop", DESKTOP),
    ("report", REPORT),
    ("reportReveal", REPORT_REVEAL),
    ("includeSave", INCLUDE_SAVE),
    ("heap", HEAP),
    ("logs", LOGS),
    ("lmbFile", LMB_FILE),
    ("bugReports", BUG_REPORTS),
    ("shaders", SHADERS),
    ("history", HISTORY),
    ("achievements", HOME_ACHIEVEMENTS_PILL),
    ("nativeOpen", OPEN_NATIVE_SETUP),
    ("nativeSource", NATIVE_SETUP_BROWSE_SOURCE),
    ("nativeInstall", NATIVE_SETUP_BROWSE_INSTALL),
    ("nativeMove", NATIVE_SETUP_MOVE_INSTALL),
    ("nativeStart", NATIVE_SETUP_START),
    ("nativeResume", NATIVE_SETUP_RESUME),
    ("nativeBake", NATIVE_SETUP_BAKE),
    ("nativeRetry", NATIVE_SETUP_RETRY),
    ("nativeCancel", NATIVE_SETUP_CANCEL),
    ("nativePlay", NATIVE_SETUP_PLAY),
    ("nativeShaders", NATIVE_SETUP_SHADER_MODE),
    ("nativeCopyError", NATIVE_SETUP_COPY_ERROR),
    ("useSmart", USE_SMART),
    ("keepFull", KEEP_FULL),
    ("preset", PRESET),
    ("template", TEMPLATE),
    ("title", TITLE),
    ("presetImport", PRESET_IMPORT),
    ("presetExport", PRESET_EXPORT),
    ("customExe", ALLOW_CUSTOM_EXE),
    ("largePages", LARGE_PAGES),
    ("updateCheck", UPDATE_CHECK),
    ("updateApply", UPDATE_APPLY),
    ("updateOpen", UPDATE_OPEN),
    ("updateSkip", UPDATE_SKIP),
    ("updateRollback", UPDATE_ROLLBACK),
    ("updateCancel", UPDATE_CANCEL),
    ("cachePick", CACHE_PICK),
    ("cachePortable", CACHE_PORTABLE),
    ("cacheReset", CACHE_RESET),
    ("cacheOpen", CACHE_OPEN),
    ("cacheClear", CACHE_CLEAR),
    ("snapshot", RESTORE),
    ("older", MORE),
    ("newer", PREV),
    ("viseInstall", MOD_VISE_INSTALL),
    ("viseRollback", MOD_VISE_ROLLBACK),
    ("viseMaster", MOD_VISE_MASTER),
    ("viseMenu", MOD_VISE_MENU),
    ("viseZip", MOD_VISE_ZIP),
    ("modAdd", MOD_ADD),
    ("modOpenRoot", MOD_OPEN_ROOT),
    ("modClean", MOD_CLEAN_LAUNCH),
    ("modItem", MOD_ITEM_BASE),
    ("modFix", MOD_CONFLICT_FIX),
    ("modDirScripts", MOD_DIR_SCRIPTS),
    ("modDirPlugins", MOD_DIR_PLUGINS),
    ("modDirStream", MOD_DIR_STREAM),
    ("modDirRoot", MOD_DIR_ROOT),
    ("mfgDownload", MFG_DOWNLOAD),
    ("mfgInstall", MFG_INSTALL),
    ("mfgRemove", MFG_REMOVE),
    ("sm86Download", SM86_DOWNLOAD),
    ("sm86Install", SM86_INSTALL),
    ("sm86Remove", SM86_REMOVE),
    ("achEnabled", ACH_SET_ENABLED),
    ("achToasts", ACH_SET_TOASTS),
    ("achSound", ACH_SET_SOUND),
    ("achVolume", ACH_SET_VOLUME),
    ("achPosition", ACH_SET_POSITION),
    ("achSecrets", ACH_SET_HIDE_SECRETS),
    ("achProgress", ACH_SET_PROGRESS_TOASTS),
    ("achImport", ACH_IMPORT),
    ("achReset", ACH_RESET),
];

fn page_of(section: Section) -> &'static str {
    match section {
        Section::Core => "graphics",
        Section::Display => "display",
        Section::Controls => "controls",
        Section::Overlay => "overlay",
        Section::Advanced => "experimental",
        Section::PreLaunch => "prelaunch",
        Section::Raw => "raw",
    }
}

fn button(id: u32, label: impl Into<String>) -> Value {
    json!({ "id": id, "label": label.into() })
}

/// What does not change while the launcher is open: every setting with its choices, and the button numbers.
/// Settings that a new larp-more-better adds arrive here by themselves.
pub(crate) fn catalogue() -> Value {
    let rows: Vec<Value> = ROWS
        .iter()
        .map(|row| {
            let (kind, range) = match row.kind {
                Kind::Toggle => ("toggle", Value::Null),
                Kind::Slider { min, max, step, unit } => {
                    ("slider", json!({ "min": min, "max": max, "step": step, "unit": unit }))
                }
                Kind::Monitor => ("monitor", Value::Null),
                Kind::Preset => ("preset", Value::Null),
                Kind::Text => ("text", Value::Null),
                Kind::Choice => ("choice", Value::Null),
            };
            json!({
                "key": row.key,
                "title": row.title,
                "about": row.about,
                "help": row.help,
                "page": page_of(row.section),
                "kind": kind,
                "range": range,
                "default": row.default(),
                "choices": row.choices(),
                "advanced": !row.common(),
            })
        })
        .collect();
    let ids: serde_json::Map<String, Value> = IDS.iter().map(|(name, id)| ((*name).into(), json!(id))).collect();
    let pages: Vec<Value> = PAGES
        .iter()
        .zip(TABS)
        .filter_map(|(page, title)| {
            let name = NAMES.iter().find(|(_, p)| p == page)?.0;
            Some(json!({ "name": name, "title": title }))
        })
        .collect();
    json!({ "rows": rows, "ids": ids, "pages": pages, "defaultKeys": DEFAULT_KEYS })
}

/// The keys of the runner's built-in layout ("default"), as docs/controls.example.ini lists them.
const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("move_up", "W"),
    ("move_down", "S"),
    ("move_left", "A"),
    ("move_right", "D"),
    ("sprint", "SHIFT"),
    ("confirm", "ENTER"),
    ("jump", "SPACE"),
    ("handbrake", "SPACE"),
    ("reload", "R"),
    ("cancel", "BACKSPACE"),
    ("enter_vehicle", "F"),
    ("interact", "E"),
    ("weapon_wheel", "TAB"),
    ("cover", "Q"),
    ("crouch", "CTRL"),
    ("look_behind", "C"),
    ("focus", "CAPSLOCK"),
    ("view", "V"),
    ("menu", "ESC"),
    ("pause", "P"),
    ("map", "M"),
    ("aim_key", "Z"),
    ("shoot_key", "X"),
    ("dpad_up", "UP"),
    ("dpad_down", "DOWN"),
    ("dpad_left", "LEFT"),
    ("dpad_right", "RIGHT"),
];

/// Settings that match what the player types in the search box, by larp-more-better's own search.
pub(crate) fn search(query: &str) -> Vec<&'static str> {
    search_settings(query.trim(), true, SurfaceFilter::Launcher).iter().map(|hit| hit.key()).collect()
}

/// A folder or file the player picked for `Action::Pick…`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Picked {
    Game,
    NativeSource,
    NativeInstall,
    Sm86,
    Cache,
    Preset,
    Unlocker,
    Mods,
    Vise,
}

/// "Balanced RR · 2× FG", from the preset itself.
fn amer_about(preset: &Preset) -> String {
    let row = |key: &str| (&ROWS[rows::index(key)], ROWS[rows::index(key)].value(&preset.settings));
    let ((mode, quality), (fg, frames)) = (row("upscaler_mode"), row("fg_multiplier"));
    let rr = if row("ray_reconstruction").1 == "on" { " RR" } else { "" };
    let frames = if frames == "off" { String::new() } else { format!(" · {} FG", fg.label(&frames)) };
    format!("{}{rr}{frames}", mode.label(&quality))
}

impl AppState {
    pub(crate) fn amer_catalogue(&self) -> Value {
        let mut out = catalogue();
        out["root"] = json!(self.root);
        out
    }

    /// Everything the window shows, as data. Cheap enough to compare after each step.
    pub(crate) fn amer_state(&self) -> Value {
        let page = match self.page {
            Page::Setup(step) => json!(format!("setup{step}")),
            Page::Crash => json!("crash"),
            page => json!(NAMES.iter().find(|(_, p)| *p == page).map(|(name, _)| *name)),
        };
        let update = self.update.as_ref().map(|u| {
            json!({ "tag": u.tag, "version": u.version, "preview": u.notes_preview(160), "download": u.has_download(),
                "dismissed": self.update_dismissed })
        });
        json!({
            "page": page,
            "version": updater::format_display_version(&self.version),
            "live": self.live(),
            "writable": self.writable(),
            "gameRunning": self.game_running,
            "busy": self.amer_busy(),
            "toast": self.amer_toast(),
            "confirm": self.amer_confirm(),
            "smartOffer": self.smart_offer,
            "native": self.amer_native(),
            "banners": self.notices().iter().chain(&self.banners()).map(|b| json!({
                "text": b.text,
                "alert": b.alert(),
                "buttons": b.buttons.iter().map(|(id, label)| button(*id, *label)).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "game": self.game.as_ref().map(|g| g.parent().unwrap_or(g)),
            "titles": self.titles,
            "home": self.amer_home(),
            "health": self.amer_health(),
            "settings": self.amer_settings(),
            "guards": self.amer_guards(),
            "mfg": self.amer_mfg(),
            "sm86": self.amer_sm86(),
            "largePages": self.amer_large_pages(),
            "updates": {
                "status": self.update_status_line(),
                "checking": self.update_job.is_some(),
                "update": update,
                "rollback": self.rollback.as_ref().map(|r| if r.from_version.is_empty() {
                    "Roll back previous update".to_owned()
                } else {
                    format!("Roll back to {}", updater::format_display_version(&r.from_version))
                }),
            },
            "tools": self.amer_tools(),
            "shader": self.amer_shader(),
            "snapshots": {
                "items": self.snapshots.iter().enumerate().skip(self.offset).take(PAGE_SIZE).map(|(i, s)| json!({
                    "id": RESTORE + (i - self.offset) as u32,
                    "time": s.display_time,
                    "summary": if s.summary.trim().is_empty() { "Settings saved" } else { s.summary.as_str() },
                })).collect::<Vec<_>>(),
                "newer": self.offset > 0,
                "older": self.offset + PAGE_SIZE < self.snapshots.len(),
            },
            "mods": self.amer_mods(),
            "achievements": self.amer_achievements(),
            "launch": self.amer_launch(),
            "crash": self.amer_crash(),
            "setup": {
                "gpu": self.hw.gpu,
                "vram": self.hw.dedicated_mib,
                "display": self.hw.monitor,
                "steam": self.first_steam,
                "done": self.cfg.meta.setup_done,
            },
        })
    }

    fn amer_busy(&self) -> Value {
        let Some(task) = &self.task else { return Value::Null };
        if let Some(progress) = &task.update_progress {
            let progress = progress.lock().map(|p| p.clone()).unwrap_or_default();
            let cancel = task.cancel.as_ref().is_some_and(updater::CancelToken::can_cancel) && !task.canceling();
            let label = if task.canceling() { "Canceling…".into() } else { progress.summary() };
            return json!({ "label": label, "fraction": progress.fraction(), "cancel": cancel });
        }
        let percent = task.progress.load(Ordering::Relaxed);
        json!({ "label": task.label, "fraction": (percent > 0).then_some(percent.min(100) as f32 / 100.) })
    }

    fn amer_toast(&self) -> Value {
        // A question whether to delete something is asked in a dialog instead.
        if self.message.is_empty() || self.now() >= self.until || self.confirm.is_some() {
            return Value::Null;
        }
        json!({ "text": self.message, "undo": self.undo.is_some(), "until": (self.until * 1000.) as u64 })
    }

    /// What the launcher asks to confirm, in its own words: "delete Weather.asi".
    fn amer_confirm(&self) -> Option<String> {
        self.confirm.as_ref()?;
        let words = self.message.split(" · ").next().unwrap_or_default();
        Some(words.split_once(" again to ").map_or(words, |(_, effect)| effect).to_owned())
    }

    /// Native Setup, where larp-more-better 0.9 makes the game's files on the player's PC.
    fn amer_native(&self) -> Value {
        let s = &self.native_setup;
        if self.native_backend.is_none() {
            return Value::Null;
        }
        let action = match s.primary_action() {
            Some(SetupUiAction::MoveInstall(_)) => Some(("nativeMove", "Use the suggested folder")),
            Some(SetupUiAction::Play) => Some(("nativePlay", "Play")),
            Some(SetupUiAction::BakeTextures) if s.texture_packs_done > 0 => Some(("nativeBake", "Continue texture packs")),
            Some(SetupUiAction::BakeTextures) => Some(("nativeBake", "Make texture packs")),
            Some(SetupUiAction::RetrySetup) => Some(("nativeRetry", "Try again")),
            Some(SetupUiAction::ResumeSetup) => Some(("nativeResume", "Continue")),
            Some(SetupUiAction::StartSetup) => Some(("nativeStart", "Prepare to play")),
            Some(SetupUiAction::CancelSetup) => Some(("nativeCancel", if s.baking_textures { "Pause" } else { "Stop" })),
            _ => None,
        };
        let stage = |row: &SetupStageRow| {
            let (state, fraction) = match &row.status {
                SetupStageStatus::Pending => ("waiting", None),
                SetupStageStatus::Resumable { done, total } => ("paused", launching::progress_fraction(*done, *total)),
                SetupStageStatus::Running { done, total, .. } => ("running", launching::progress_fraction(*done, *total)),
                SetupStageStatus::Done { .. } | SetupStageStatus::Skipped { .. } => ("done", None),
                SetupStageStatus::Failed { .. } => ("failed", None),
            };
            json!({ "title": s.stage_title(row), "text": s.stage_subtitle(row), "badge": row.status.badge_text(), "state": state, "fraction": fraction })
        };
        json!({
            "phase": format!("{:?}", s.phase()).to_lowercase(),
            "ready": s.ready_to_play,
            // Not after an update from v0.8: until this is done, that version's game still starts.
            "needed": self.native_install() && !s.ready_to_play,
            "running": s.running,
            "canceling": s.canceling,
            "source": s.source_dir,
            "sourceReady": s.source_status.is_ready(),
            "sourceLabel": s.source_status.pill_label(),
            "sourceText": s.source_status.detail(),
            "install": s.install_dir.as_ref().unwrap_or(&self.root),
            "insideSource": s.install_is_inside_source(),
            "space": s.free_space_text(),
            "spaceOk": s.scanning || s.has_sufficient_space(),
            "disk": s.filesystem_name,
            "stages": s.stages.iter().map(stage).collect::<Vec<_>>(),
            "packs": [s.texture_packs_done, s.texture_packs_total],
            "packsText": s.texture_progress_text(),
            "shaders": { "mode": s.shader_mode.label(), "about": s.shader_mode.subtitle(),
                "can": s.shader_baker_available && !s.running && !s.scanning,
                "baked": s.shader_mode == ShaderSetupMode::LocalBaker },
            "now": s.current_item,
            "elapsed": s.elapsed_text(),
            "error": s.callout_error(),
            "blocked": (s.phase() == SetupPhase::Blocked).then(|| s.blocked_summary()).flatten(),
            "checks": s.capabilities.iter().map(|c| json!({
                "title": c.label,
                "text": if c.level == CapabilityLevel::Ready { &c.summary } else { &c.remediation },
                "level": format!("{:?}", c.level).to_lowercase(),
            })).collect::<Vec<_>>(),
            "action": action.map(|(name, label)| json!({ "do": name, "label": label })),
            "canLeave": self.can_leave_native_setup(),
        })
    }

    fn amer_home(&self) -> Value {
        let (selected, recommended) = (self.selected(), self.recommended());
        let presets: Vec<Value> = self
            .presets
            .iter()
            .enumerate()
            .map(|(i, preset)| {
                let built_in = i < BUILTIN_PRESETS.len();
                json!({
                    "id": TEMPLATE + i as u32,
                    "name": preset_library::display_name(&preset.name),
                    "about": if built_in { amer_about(preset) } else { "Your preset".into() },
                    "builtIn": built_in,
                    "selected": selected == Some(i),
                    "recommended": recommended == i,
                })
            })
            .collect();
        json!({
            "preset": self.subtitle(),
            "presets": presets,
            "presetNotice": self.preset_notice,
            "inSteam": self.installed,
        })
    }

    fn amer_health(&self) -> Value {
        let Some(report) = &self.health else {
            return json!({ "checking": self.health_job.is_some() || self.probe.is_some() });
        };
        let mut checks: Vec<_> = report.checks.iter().collect();
        checks.sort_by_key(|c| match c.severity {
            preflight::HealthSeverity::Critical => 0,
            preflight::HealthSeverity::Warning => 1,
            preflight::HealthSeverity::Tip => 2,
            preflight::HealthSeverity::Ok => 3,
        });
        json!({
            "checking": self.health_job.is_some(),
            "issues": report.issue_count(),
            "checks": checks.iter().map(|c| {
                let ok = c.severity == preflight::HealthSeverity::Ok;
                let buttons = match c.id.as_str() {
                    _ if ok => vec![],
                    "nvidia.shader_heap" => vec![button(HEAP, "Fix")],
                    "windows.developer_mode" => vec![button(DEVELOPER, "Open settings")],
                    "windows.power_plan" => vec![button(POWER_SETTINGS, "Open settings")],
                    "system.pagefile" if c.severity == preflight::HealthSeverity::Warning => {
                        vec![button(PAGEFILE, "Fix pagefile (Admin)"), button(PAGEFILE_SETTINGS, "Manual")]
                    }
                    _ => vec![],
                };
                json!({ "id": c.id, "title": c.title, "detail": c.detail, "severity": c.severity, "buttons": buttons })
            }).collect::<Vec<_>>(),
        })
    }

    /// Each setting as `[value, label, enabled, note]`.
    fn amer_settings(&self) -> Value {
        let rows: serde_json::Map<String, Value> = ROWS
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let value = row.value(&self.settings);
                (row.key.into(), json!([value, self.value_label(i), self.enabled(i), self.row_badge(i)]))
            })
            .collect();
        let bindings: serde_json::Map<String, Value> =
            self.cfg.controls.bindings.iter().map(|(k, v)| (k.to_ascii_lowercase(), json!(v))).collect();
        json!({
            "rows": rows,
            "monitors": self.choices(rows::index("monitor")),
            "bindings": bindings,
            "keysPreset": self.cfg.controls.preset,
        })
    }

    /// Settings that do not work together, with their one-click fixes, under the row they are about.
    fn amer_guards(&self) -> Vec<Value> {
        let row = |id: &str| ROWS.iter().find(|r| Self::guard_for_row(r.key).contains(&id)).map(|r| r.key);
        self.guardrails
            .iter()
            .enumerate()
            .map(|(g, guard)| {
                let fixes = guard.fixes.iter().take(4).enumerate();
                json!({
                    "row": row(&guard.id),
                    "title": guard.title,
                    "detail": guard.detail,
                    "severity": format!("{:?}", guard.severity).to_lowercase(),
                    "buttons": fixes.map(|(f, fix)| button(GUARD + (g * 4 + f) as u32, &*fix.label)).collect::<Vec<_>>(),
                })
            })
            .collect()
    }

    fn amer_mfg(&self) -> Value {
        if !self.mfg_controls_visible() {
            return Value::Null;
        }
        let installed: Vec<_> = mfg_unlocker::installed_mfg_unlockers(&self.root).collect();
        json!({ "installed": installed, "download": mfg_unlocker::DOWNLOAD_LABEL,
            "enabled": self.writable() && !self.busy() })
    }

    fn amer_sm86(&self) -> Value {
        if !self.sm86_controls_visible() {
            return Value::Null;
        }
        json!({ "installed": sm86_fg::is_installed(&self.root), "enabled": self.ensure_sm86_allowed().is_ok() })
    }

    fn amer_large_pages(&self) -> Value {
        use large_pages::LargePageStatus as Status;
        let (state, text) = match (&self.large_pages, &self.large_pages_note) {
            (Status::Available, _) => ("on", "2 MB Large Pages: Active".into()),
            (_, Some(LargePageNotice::EnabledNeedsSignOut)) => {
                ("on", "Enabled. Sign out of Windows or restart it once to activate.".into())
            }
            (_, Some(LargePageNotice::GrantedRebootAndRunAsAdmin)) => (
                "on",
                "Granted. Restart Windows once, then start the launcher as administrator (or use a standard Windows account).".into(),
            ),
            (_, Some(LargePageNotice::Canceled)) => ("offer", "Canceled. Nothing was changed.".into()),
            (_, Some(LargePageNotice::Error(error))) => ("offer", error.clone()),
            (Status::FilteredAdminToken, None) => (
                "offer",
                "A small CPU gain (about 1 to 2% FPS) from 2 MB memory pages. On an administrator account the game must then be started as administrator.".to_owned(),
            ),
            (Status::NeedsPrivilege, None) => (
                "offer",
                "A small CPU gain (about 1 to 2% FPS, steadier lows) from 2 MB memory pages. Windows asks for permission once, then sign out or restart.".to_owned(),
            ),
            _ => return Value::Null,
        };
        json!({ "state": state, "text": text })
    }

    fn amer_tools(&self) -> Value {
        json!({
            "heap": self.heap_line(),
            "steam": if self.installed { "Already in Steam. Add again" }
                else if self.steam.is_empty() { "Sign in to Steam once first" } else { "Shortcut with artwork" },
            "steamAccounts": self.steam.len(),
            "steamAccount": self.account + 1,
            "closeSteam": self.close_steam,
            "includeSave": self.include_save,
            "customExe": self.cfg.launcher.allow_custom_binary,
            "lastReport": self.last_report,
        })
    }

    fn amer_shader(&self) -> Value {
        let clean = self.cleanup.label(false).map(|label| button(CLEAN, label));
        let old = clean.or_else(|| {
            let name = self.old_cache()?.file_name()?.to_string_lossy().into_owned();
            Some(button(OLD_CACHE, format!("Delete old shader cache · {name}")))
        });
        json!({
            "dir": self.cache_dir(),
            "size": if self.cache_bytes > 0 { legacy_cache::readable(self.cache_bytes) } else { "Empty".into() },
            "portable": self.is_portable_cache(),
            "custom": !self.cfg.meta.cache_dir.trim().is_empty(),
            "old": old,
        })
    }

    fn amer_mods(&self) -> Value {
        let inv = &self.mod_inv;
        let (state, version) = match &inv.vise {
            ViseStatus::NotInstalled => ("none", None),
            ViseStatus::Active { version } => ("active", Some(version)),
            ViseStatus::Paused { version } => ("paused", Some(version)),
            ViseStatus::ForeignProxy => ("foreign", None),
        };
        let newer = self.vise_latest.as_ref().map(|r| &r.version).filter(|v| version.is_some_and(|own| own != *v));
        json!({
            "clean": self.cfg.mods.clean_launch,
            "active": inv.active_count(),
            "anyActive": inv.mods_active(false),
            "vise": { "state": state, "version": version, "newer": newer, "menu": inv.vise_menu_enabled,
                "rollback": inv.vise_rollback_version },
            "items": inv.mods.iter().enumerate().map(|(i, m)| json!({
                "id": MOD_ITEM_BASE + i as u32 * 4,
                "name": m.name,
                "kind": m.kind.pill(),
                "filter": ModFilter::ALL.iter().skip(1).find(|f| f.matches(m.kind)).map(|f| f.label()),
                "enabled": m.enabled,
                "folder": m.display_dir,
                "about": m.description,
                "size": m.size_bytes,
                "files": m.file_count,
                "protected": m.protected,
                "shadowed": m.shadowed_by.is_some(),
            })).collect::<Vec<_>>(),
            "filters": ModFilter::ALL.iter().map(|f| f.label()).collect::<Vec<_>>(),
            "conflicts": inv.conflicts.iter().enumerate().map(|(i, c)| json!({
                "title": c.title,
                "detail": c.detail,
                "severity": format!("{:?}", c.severity).to_lowercase(),
                "buttons": c.fix.as_ref().and(c.fix_label.as_ref())
                    .map(|label| button(MOD_CONFLICT_FIX + i as u32, label.as_str())).into_iter().collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
    }

    fn amer_achievements(&self) -> Value {
        let (ach, cfg) = (&self.achievements, &self.cfg.achievements);
        let s = &ach.summary;
        let mut out = json!({
            "enabled": cfg.enabled,
            "unlocked": s.base_unlocked,
            "total": s.base_total,
            "score": s.gamerscore,
            "maxScore": s.max_gamerscore,
            "percent": s.percent(),
        });
        if self.page != Page::Achievements {
            return out;
        }
        out["options"] = json!({
            "toasts": achievements_view::toasts_label(&cfg.toasts),
            "sound": cfg.sound,
            "volume": cfg.volume,
            "position": achievements_view::position_label(&cfg.position),
            "secrets": cfg.hide_secrets,
            "progress": cfg.progress_toasts,
        });
        out["items"] = ach
            .items
            .iter()
            .map(|item| {
                let secret = item.def.hidden && cfg.hide_secrets && !item.unlocked();
                json!({
                    "title": if secret { "Secret achievement" } else { item.def.title.as_str() },
                    "about": if secret { "Hidden until unlocked." } else { item.def.description.as_str() },
                    "tier": item.def.tier.label(),
                    "score": item.def.gamerscore,
                    "unlocked": item.unlocked(),
                    "percent": item.percent,
                    "status": item.status_text(s.base_unlocked),
                })
            })
            .collect();
        out
    }

    fn amer_launch(&self) -> Value {
        let Some(l) = &self.launch else { return Value::Null };
        json!({
            "phase": self.carry_status().filter(|_| l.progress.is_none()).unwrap_or_else(|| l.phase()),
            "fraction": l.fraction(),
            "message": l.progress.as_ref().map(|p| p.message.clone()),
            "canceled": l.canceled,
        })
    }

    fn amer_crash(&self) -> Value {
        let Some(diag) = &self.crash else { return Value::Null };
        json!({
            "title": diag.title,
            "summary": diag.summary,
            "code": diag.code_hex,
            "shaders": diag.faulting_pipelines,
            "buttons": self.crash_fixes().iter().enumerate().map(|(i, fix)| json!({
                "id": CRASH + i as u32, "label": fix.label(), "primary": fix.recommended(diag),
            })).collect::<Vec<_>>(),
        })
    }

    // ---- what the player does ----

    pub(crate) fn amer_page(&mut self, name: &str) -> Result<()> {
        let page = NAMES.iter().find(|(n, _)| *n == name).map(|(_, p)| *p).context("Unknown page")?;
        ensure!(self.launch.is_none() && page != Page::Launching, "The game is starting");
        if !self.external {
            self.flush()?;
        }
        self.confirm = None;
        match page {
            // As larp-more-better leaves Native Setup: not while it works, and back to the source that is ready.
            Page::Home if self.page == Page::NativeSetup && self.can_leave_native_setup() => self.leave_native_setup(),
            Page::Snapshots => self.activate(HISTORY, 1, None).map(drop),
            Page::NativeSetup => self.show_native_setup(false),
            // The tabs are free until the first setup is done, as Play leads back to it.
            page => {
                self.goto(page);
                Ok(())
            }
        }
    }

    /// `sure`: the player already said yes in a dialog, so the launcher does not ask a second time.
    pub(crate) fn amer_activate(&mut self, id: u32, dir: i32, sure: bool) -> Result<Action> {
        // A snapshot button counts from the page of snapshots it is on; everything else is as larp-more-better has it.
        self.mode = InputMode::Pointer;
        if (ROW..TITLE).contains(&id) {
            bail!("Unknown button");
        }
        if sure && let Some(action) = self.destructive_action(id) {
            let mut asked = PendingConfirm::new(action);
            let long_ago = Instant::now().checked_sub(feedback::confirm_dwell() + Duration::from_millis(50));
            asked.armed = long_ago.unwrap_or(asked.armed);
            self.confirm = Some(asked);
        }
        if (TEMPLATE..TEMPLATE + self.presets.len() as u32).contains(&id) {
            self.preset((id - TEMPLATE) as usize)?;
            return Ok(Action::None);
        }
        self.activate(id, dir, None)
    }

    /// The player closed a question without an answer.
    pub(crate) fn amer_dismiss(&mut self) {
        self.confirm = None;
        self.until = 0.;
        if self.smart_offer {
            self.set_smart_offer(false);
        }
    }

    pub(crate) fn amer_set(&mut self, key: &str, value: &str) -> Result<()> {
        let i = ROWS.iter().position(|row| row.key == key).context("Unknown setting")?;
        ensure!(self.enabled(i), "This setting cannot be changed now");
        ensure!(ROWS[i].accepts(value), "Enter a valid value for {}", ROWS[i].title);
        self.set_row(i, value)
    }

    /// Several settings back to their defaults, as one change that Undo takes back.
    pub(crate) fn amer_reset(&mut self, keys: &[String]) -> Result<()> {
        let rows: Vec<_> = (0..ROWS.len())
            .filter(|&i| keys.iter().any(|k| k == ROWS[i].key) && self.enabled(i))
            .filter(|&i| !matches!(ROWS[i].kind, Kind::Preset))
            .filter(|&i| ROWS[i].accepts(ROWS[i].default()))
            .collect();
        ensure!(!rows.is_empty(), "Nothing to reset");
        self.save_now("Settings reset", |cfg| {
            rows.iter().for_each(|&i| ROWS[i].set(cfg, ROWS[i].default()));
            Ok(())
        })
    }

    /// The keyboard keys of one action; empty for the runner's own.
    pub(crate) fn amer_bind(&mut self, action: &str, keys: &str) -> Result<()> {
        let plain = |s: &str, extra: &[u8]| {
            s.len() <= 80 && s.bytes().all(|b| b.is_ascii_alphanumeric() || extra.contains(&b))
        };
        ensure!(!action.is_empty() && plain(action, b"_"), "Unknown action");
        ensure!(plain(keys, b", _-=.;/[]\\`'+*"), "Unknown key");
        self.save_now(&format!("{} · {}", action.replace('_', " "), if keys.is_empty() { "default" } else { keys }), |cfg| {
            cfg.set_control_binding(action, keys);
            Ok(())
        })
    }

    pub(crate) fn amer_keys_preset(&mut self, name: &str) -> Result<()> {
        self.save_now(&format!("Keyboard layout · {name}"), |cfg| {
            cfg.apply_controls_preset(name);
            Ok(())
        })
    }

    pub(crate) fn amer_picked(&mut self, what: Picked, paths: Vec<PathBuf>) -> Result<Action> {
        if what == Picked::Mods {
            return self.import_mods(paths).map(|()| Action::None);
        }
        let path = paths.into_iter().next().context("Nothing chosen")?;
        if what == Picked::NativeInstall {
            return self.choose_native_install(&path);
        }
        match what {
            Picked::Game => self.choose(path),
            Picked::NativeSource => self.choose_native_source(path),
            Picked::Sm86 => self.install_sm86_file(path),
            Picked::Cache => self.choose_cache_dir(path),
            Picked::Preset => self.import_preset_file(path),
            Picked::Unlocker => self.install_mfg_unlocker_file(path),
            Picked::Vise => self.install_vise_zip(path),
            Picked::Mods | Picked::NativeInstall => Ok(()),
        }
        .map(|()| Action::None)
    }

    /// Refused while the game, or an operation that writes files, is running.
    pub(crate) fn amer_idle(&mut self) -> Result<()> {
        ensure!(!self.busy(), "Wait for the current operation");
        self.flush()?;
        self.require_settings_writer()
    }

    pub(crate) fn amer_game_dir(&self) -> Option<PathBuf> {
        self.game.as_ref().and_then(|g| g.parent()).map(Path::to_owned)
    }

    pub(crate) fn amer_config(&self) -> (LmbConfig, PathBuf) {
        (self.cfg.clone(), self.cache_dir())
    }

    pub(crate) fn amer_http(&self) -> Http {
        self.http.clone()
    }

    pub(crate) fn amer_vise(&self) -> bool {
        self.mod_inv.vise_installed()
    }

    pub(crate) fn amer_refresh(&mut self) {
        self.refresh_mods();
        self.recheck();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open() -> (tempfile::TempDir, AppState) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(root.join("bin/larp.exe"), b"fixture").unwrap();
        let version = env!("CARGO_PKG_VERSION");
        fs::write(root.join("bin/version.json"), format!(r#"{{"version":"{version}"}}"#)).unwrap();
        let app = AppState::open(&root, root.join("art"), true).unwrap();
        (temp, app)
    }

    #[test]
    fn amer_shows_every_setting_and_can_change_it() {
        let (_temp, mut app) = open();
        assert!(app.live() && app.writable(), "{:?}", app.banner);
        let catalogue = app.amer_catalogue();
        let state = app.amer_state();
        let rows = catalogue["rows"].as_array().unwrap();
        assert!(rows.len() > 100);
        for row in rows {
            let key = row["key"].as_str().unwrap();
            assert_eq!(state["settings"]["rows"][key].as_array().map(Vec::len), Some(4), "{key}");
        }
        assert_eq!(catalogue["pages"].as_array().unwrap().len(), PAGES.len());
        app.amer_set("motion_blur", "off").unwrap();
        app.flush().unwrap();
        assert_eq!(app.amer_state()["settings"]["rows"]["motion_blur"][0], "off");
        assert!(fs::read_to_string(app.root().join("lmb.toml")).unwrap().contains("motion_blur"));
        assert!(app.amer_set("motion_blur", "maybe").is_err());
        assert!(app.amer_set("no_such_setting", "on").is_err());
    }

    #[test]
    fn amer_never_takes_its_own_programs_for_the_game() {
        let (_temp, app) = open();
        for name in ["Amer-LARP.exe", "Uninstall.exe", ".lmb-update-helper.exe"] {
            fs::write(app.root.join(name), b"fixture").unwrap();
            assert_eq!(discover::resolve_executable(&app.root), None, "{name}");
            fs::remove_file(app.root.join(name)).unwrap();
        }
        let game = app.root.join("title.exe");
        fs::write(&game, b"fixture").unwrap();
        assert_eq!(discover::resolve_executable(&app.root), Some(game));
    }

    #[test]
    fn amer_every_named_button_reaches_the_launcher() {
        // A button whose number a new larp-more-better moved would run something else.
        let mut seen = std::collections::HashSet::new();
        for (name, id) in IDS {
            assert!(seen.insert(*id), "{name}");
            assert!(!(ROW..TITLE).contains(id), "{name}");
        }
        let (_temp, mut app) = open();
        for (name, page) in NAMES.iter().filter(|(_, p)| !matches!(p, Page::Launching | Page::NativeSetup)) {
            app.amer_page(name).unwrap();
            assert_eq!(app.page, *page, "{name}");
            assert_eq!(app.amer_state()["page"], *name);
        }
        assert!(app.amer_page("launching").is_err());
    }

    /// larp-more-better's package from v0.9 on: the game is not made yet.
    fn open_native() -> (tempfile::TempDir, AppState) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::write(root.join("tools/larp-convert.exe"), b"fixture").unwrap();
        let app = AppState::open(&root, root.join("art"), true).unwrap();
        (temp, app)
    }

    #[test]
    fn amer_shows_native_setup_until_the_game_is_made() {
        let (_temp, mut app) = open_native();
        app.amer_page("native").unwrap();
        let state = app.amer_state();
        assert_eq!(state["page"], "native");
        assert_eq!((&state["native"]["ready"], &state["native"]["needed"]), (&json!(false), &json!(true)));
        assert_eq!(state["native"]["stages"].as_array().map(Vec::len), Some(4));
        // Updated from v0.8: its game is still there, and still starts.
        let (_temp, app) = open_native();
        fs::create_dir_all(app.root.join("bin")).unwrap();
        fs::write(app.root.join("bin/larp.exe"), b"fixture").unwrap();
        fs::write(app.root.join("bin/version.json"), r#"{"version":"0.8.1"}"#).unwrap();
        let app = AppState::open(app.root(), app.root().join("art"), true).unwrap();
        assert_eq!(app.amer_state()["native"]["needed"], false);
        let (_temp, app) = open();
        assert!(app.amer_state()["native"].is_null(), "a v0.8 installation has no Native Setup");
    }

    #[test]
    fn amer_keys_are_saved_where_the_runner_reads_them() {
        let (_temp, mut app) = open();
        app.amer_bind("jump", "J, MOUSE4").unwrap();
        let state = app.amer_state();
        assert_eq!(state["settings"]["bindings"]["jump"], "J, MOUSE4");
        assert_eq!(state["settings"]["keysPreset"], "custom");
        let saved = store::load_lmb(app.root()).unwrap();
        assert_eq!(saved.controls.bindings.get("jump").map(String::as_str), Some("J, MOUSE4"));
        assert!(app.amer_bind("jump", "J\"\n[x]").is_err());
        app.amer_keys_preset("classic").unwrap();
        assert_eq!(app.amer_state()["settings"]["bindings"]["jump"], "MOUSE3, B");
    }

    #[test]
    fn amer_presets_and_reset_can_be_undone() {
        let (_temp, mut app) = open();
        let state = app.amer_state();
        let presets = state["home"]["presets"].as_array().unwrap();
        assert!(presets.len() >= 5);
        app.amer_activate(presets[2]["id"].as_u64().unwrap() as u32, 1, false).unwrap();
        assert_eq!(app.amer_state()["home"]["presets"][2]["selected"], true);
        let before = app.amer_state()["settings"].clone();
        app.amer_set("vignette", "off").unwrap();
        app.flush().unwrap();
        app.amer_reset(&["vignette".into()]).unwrap();
        assert_eq!(app.amer_state()["settings"]["rows"]["vignette"], before["rows"]["vignette"]);
    }

    /// Writes what the window gets to `AMER_DUMP`, for scripts/larp/mockup.
    #[test]
    fn amer_dump_for_the_mockup() {
        let Some(out) = std::env::var_os("AMER_DUMP") else { return };
        let (_temp, mut app) = open();
        app.hw = discover::Hardware {
            ram_mib: 32_768,
            gpu: Some("NVIDIA GeForce RTX 4070".into()),
            vendor: Some(0x10de),
            dedicated_mib: Some(12_282),
            monitor: Some("Primary".into()),
            refresh: Some(165),
            resolution: Some("2560x1440".into()),
            driver_version: Some("621.47".into()),
            gpu_arch: Some("ada".into()),
            pagefile_mib: Some(49_152),
            hags_enabled: Some(true),
            is_windows_11_or_newer: true,
            ..Default::default()
        };
        for (path, body) in [
            ("mods/d3d12-tweaks.dll.disabled", "dll"),
            ("bin/scripts/sprint.luau", "script"),
            ("bin/plugins/weather.asi", "asi"),
        ] {
            let path = app.root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        }
        app.preset(0).unwrap();
        app.amer_set("motion_blur", "off").unwrap();
        app.cfg.achievements.hide_secrets = false;
        app.pending = Some(Instant::now());
        app.flush().unwrap();
        app.health = preflight::run_health_checks(&app.root, &app.cfg, &app.hw, Some(512), None).ok();
        app.recheck();
        app.snapshots = store::list_snapshots(&app.root).unwrap();
        app.goto(Page::Achievements);
        let (_native, mut native) = open_native();
        native.native_setup.scanning = false;
        let dump = json!({ "catalogue": app.amer_catalogue(), "state": app.amer_state(), "native": native.amer_native() });
        fs::write(out, dump.to_string()).unwrap();
    }
}
