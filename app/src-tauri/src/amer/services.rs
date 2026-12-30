//! Stops add-on programs that run beside the game. Only programs started from the add-on's own folder in
//! Amer are ended, so another copy of the same program is left alone.

use std::path::Path;

use super::Settings;

/// Ends the programs of every add-on that is off, as soon as the player turns it off.
pub(crate) fn stop_unused(settings: &Settings) {
    if !settings.true_keys {
        stop(super::truekeys::BUNDLE_DIR);
    }
}

/// Ends every program running from `dir`, a folder beside the launcher.
pub(crate) fn stop(dir: &str) -> usize {
    let Some(dir) = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join(dir))) else { return 0 };
    end(&dir)
}

#[cfg(not(windows))]
fn end(_: &Path) -> usize {
    0 // The helper is a script there: its session ends it.
}

#[cfg(windows)]
fn end(dir: &Path) -> usize {
    each(dir, |_| true)
}

/// For the uninstaller: ends the add-ons' programs in Amer's folder, and says whether the launcher or the game runs from there.
pub(crate) fn running(root: &Path) -> bool {
    end(&root.join("trainer"));
    #[cfg(windows)]
    {
        let found = std::cell::Cell::new(false);
        each(root, |name| {
            // (The uninstaller itself runs from a copy in the temporary folder.)
            found.set(found.get() || !name.to_lowercase().ends_with("\\uninstall.exe"));
            false
        });
        found.get()
    }
    #[cfg(not(windows))]
    false
}

/// Whether `program` is in `dir`, the way Windows compares names.
#[cfg_attr(not(windows), allow(dead_code))]
fn inside(program: &str, dir: &str) -> bool {
    let plain = |path: &str| path.trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase();
    plain(program).starts_with(&(plain(dir).trim_end_matches('\\').to_owned() + "\\"))
}

/// Ends the programs from `dir` that `which` picks by their path. Returns how many.
#[cfg(windows)]
fn each(dir: &Path, which: impl Fn(&str) -> bool) -> usize {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
        TerminateProcess,
    };
    use windows::core::PWSTR;

    struct Owned(HANDLE);
    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle is ours and is closed once.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
    let dir = dir.to_string_lossy();
    let mut ended = 0;
    // SAFETY: plain Win32 calls on handles and buffers that live through them; `dwSize` is set as asked.
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Owned) else { return 0 };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list.0, &mut entry).is_ok();
        while more {
            let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE;
            if entry.th32ProcessID != std::process::id()
                && let Ok(process) = OpenProcess(rights, false, entry.th32ProcessID).map(Owned)
            {
                let mut name = [0u16; 1024];
                let mut len = name.len() as u32;
                if QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut len).is_ok()
                    && inside(&String::from_utf16_lossy(&name[..len as usize]), &dir)
                    && which(&String::from_utf16_lossy(&name[..len as usize]))
                    && TerminateProcess(process.0, 0).is_ok()
                {
                    ended += 1;
                }
            }
            more = Process32NextW(list.0, &mut entry).is_ok();
        }
    }
    ended
}

#[cfg(test)]
mod tests {
    use super::inside;

    #[test]
    fn amer_only_programs_in_the_folder_count() {
        let dir = r"C:\My Games\Amer\rpc";
        assert!(inside(r"c:\my games\amer\RPC\gta6_rpc.exe", dir));
        assert!(inside(r"C:\My Games\Amer\rpc\_internal\x.exe", r"\\?\C:\My Games\Amer\rpc\"));
        assert!(!inside(r"C:\My Games\Amer\rpc-mine\gta6_rpc.exe", dir));
        assert!(!inside(r"C:\Other\rpc\gta6_rpc.exe", dir));
    }
}
