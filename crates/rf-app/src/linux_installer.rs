use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use velopack::{UpdateCheck, UpdateManager, VelopackApp};

pub const UPDATES_ENABLED: bool = true;
pub const PROMOTIONS_ENABLED: bool = false;
pub const APP_ID: &str = "kirifiles";
pub const REPO: &str = "https://github.com/xemoll/kirifiles";
pub const DONATE: &str = "https://www.buymeacoffee.com/ozerguzel";
pub const IMPORTANT_MARK: &str = "<!-- kirifiles: important -->";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    NotInstalled,
    Store,
    StoreUpdate,
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Downloading(String, u8),
    Preparing(String),
    Ready(String),
    Failed(String),
}

static STATE: Mutex<State> = Mutex::new(State::NotInstalled);
static OPERATION: Mutex<()> = Mutex::new(());
static READY_SINCE: Mutex<Option<Instant>> = Mutex::new(None);

pub fn window_app_id() -> &'static str { APP_ID }
pub fn version() -> String { env!("CARGO_PKG_VERSION").to_string() }
pub fn version_full() -> String { format!("{}-linux · {}", version(), env!("KIRI_FILES_COMMIT")) }
pub fn set_update_channel(_channel: crate::settings::UpdateChannel) {}
pub fn is_beta(version: &str) -> bool { version.split('+').next().unwrap_or(version).contains('-') }
pub fn is_important(_version: &str) -> bool { false }
pub fn ready_since() -> Option<Instant> { *READY_SINCE.lock().unwrap_or_else(PoisonError::into_inner) }
pub fn state() -> State { STATE.lock().unwrap_or_else(PoisonError::into_inner).clone() }
pub fn busy() -> bool { matches!(state(), State::Checking | State::Downloading(..) | State::Preparing(_)) }

fn set(state: State) {
    if matches!(&state, State::Ready(_)) {
        READY_SINCE.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(Instant::now);
    }
    *STATE.lock().unwrap_or_else(PoisonError::into_inner) = state;
}

fn manager() -> Option<UpdateManager> {
    UpdateManager::new(velopack::sources::GithubSource::new(REPO, None, false), None, None).ok()
}

pub fn startup() {
    VelopackApp::build().set_auto_apply_on_startup(false).run();
}

fn progress_state(version: &str, value: i16) -> State {
    if value == velopack::PROGRESS_PREPARING {
        State::Preparing(version.to_owned())
    } else {
        State::Downloading(version.to_owned(), value.clamp(0, 100) as u8)
    }
}

pub fn check(download: bool) {
    let Ok(_operation) = OPERATION.try_lock() else { return };
    let Some(manager) = manager() else {
        set(State::NotInstalled);
        return;
    };
    set(State::Checking);
    match manager.check_for_updates() {
        Ok(UpdateCheck::UpdateAvailable(info)) => {
            let version = info.TargetFullRelease.Version.clone();
            if !download {
                set(State::Available(version));
                return;
            }
            set(State::Downloading(version.clone(), 0));
            let (sender, receiver) = std::sync::mpsc::channel();
            let progress_version = version.clone();
            let progress = std::thread::spawn(move || {
                for value in receiver {
                    set(progress_state(&progress_version, value));
                }
            });
            let result = manager.download_updates(&info, Some(sender));
            let _ = progress.join();
            match result {
                Ok(()) => set(State::Ready(version)),
                Err(error) => set(State::Failed(error.to_string())),
            }
        }
        Ok(_) => match manager.get_update_pending_restart() {
            Some(asset) => set(State::Ready(asset.Version)),
            None => set(State::UpToDate),
        },
        Err(error) => set(State::Failed(error.to_string())),
    }
}

pub fn download_available() { check(true); }

pub async fn redraw_while_busy(cx: &mut gpui::AsyncApp) {
    cx.background_executor().timer(Duration::from_millis(50)).await;
    while busy() {
        cx.update(|cx| cx.refresh_windows());
        cx.background_executor().timer(Duration::from_millis(150)).await;
    }
    cx.update(|cx| cx.refresh_windows());
}

pub fn spawn_checks(cx: &mut gpui::App, changed: impl Fn(&mut gpui::App) + 'static) {
    if std::env::var_os("KIRI_FILES_CONFIG_DIR").is_some() { return; }
    cx.spawn(async move |cx| {
        let installed = cx.background_executor().spawn(async {
            match manager() {
                Some(manager) => {
                    set(manager.get_update_pending_restart().map(|asset| State::Ready(asset.Version)).unwrap_or(State::Idle));
                    true
                }
                None => false,
            }
        }).await;
        if !installed { return; }
        cx.update(|cx| changed(cx));
        let mut wait = Duration::from_secs(30);
        loop {
            cx.background_executor().timer(wait).await;
            wait = Duration::from_secs(2 * 3600);
            if !cx.update(|cx| cx.global::<crate::settings::Settings>().auto_update) { continue; }
            let run = cx.background_executor().spawn(async { check(true) });
            redraw_while_busy(cx).await;
            run.await;
            cx.update(|cx| changed(cx));
        }
    }).detach();
}

pub fn restart_to_update_saving(cx: &mut gpui::App) {
    cx.defer(|cx| {
        crate::workspace::save_all_sessions(cx);
        crate::restart_windows::remember(cx);
        std::thread::spawn(|| {
            restart_to_update();
            crate::restart_windows::forget();
        });
    });
}

pub fn restart_to_update() {
    let Ok(_operation) = OPERATION.try_lock() else { return };
    let Some(manager) = manager() else { return };
    let Some(asset) = manager.get_update_pending_restart() else { return };
    match manager.wait_exit_then_apply_updates(&asset, true, true, Vec::<String>::new()) {
        Ok(()) => {
            rf_linux::handover::GATE.leave_now();
            crate::end_after_pdf(0);
            std::process::exit(0);
        }
        Err(error) => set(State::Failed(error.to_string())),
    }
}

pub fn count_start(_cx: &mut gpui::App) {}
pub fn count_window_from_none(_cx: &mut gpui::App) {}
pub fn ask_first_start(_cx: &mut gpui::App) {}
pub fn donate_due(_settings: &crate::settings::Settings) -> bool { false }
pub fn star_due(_settings: &crate::settings::Settings) -> bool { false }
pub fn donate_answered(_settings: &mut crate::settings::Settings, _donated: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_handles_preparation_and_clamps_percent() {
        assert_eq!(progress_state("1.4.0", velopack::PROGRESS_PREPARING), State::Preparing("1.4.0".into()));
        assert_eq!(progress_state("1.4.0", -2), State::Downloading("1.4.0".into(), 0));
        assert_eq!(progress_state("1.4.0", 101), State::Downloading("1.4.0".into(), 100));
        assert_eq!(progress_state("1.4.0", 42), State::Downloading("1.4.0".into(), 42));
    }

    #[test]
    fn stable_versions_ignore_build_metadata() {
        assert!(!is_beta("1.3.5+linux-x64"));
        assert!(is_beta("1.4.0-beta.1+linux-x64"));
    }
}
