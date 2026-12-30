#[path = "keys.rs"]
mod keys;
use super::*;
use crate::engine::Engine;
use serde_json::json;

pub const TRAY: u32 = WM_APP + 66;
pub const COMMAND: u32 = WM_APP + 67;
pub const SAVE_TIMER: usize = 66;
fn put(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let n = dst.len() - 1;
    for (a, b) in dst[..n].iter_mut().zip(s.encode_utf16()) {
        *a = b
    }
}
#[derive(Default)]
struct SaveWatch {
    hidden: bool,
    shown_at:u64,
    check_at: u64,
    bytes: u64,
    queued:Option<String>,
}
impl SaveWatch {
    fn stalled(&mut self, elapsed: u64, bytes: u64) -> bool {
        if bytes>self.bytes {
            self.bytes=bytes;
            self.check_at=elapsed+60;
        }
        elapsed>=self.check_at
    }
    fn enqueue(&mut self,group:&str,age_ms:u128)->bool{
        if age_ms<1000 || self.queued.is_some(){return false}
        self.queued=Some(group.to_owned());
        true
    }
}
#[test]
fn long_replay_is_not_abandoned_while_growing() {
    let mut watch = SaveWatch { check_at: 60, ..Default::default() };
    assert!(!watch.stalled(59, 0));
    assert!(!watch.stalled(60, 4_000_000_000));
    assert!(!watch.stalled(79, 5_200_000_000));
    assert!(!watch.stalled(120, 6_000_000_000));
    assert!(watch.stalled(180, 6_000_000_000));
    assert!(SaveWatch::default().stalled(60, 0));
}
#[test]
fn burst_and_slow_disk(){
    let mut w=SaveWatch{check_at:60,..Default::default()};
    assert!(!w.enqueue("Game",100));
    assert!(w.enqueue("Game",1200));
    assert!(!w.enqueue("Other",2200));
    assert_eq!(w.queued.take().as_deref(),Some("Game"));
    assert!(!w.stalled(59,1));
    assert!(!w.stalled(60,1));
    assert!(!w.stalled(118,2));
    assert!(!w.stalled(177,0));
    assert!(w.stalled(178,2));
}
pub struct Control {
    save_watch: SaveWatch,
    pub recovery_due:bool,
    pub toast: Option<toast::Toast>,
    pub e: Engine,
    ni: NOTIFYICONDATAW,
    pub hwnd: HWND,
    pub previous: HWND,
    pub group: String,
    pub registered: u32,
    bindings: keys::Bindings,
    wake: HANDLE,
    gallery: Option<std::process::Child>,
}
impl Drop for Control {
    fn drop(&mut self) {
        unsafe {
            if !self.wake.is_invalid() {
                let _ = CloseHandle(self.wake);
            }
            for id in [1,2,3,4,5,271,272] {
                let _ = UnregisterHotKey(self.hwnd, id);
            }
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.ni);
            let _ = DestroyIcon(self.ni.hIcon);
        }
    }
}
pub unsafe fn group() -> String {
    use windows::Win32::System::Threading::*;
    let mut pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
    if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
        let mut buf = [0u16; 1024];
        let mut len = 1024;
        let res =
            QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(p);
        if res.is_ok() {
            let name = String::from_utf16_lossy(&buf[..len as usize]);
            let name = std::path::Path::new(&name)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();
            match name.to_lowercase().as_str() {
                "dota2" => return "Dota 2".into(),
                "cs2" => return "Counter-Strike 2".into(),
                "explorer" | "eclipse" | "shellexperiencehost" | "startmenuexperiencehost" => {}
                _ => {
                    if !name.starts_with('.') && name.len() < 80 {
                        return name.to_string();
                    }
                }
            }
        }
    }
    "Рабочий стол".into()
}
fn tray_icon(index: usize, accent: u32, n: usize, recording: bool) -> Vec<u8> {
    let source: &[u8] = match index {
        0 => include_bytes!("../assets/replay-red.png"),
        1 => include_bytes!("../assets/clock-red.png"),
        2 if !recording => include_bytes!("../assets/rec-red.png"),
        3 => include_bytes!("../assets/gallery-red.png"),
        4 => include_bytes!("../assets/gear-red.png"),
        5 => return Vec::new(),
        _ => {
            // Power and stop glyphs, sampled at 4x for fractional DPI.
            let mut out = Vec::with_capacity(n*n*4);
            let ink = if index == 2 { accent } else { 0xcac5cb };
            for y in 0..n {
                for x in 0..n {
                    let mut count=0;
                    for sub in 0..16 {
                        let map=|v:usize| (v as f32 + 0.5)*4.0/n as f32-8.0;
                        let (u,v)=(map(x*4+sub%4),map(y*4+sub/4));
                        let hit=if index==2 {u.abs().max(v.abs())<5.4} else {
                            let radius=u*u+(v-0.8)*(v-0.8);
                            ((27.0..46.0).contains(&radius) && (v>=0.0 || u.abs()>2.4))
                                || (u.abs()<0.8 && (-7.0..0.4).contains(&v))
                        };
                        count+=u32::from(hit);
                    }
                    for shift in [0,8,16] {out.push((((ink>>shift)&255)*count/16) as u8);}
                    out.push((255*count/16) as u8);
                }
            }
            return out;
        }
    };
    icon_pixels(source,true,accent,Some(n)).0
}
struct TrayRow {
    icon: Vec<u8>,
    text: String,
    accent: u32,
    scale: f32,
}
pub unsafe fn measure(l: LPARAM) -> LRESULT {
    let d = &mut *(l.0 as *mut windows::Win32::UI::Controls::MEASUREITEMSTRUCT);
    if d.itemData == 0 {
        return LRESULT(0);
    }
    let row = &*(d.itemData as *const TrayRow);
    d.itemWidth = ((232. + row.text.split_once('\t').map_or(0., |(_,hint)| hint.len().saturating_sub(8) as f32 * 7.)) * row.scale) as u32;
    d.itemHeight = (if row.text.is_empty() { 9. } else { 33. } * row.scale) as u32;
    LRESULT(1)
}
pub unsafe fn draw_menu(l: LPARAM) -> LRESULT {
    use windows::Win32::Graphics::Gdi::*;
    let d = &*(l.0 as *const windows::Win32::UI::Controls::DRAWITEMSTRUCT);
    if d.itemData == 0 {
        return LRESULT(0);
    }
    let row = &*(d.itemData as *const TrayRow);
    let z = |v: f32| (v * row.scale).round() as i32;
    let hot = d.itemState.0 & 1 != 0;
    let dc = d.hDC;
    let mut r = d.rcItem;
    let color = |rgb: u32| COLORREF(rgb.swap_bytes() >> 8);
    let saved = SaveDC(dc);
    let br = GetStockObject(DC_BRUSH);
    let bg = if hot { 0x2b2931u32 } else { 0x101012 };
    SetDCBrushColor(dc, color(bg));
    FillRect(dc, &r, HBRUSH(br.0));
    r.left += z(12.);
    r.right -= z(12.);
    if row.text.is_empty() {
        r.top = (r.top + r.bottom) / 2;
        r.bottom = r.top + 1;
        SetDCBrushColor(dc, color(0x303033));
        FillRect(dc, &r, HBRUSH(br.0));
    } else {
        let n=z(17.);
        let mut image=row.icon.clone();
        for px in image.chunks_exact_mut(4) {
            let inverse=255-px[3] as u32;
            for i in 0..3 {
                px[i]=px[i].saturating_add(((((bg>>(8*i))&255)*inverse+127)/255) as u8);
            }
        }
        let info=BITMAPINFO {
            bmiHeader:BITMAPINFOHEADER {
                biSize:std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth:n,biHeight:-n,biPlanes:1,biBitCount:32,..Default::default()
            },..Default::default()
        };
        if !image.is_empty() {
            SetDIBitsToDevice(dc,r.left,(r.top+r.bottom-n)/2,n as u32,n as u32,0,0,0,
                n as u32,image.as_ptr().cast(),&info,DIB_RGB_COLORS);
        }
        r.left+=z(27.);
        SetBkMode(dc, TRANSPARENT);
        for (i, s) in row.text.split('\t').enumerate() {
            let font = CreateFontW(
                -z(if i == 0 { 13. } else { 12. }),
                0,
                0,
                0,
                if i == 0 { 600 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            );
            let old = SelectObject(dc, font);
            SetTextColor(
                dc,
                color(if hot {
                    row.accent
                } else if i == 0 {
                    FG
                } else {
                    GREY
                }),
            );
            let mut text = s.encode_utf16().collect::<Vec<_>>();
            DrawTextW(
                dc,
                &mut text,
                &mut r,
                DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | if i == 0 { DT_LEFT } else { DT_RIGHT },
            );
            SelectObject(dc, old);
            let _ = DeleteObject(font);
        }
    }
    let _ = RestoreDC(dc, saved);
    LRESULT(1)
}
pub unsafe fn menu(hwnd: HWND, labels: &[String], accent: u32) -> usize {
    use windows::Win32::Graphics::Gdi::*;
    let Ok(m) = CreatePopupMenu() else { return 0 };
    let bg = CreateSolidBrush(COLORREF(0x121010));
    let info = MENUINFO {
        cbSize: std::mem::size_of::<MENUINFO>() as u32,
        fMask: MIM_BACKGROUND | MIM_STYLE,
        hbrBack: bg,
        dwStyle: MNS_NOCHECK,
        ..Default::default()
    };
    let _ = SetMenuInfo(m, &info);
    let scale = windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) as f32 / 96.;
    let rows = labels
        .iter()
        .enumerate()
        .map(|(index,text)| TrayRow {
            icon: tray_icon(index,accent,(17.0*scale.clamp(1.,2.5)).round() as usize,text.starts_with("Остановить")),
            text: text.clone(),
            accent,
            scale: scale.clamp(1., 2.5),
        })
        .collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        let flags = if row.text.is_empty() {
            MF_OWNERDRAW | MF_DISABLED
        } else {
            MF_OWNERDRAW
        };
        let _ = AppendMenuW(m, flags, i + 1, PCWSTR((row as *const TrayRow).cast()));
    }
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let k = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    )
    .0;
    let _ = DestroyMenu(m);
    let _ = DeleteObject(bg);
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    k as usize
}
impl Control {
    pub unsafe fn new(hwnd: HWND, e: Engine, verify: bool) -> Result<Self> {
        let ico = LoadImageW(None, w!("Eclipse.ico"), IMAGE_ICON, 32, 32, LR_LOADFROMFILE)?;
        let ni = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 22,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: TRAY,
            hIcon: HICON(ico.0),
            ..Default::default()
        };

        let mut app = Self {
            bindings: keys::Bindings::new(&e.cfg,verify),
            toast: None,
            e,
            ni,
            hwnd,
            previous: HWND::default(),
            group: String::new(),
            registered: 0,
            wake: HANDLE::default(),
            gallery: None,
            save_watch: SaveWatch::default(),
            recovery_due:false,
        };
        if !verify {
            if !Shell_NotifyIconW(NIM_ADD, &app.ni).as_bool() {
                return Err(Error::from_win32());
            }
            app.register_bindings();
            let tip=format!("Eclipse 2  •  {}",app.bind_label(0));
            put(&mut app.ni.szTip,&tip);
            let _=Shell_NotifyIconW(NIM_MODIFY,&app.ni);
            if app.registered != 5 {
                app.note("Некоторые горячие клавиши заняты")
            }
        }
        Ok(app)
    }
    pub unsafe fn note(&mut self, text: &str) {
        if self.e.cfg["notify_enabled"] == false && toast::standard(text) {return;}
        self.toast = None;
        self.toast = toast::Toast::new(
            self.hwnd,
            text,
            self.state().accent,
            self.e.cfg["capture"] != false,
            &self.e.cfg,
        );
        if self.toast.is_some() {
            return;
        }
        self.ni.uFlags = NIF_INFO;
        put(&mut self.ni.szInfoTitle, "Eclipse");
        put(&mut self.ni.szInfo, text);
        self.ni.dwInfoFlags = NIIF_NONE;
        let _ = Shell_NotifyIconW(NIM_MODIFY, &self.ni);
        self.ni.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    }
    pub unsafe fn readd(&self) {
        let _ = Shell_NotifyIconW(NIM_ADD, &self.ni);
    }
    pub unsafe fn state(&self) -> State {
        let mut state=load(
            &json!({"rb":self.e.active(),"rec":self.e.recording(),"limit":self.e.seconds,"mute":self.e.mute,"accent":self.e.cfg["accent"],"en":false}),
        );
        state.hints=std::array::from_fn(|i|self.bind_label(i));
        state
    }
    pub unsafe fn tray(&mut self) -> &'static str {
        let mut items=["Открыть Eclipse","Сохранить повтор",if self.e.recording(){"Остановить запись"}else{"Начать запись"},"Галерея","Настройки","","Выйти из Eclipse"].map(String::from);
        for i in 0..3 {
            items[i].push_str(&format!("\t{}",self.bind_label(i)));
        }
        let id = menu(self.hwnd, &items, self.state().accent);
        [
            "close", "show", "save", "rec", "gallery", "options", "close", "exit",
        ][id]
    }
    pub fn dismiss_progress(&mut self){
        self.save_watch.hidden=true;
        if self.toast.as_ref().is_some_and(|t|t.saving){self.toast=None;}
    }
    pub unsafe fn replay_event(&self,event:&str){
        use std::io::Write;
        let path=self.e.base.join("replay-health.log");
        let append=std::fs::metadata(&path).is_ok_and(|m|m.len()<131072);
        if let Ok(mut f)=std::fs::OpenOptions::new().create(true).write(true).truncate(!append).append(append).open(path){
            let t=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
            let _=writeln!(f,"{t} {event} frames={:?} packet_age_ms={:?}",self.e.replay_frames(),self.e.packet_age());
        }
    }
    pub unsafe fn poll(&mut self) {
        if let Some(start) = self.e.pending {
            let saved=self.e.saved();
            let success=saved.is_some();
            let done = if let Some(path) = saved {
                // Wake only an already-open gallery. Never launch it just to index a file.
                use windows::Win32::System::Threading::{OpenEventW,SetEvent,EVENT_MODIFY_STATE};
                let channel=HSTRING::from(format!(r"Local\EclipseSaved{}",std::process::id()));
                if let Ok(event)=OpenEventW(EVENT_MODIFY_STATE,false,&channel) {
                    let _=SetEvent(event);
                    let _=CloseHandle(event);
                }
                let message = toast::replay_message(&path);
                let _=std::fs::write(self.e.base.join("last-replay.txt"),format!("{} ms  {}\n{}",start.elapsed().as_millis(),message,path.display()));
                self.replay_event("saved");
                self.note(&message);
                true
            } else {
                let elapsed = start.elapsed().as_secs();
                if elapsed<=self.save_watch.shown_at{return}
                self.save_watch.shown_at=elapsed;
                let bytes=self.e.replay_bytes(start);
                if !self.save_watch.hidden && self.e.cfg["notify_enabled"]!=false {
                    if self.toast.is_none(){self.note("Сохраняю повтор…");}
                    if let Some(t)=self.toast.as_mut().filter(|t|t.saving){
                        t.progress(elapsed,bytes);
                    }
                }
                // A slow mux may run for minutes. Measure inactivity since the last increase.
                if self.save_watch.stalled(elapsed,bytes) {
                    if !self.e.dir.is_dir(){
                        self.replay_event("destination unavailable");
                        self.note("Папка клипов недоступна");
                    } else if self.save_watch.bytes==0 {
                        self.replay_event("save timeout: no output");
                        self.recovery_due=true;
                        self.note("Повтор не сохранён. Нет данных от OBS");
                    } else {
                        self.replay_event("save timeout: file stopped growing");
                        self.note("Сохранение повтора остановилось");
                    }
                    true
                } else {
                    false
                }
            };
            if done {
                self.e.pending = None;
                let _ = KillTimer(self.hwnd, SAVE_TIMER);
                if let Some(group)=self.save_watch.queued.take(){
                    if success {
                        let old=std::mem::replace(&mut self.group,group);
                        let result=self.act("save");
                        self.group=old;
                        if let Err(e)=result{self.note(&e)}
                    }else{
                        self.replay_event("queue cancelled after failure");
                        self.note("Оба повтора не подтверждены");
                    }
                }
            }
        }
    }
    pub unsafe fn library(&mut self, open: bool) -> std::result::Result<(), String> {
        if !open && self.e.base.join("Gallery/economy.flag").is_file(){return Ok(());}
        use windows::Win32::System::Threading::{CreateEventW, SetEvent};
        let pid = std::process::id();
        if self.wake.is_invalid() {
            self.wake = CreateEventW(
                None,
                false,
                false,
                &HSTRING::from(format!(r"Local\EclipseOpen{pid}")),
            )
            .map_err(|e| e.to_string())?;
        }
        if !matches!(self.gallery.as_mut().map(|c| c.try_wait()), Some(Ok(None))) {
            let dir = self.e.base.join("Gallery");
            self.gallery = Some(
                std::process::Command::new(dir.join("EclipseGallery.exe"))
                    .current_dir(dir)
                    .args(["--from-hud", "--shared-dim", "--warm", &pid.to_string()])
                    .spawn()
                    .map_err(|e| format!("Галерея: {e}"))?,
            );
        }
        if open {
            if let Some(c) = self.gallery.as_ref() {
                let _ = AllowSetForegroundWindow(c.id());
            }
            SetEvent(self.wake).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub fn gallery_pid(&mut self) -> Option<u32> {
        let c = self.gallery.as_mut()?;
        if matches!(c.try_wait(), Ok(None)) {
            Some(c.id())
        } else {
            None
        }
    }
    pub unsafe fn dismiss_gallery(&mut self) -> bool {
        if let Some(ref mut child) = self.gallery {
            if let Ok(None) = child.try_wait() {
                if let Ok(hw) = FindWindowW(None, w!("Eclipse Library")) {
                    let mut pid = 0;
                    GetWindowThreadProcessId(hw, Some(&mut pid));
                    if pid == child.id() && IsWindowVisible(hw).as_bool() {
                        let _ = PostMessageW(hw, WM_CLOSE, WPARAM(0), LPARAM(0));
                        return true;
                    }
                }
            }
        }
        false
    }
    pub unsafe fn act(&mut self, cmd: &str) -> std::result::Result<bool, String> {
        match cmd {
            "exit" => {
                if self.e.pending.is_some() {
                    return Err("Дождись сохранения повтора".into());
                }
                if self.e.recording() {
                    self.e.stop_record()?
                }
                return Ok(true);
            }
            "autostart" => {
                self.e.toggle_startup()?;
                self.note(if self.e.startup_link().is_file() {
                    "Автозапуск включён"
                } else {
                    "Автозапуск выключен"
                })
            }
            "capture" => {
                self.e.cfg["capture"] = json!(self.e.cfg["capture"] == false);
                self.e.persist()?
            }
            "gallery" => {
                self.library(true)?;
            }
            "folder" => {
                let p = self.e.dir.clone();
                let path = HSTRING::from(p.as_os_str());
                if ShellExecuteW(None, w!("open"), &path, None, None, SW_SHOWNORMAL).0 as usize
                    <= 32
                {
                    return Err("Нет приложения для просмотра".into());
                }
            }
            "toggle" => {
                if self.e.pending.is_some() {
                    return Err("Дождись сохранения".into());
                }
                if self.e.pending.is_some(){return Err("Дождись сохранения повтора".into())}
                let on = self.e.active();
                self.e.replay()?;
                self.note(if on {
                    "Повтор выключен"
                } else {
                    "Повтор включён"
                })
            }
            "mic_on" | "mic_off" | "mute" => {
                let on = if cmd == "mute" {
                    self.e.mute
                } else {
                    cmd == "mic_on"
                };
                self.e.mic(on)?;
                self.note(if on {
                    "Микрофон включён"
                } else {
                    "Микрофон выключен"
                })
            }
            "save" => {
                if let Some(start)=self.e.pending {
                    self.save_watch.hidden=false;
                    if self.save_watch.enqueue(&self.group,start.elapsed().as_millis()){
                        self.replay_event("queued");
                        self.note("Следующий повтор в очереди");
                    }else if self.save_watch.queued.is_some(){
                        self.note("Повтор уже в очереди");
                    }else{self.note("Сохраняю повтор…");}
                    return Ok(false);
                }
                self.e.name = self.group.clone();
                self.replay_event("save");
                if let Err(e)=self.e.save(){self.replay_event(&e);return Err(e)}
                self.recovery_due=false;
                self.save_watch = SaveWatch { check_at: 60, ..Default::default() };
                self.note("Сохраняю повтор…");
                SetTimer(self.hwnd, SAVE_TIMER, 150, None);
            }
            "rec" => {
                if self.e.recording() {
                    self.e.stop_record()?;
                    self.note("Запись сохранена")
                } else {
                    let old = std::mem::replace(&mut self.e.name, self.group.clone());
                    let r = self.e.record();
                    self.e.name = old;
                    r?;
                    self.note("Запись началась")
                }
            }
            _ => {}
        }
        Ok(false)
    }
}
