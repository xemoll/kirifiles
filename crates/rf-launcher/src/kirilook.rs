//! kirilook.exe: since KiriLook runs inside kirifiles.exe (`kirifiles.exe --kirilook`), this is only a few hundred KB that
//! start it there. WHY: kirilook.exe was a second copy of the whole app (63 MB of the 77 MB Setup), a 7-line `main` over rf-app's
//! library; folding it in shrinks every download. This file keeps the name, the icon and every place that starts kirilook.exe
//! working with no migration: the "Start with Windows" entry of KiriLook, Task Manager's startup list (it shows "KiriLook", not a
//! second "kirifiles"), and older shortcuts. kirifiles itself starts `kirifiles.exe --kirilook` directly, not through here, so a
//! preview opened with Space waits for no extra process.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::{Command, ExitCode};

/// What kirifiles.exe takes as "run KiriLook" (rf-app `look::app::DISPATCH_ARG`).
const DISPATCH_ARG: &str = "--kirilook";

fn main() -> ExitCode {
    let Ok(me) = std::env::current_exe() else { return ExitCode::FAILURE };
    let app = me.with_file_name("kirifiles.exe");
    if !app.exists() {
        return ExitCode::FAILURE;
    }
    match Command::new(&app).arg(DISPATCH_ARG).args(std::env::args_os().skip(1)).spawn() {
        Ok(child) => {
            // the preview may come to the front: whoever started this asked for it
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(child.id()) };
            ExitCode::SUCCESS
        }
        Err(_) => ExitCode::FAILURE,
    }
}
