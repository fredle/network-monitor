//! Automatic updates with Velopack.
//!
//! Direct installs (the Velopack `Setup.exe`) update themselves from the
//! configured source. Microsoft Store (MSIX) installs must NOT self-update: the
//! Store owns that, and Store policy forbids replacing the package from inside
//! the app. So when package identity is detected this module only reports
//! "managed by the Store" and never touches the network.
//!
//! Nothing is applied until [`crate::trust`] has checked that the package is
//! signed by us, whatever the configured source serves.

use crate::engine::Shared;
use crate::logging;
use crate::model::UpdateStatus;
use crate::platform;
use crate::trust;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use velopack::locator::{auto_locate_app_manifest, LocationContext, VelopackLocator, VelopackLocatorConfig};
use velopack::sources::AutoSource;
use velopack::{UpdateCheck, UpdateInfo, UpdateManager, VelopackAsset};

/// Set by the Velopack first-run hook: the app was just started by the installer.
pub static FIRST_RUN: AtomicBool = AtomicBool::new(false);

pub enum Cmd {
    CheckNow,
    ApplyNow,
}

pub fn start(shared: Arc<Shared>) -> Sender<Cmd> {
    let (tx, rx) = channel::<Cmd>();
    std::thread::Builder::new()
        .name("update".into())
        .spawn(move || {
            if platform::is_packaged() {
                shared.set_update_status(UpdateStatus::ManagedByStore);
                for _ in rx {} // swallow commands; nothing to do
                return;
            }
            run(shared, rx);
        })
        .ok();
    tx
}

fn manager(source: &str) -> Result<UpdateManager, String> {
    UpdateManager::new(AutoSource::new(source), None, None).map_err(|e| e.to_string())
}

fn run(shared: Arc<Shared>, rx: std::sync::mpsc::Receiver<Cmd>) {
    let mut pending: Option<VelopackAsset> = None;

    // A previous run may have downloaded an update that was never applied.
    if let Ok(um) = manager("") {
        if let Some(asset) = um.get_update_pending_restart() {
            shared.set_update_status(UpdateStatus::Ready(asset.Version.clone()));
            // Velopack's own apply-on-start is off (main.rs), so do it here,
            // once per version: a failing install must not restart us forever.
            let tried = shared.settings().auto_install_updates && first_try(&asset.Version);
            if !tried || apply(&shared, &asset) {
                pending = Some(asset);
            }
        } else {
            shared.set_update_status(UpdateStatus::Idle);
        }
    } else {
        shared.set_update_status(UpdateStatus::Unavailable);
        for cmd in rx {
            if let Cmd::CheckNow = cmd {
                shared.set_update_status(UpdateStatus::NeedsInstall);
            }
        }
        return;
    }

    // Right after install the bundled version may already be stale, so check at
    // once and install without asking. Otherwise let the tray settle first.
    let first_run = FIRST_RUN.load(Ordering::Relaxed);
    let mut wait = Duration::from_secs(if first_run { 3 } else { 20 });
    let mut forced = first_run;
    let mut first_done = false;
    loop {
        match rx.recv_timeout(wait) {
            Ok(Cmd::CheckNow) => forced = true,
            Ok(Cmd::ApplyNow) => {
                if pending.as_ref().is_some_and(|asset| !apply(&shared, asset)) {
                    pending = None; // the next check fetches it again
                }
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let s = shared.settings();
        wait = Duration::from_secs(s.update_interval_hours as u64 * 3600);
        if shared.is_quitting() {
            return;
        }
        if !forced && !s.auto_update {
            continue;
        }
        let first_run_check = forced && first_run && !first_done;
        first_done = true;
        forced = false;
        if s.update_source.is_empty() {
            shared.set_update_status(UpdateStatus::NoSource);
            continue;
        }
        if pending.is_some() {
            continue; // already downloaded; waiting on a restart
        }
        match check_and_download(&shared, &s.update_source) {
            Ok(Some(asset)) => {
                shared.set_update_status(UpdateStatus::Ready(asset.Version.clone()));
                logging::info(&format!("update {} downloaded", asset.Version));
                if !(s.auto_install_updates || first_run_check) || apply(&shared, &asset) {
                    pending = Some(asset);
                }
            }
            Ok(None) => shared.set_update_status(UpdateStatus::UpToDate),
            Err(e) => {
                logging::warn(&format!("update check failed: {e}"));
                shared.set_update_status(UpdateStatus::Failed(e));
            }
        }
    }
}

fn check_and_download(shared: &Arc<Shared>, source: &str) -> Result<Option<VelopackAsset>, String> {
    let um = manager(source)?;
    shared.set_update_status(UpdateStatus::Checking);
    match um.check_for_updates().map_err(|e| e.to_string())? {
        UpdateCheck::UpdateAvailable(info) => {
            let (ptx, prx) = channel::<i16>();
            let s2 = Arc::clone(shared);
            let watcher = std::thread::spawn(move || {
                for p in prx {
                    s2.set_update_status(UpdateStatus::Downloading(p.clamp(0, 100) as u8));
                }
            });
            let res = download(source, &info, ptx);
            let _ = watcher.join();
            res?;
            Ok(Some(info.TargetFullRelease.clone()))
        }
        UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => Ok(None),
    }
}

fn installed() -> Result<VelopackLocator, String> {
    auto_locate_app_manifest(LocationContext::FromCurrentExe).map_err(|e| e.to_string())
}

/// Downloads the full package and checks it before velopack may use it.
fn download(source: &str, info: &UpdateInfo, progress: Sender<i16>) -> Result<(), String> {
    let installed = installed()?;
    let scratch = trust::Scratch::new().map_err(|e| e.to_string())?;
    // Velopack copies the new package's updater into place as soon as it has
    // downloaded it. Give it a stand-in until the package has been checked.
    let stand_in = scratch.0.join("Update.exe");
    std::fs::write(&stand_in, []).map_err(|e| e.to_string())?;
    let bin = installed.get_current_bin_dir();
    let locator = VelopackLocatorConfig {
        RootAppDir: installed.get_root_dir(),
        UpdateExePath: stand_in,
        PackagesDir: installed.get_packages_dir(),
        ManifestPath: bin.join("sq.version"),
        CurrentBinaryDir: bin,
        IsPortable: installed.get_is_portable(),
    };
    let um = UpdateManager::new(AutoSource::new(source), None, Some(locator)).map_err(|e| e.to_string())?;
    let mut full = info.clone();
    // No deltas: the patcher would work on downloads nobody has checked yet.
    full.BaseRelease = None;
    full.DeltasToTarget.clear();
    plain_name(&full.TargetFullRelease)?;
    um.download_updates(&full, Some(progress)).map_err(|e| e.to_string())?;
    checked(&installed, &full.TargetFullRelease).map(drop)
}

/// The feed names the file; it must stay inside the packages folder.
fn plain_name(asset: &VelopackAsset) -> Result<(), String> {
    match std::path::Path::new(&asset.FileName).file_name() {
        Some(name) if name == std::ffi::OsStr::new(&asset.FileName) => Ok(()),
        _ => Err("the update was refused: bad file name".into()),
    }
}

/// Checks the downloaded package and puts its (checked) updater in place. A
/// refused package is deleted. Keep the result until the updater is started.
fn checked(installed: &VelopackLocator, asset: &VelopackAsset) -> Result<trust::Passed, String> {
    plain_name(asset)?;
    let package = installed.get_packages_dir().join(&asset.FileName);
    let running = manager("")?.get_current_version_as_string();
    let scratch = trust::Scratch::new().map_err(|e| e.to_string())?;
    let passed = trust::check(&package, &asset.Version, &running, &scratch).map_err(|why| {
        let _ = std::fs::remove_file(&package);
        format!("the update was refused: {why}")
    })?;
    if let Some(updater) = &passed.updater {
        std::fs::copy(updater, installed.get_update_path()).map_err(|e| e.to_string())?;
    }
    Ok(passed)
}

/// True the first time this version is asked about.
fn first_try(version: &str) -> bool {
    let marker = crate::paths::data_dir().join("update-tried.txt");
    if std::fs::read_to_string(&marker).is_ok_and(|v| v == version) {
        return false;
    }
    std::fs::write(&marker, version).is_ok()
}

/// False if it could not be applied (the reason is in the status and the log).
fn apply(shared: &Arc<Shared>, asset: &VelopackAsset) -> bool {
    let fail = |e: String| {
        logging::error(&format!("apply update failed: {e}"));
        shared.set_update_status(UpdateStatus::Failed(e));
        false
    };
    let passed = match installed().and_then(|i| checked(&i, asset)) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    logging::info(&format!("applying update {} and restarting", asset.Version));
    let um = match manager("") {
        Ok(um) => um,
        Err(e) => return fail(e),
    };
    // Launches the updater, which waits for this process to exit, swaps the
    // version in and restarts the app. We then shut down cleanly.
    // `--background`: an update must not pop the window open.
    match um.wait_exit_then_apply_updates(asset, true, true, ["--background"]) {
        Ok(()) => {
            // Held until the process ends, so nobody can swap the package.
            std::mem::forget(passed);
            shared.request_quit();
            true
        }
        Err(e) => fail(e.to_string()),
    }
}
