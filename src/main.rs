#![windows_subsystem = "windows"]
mod engine;
mod hud;
use std::path::Path;
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::*},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
fn run(base: &Path, test: bool) -> std::result::Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _mutex = CreateMutexW(
            None,
            false,
            if test {
                w!("Local\\EclipseCoreTest")
            } else {
                w!("Local\\ReplayHUD1440")
            },
        )
        .map_err(|e| e.to_string())?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err("Eclipse уже запущен. Открой панель через значок в трее.".into());
        }
        let config: serde_json::Value =
            serde_json::from_slice(&std::fs::read(base.join("settings.json")).unwrap_or_default())
                .unwrap_or_default();
        let (w, h) = if test {
            (2560, 1440)
        } else {
            (
                GetSystemMetrics(SM_CXSCREEN) as u32,
                GetSystemMetrics(SM_CYSCREEN) as u32,
            )
        };
        let fps = match config["fps"].as_u64() {
            Some(60) => 60,
            Some(180) => 180,
            _ => 120,
        };
        let mut e = engine::Engine::new(base.to_owned(), test, w, h, fps)?;
        if test {
            use std::{thread::sleep, time::Duration};
            sleep(Duration::from_secs(2));
            e.record()?;
            sleep(Duration::from_secs(2));
            e.save()?;
            sleep(Duration::from_secs(2));
            e.stop_record()?;
            let output = e.saved().ok_or("Replay missing")?;
            if std::env::args().any(|a|a=="--recovery-test"){
                e.rebuild_replay()?;
                sleep(Duration::from_secs(3));
                if !e.packet_age().is_some_and(|age|age.abs()<5000){return Err("No fresh packets after recovery".into())}
                e.save()?;
                if e.rebuild_replay().is_ok(){return Err("Recovery ran while saving".into())}
                sleep(Duration::from_secs(2));
                let second=e.saved().ok_or("Second replay missing")?;
                if second==output || !second.is_file(){return Err("Second replay invalid".into())}
            }
            std::fs::write(
                base.join("test-result.txt"),
                format!("{} {}", output.display(), e.stats()),
            )
            .map_err(|e| e.to_string())?;
            e.change_length(30)?;
        }
        hud::run(e, test).map_err(|e| e.to_string())
    }
}
fn wait_for_previous_capture()->bool {
    let Some(pid)=std::env::args().nth(1).and_then(|a|a.strip_prefix("--after-wake=")?.parse::<u32>().ok()) else{return true};
    if pid==std::process::id(){return false}
    unsafe {
        if let Ok(old)=OpenProcess(PROCESS_SYNCHRONIZE,false,pid){
            let done=WaitForSingleObject(old,30000)==WAIT_OBJECT_0;
            let _=CloseHandle(old);
            if !done{return false}
        }
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    true
}
fn main() {
    if !wait_for_previous_capture(){return}
    let exe = std::env::current_exe().unwrap();
    let bin = exe.parent().unwrap();
    std::env::set_current_dir(bin).unwrap();
    let base = bin.parent().unwrap().parent().unwrap();
    let test = std::env::args().any(|a| a == "--test");
    if let Err(e) = run(base, test) {
        let _ = std::fs::write(base.join("error.txt"), &e);
        if !test {
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(e),
                    w!("Eclipse 2"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        std::process::exit(1)
    }
}
