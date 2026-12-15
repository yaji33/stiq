//! Launch-at-login that works for both the installer build and the MSIX build.
//!
//! The autostart plugin writes to `HKCU\...\Run`. Inside an MSIX package that
//! write is private to the package, so Windows never sees it. Packaged builds
//! use the `windows.startupTask` declared in the manifest instead.

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

pub fn is_enabled(app: &AppHandle) -> Result<bool, String> {
    #[cfg(windows)]
    if packaged::is_packaged() {
        return packaged::is_enabled();
    }
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    if packaged::is_packaged() {
        return packaged::set_enabled(enabled);
    }
    let auto = app.autolaunch();
    if enabled { auto.enable() } else { auto.disable() }.map_err(|e| e.to_string())
}

#[cfg(windows)]
mod packaged {
    use windows::{
        core::HSTRING,
        ApplicationModel::{Package, StartupTask, StartupTaskState},
    };

    // Must match the TaskId in packaging/msix/AppxManifest.xml.
    const TASK_ID: &str = "StiqStartup";

    pub fn is_packaged() -> bool {
        Package::Current().is_ok()
    }

    /// Runs the blocking WinRT calls off the UI thread.
    fn off_main<T: Send + 'static>(
        f: impl FnOnce() -> windows::core::Result<T> + Send + 'static,
    ) -> Result<T, String> {
        std::thread::spawn(f)
            .join()
            .map_err(|_| "Could not read the Windows startup setting.".to_string())?
            .map_err(|e| e.to_string())
    }

    pub fn is_on(state: StartupTaskState) -> bool {
        state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy
    }

    pub fn is_enabled() -> Result<bool, String> {
        off_main(|| {
            let task = StartupTask::GetAsync(&HSTRING::from(TASK_ID))?.join()?;
            Ok(is_on(task.State()?))
        })
    }

    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        let state = off_main(move || {
            let task = StartupTask::GetAsync(&HSTRING::from(TASK_ID))?.join()?;
            if enabled {
                task.RequestEnableAsync()?.join()
            } else {
                task.Disable()?;
                task.State()
            }
        })?;
        if is_on(state) == enabled {
            Ok(())
        } else if enabled {
            // Windows does not let an app undo a choice made in Settings.
            Err("Turn on Stiq in Windows Settings > Apps > Startup.".into())
        } else {
            Err("Launch at login is managed by your organization.".into())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::{is_on, is_packaged};
        use windows::ApplicationModel::StartupTaskState;

        #[test]
        fn only_enabled_states_count_as_on() {
            assert!(is_on(StartupTaskState::Enabled));
            assert!(is_on(StartupTaskState::EnabledByPolicy));
            assert!(!is_on(StartupTaskState::Disabled));
            assert!(!is_on(StartupTaskState::DisabledByUser));
            assert!(!is_on(StartupTaskState::DisabledByPolicy));
        }

        #[test]
        fn plain_exe_is_not_packaged() {
            assert!(!is_packaged());
        }
    }
}
