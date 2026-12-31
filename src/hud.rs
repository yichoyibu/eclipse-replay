#[path="hud_skin.rs"]
mod skin;

#[path = "settings.rs"]
mod settings;
#[path = "toast.rs"]
mod toast;
use serde_json::Value;
use std::{collections::HashMap, time::Instant};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::*,
            Gdi::*,
        },
        System::LibraryLoader::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

pub(super) unsafe fn overlay_monitor_for(prefer: HWND) -> RECT {
    let hwnd = if !prefer.0.is_null() && IsWindow(prefer).as_bool() {
        prefer
    } else {
        GetForegroundWindow()
    };
    let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(mon, &mut info).as_bool() {
        return info.rcMonitor;
    }
    RECT {
        left: 0,
        top: 0,
        right: GetSystemMetrics(SM_CXSCREEN),
        bottom: GetSystemMetrics(SM_CYSCREEN),
    }
}
const FG: u32 = 0xf5f5f6;
const GREY: u32 = 0xb9b9be;
fn rgb(n: u32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((n >> 16) & 255) as f32 / 255.,
        g: ((n >> 8) & 255) as f32 / 255.,
        b: (n & 255) as f32 / 255.,
        a: 1.,
    }
}
#[derive(Clone, Copy, Debug)]
struct Box2(f32, f32, f32, f32);
impl Box2 {
    fn rect(self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.0,
            top: self.1,
            right: self.0 + self.2,
            bottom: self.1 + self.3,
        }
    }
    fn hit(self, x: f32, y: f32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}
const TILES: [Box2; 6] = [
    Box2(0., 96., 288., 236.),
    Box2(308., 96., 288., 236.),
    Box2(626., 96., 238., 111.),
    Box2(626., 221., 112., 111.),
    Box2(752., 221., 112., 111.),
    Box2(807., 4., 53., 52.),
];
#[derive(Default)]
struct State {
    hints: [String;5],
    rb: bool,
    rec: bool,
    mute: bool,
    en: bool,
    limit: u64,
    menu: usize,
    hover: usize,
    accent: u32,
}
fn load(v: &Value) -> State {
    State {
        hints: Default::default(),
        rb: v["rb"] == true,
        rec: v["rec"] == true,
        mute: v["mute"] == true,
        en: v["en"] == true,
        limit: v["limit"].as_u64().unwrap_or(60),
        menu: 0,
        hover: 0,
        accent: u32::from_str_radix(
            v["accent"].as_str().unwrap_or("").trim_start_matches('#'),
            16,
        )
        .unwrap_or(0xff7589),
    }
}
type Row<'a> = (&'static str, &'a str, &'static str);
impl State {
    fn tr(&self, ru: &'static str, en: &'static str) -> &'static str {
        if self.en {
            en
        } else {
            ru
        }
    }
    fn rows(&self) -> Vec<Row<'_>> {
        let t = |a, b| self.tr(a, b);
        match self.menu {
            1 => {
                let mut items = vec![(
                    if self.rb {
                        t("Выключить", "Turn off")
                    } else {
                        t("Включить", "Turn on")
                    },
                    self.hints[3].as_str(),
                    "toggle",
                )];
                if self.rb {
                    items.push((t("Сохранить", "Save"), self.hints[1].as_str(), "save"))
                }
                items.push((t("Настройки", "Settings"), "", "length"));
                items
            }
            2 => vec![
                (
                    if self.rec {
                        t("Завершить", "Stop and save")
                    } else {
                        t("Начать", "Start")
                    },
                    self.hints[2].as_str(),
                    "rec",
                ),
                (t("Настройки", "Settings"), "", "video"),
            ],
            4 => vec![
                (t("Вкл", "On"), "", "mic_on"),
                (t("Выкл", "Off"), "", "mic_off"),
                (t("Питч", "Pitch"), "", "pitch"),
                ("", "", "audio"),
            ],
            _ => vec![],
        }
    }
    fn row(&self, i: usize) -> Box2 {
        let b = TILES[self.menu - 1];
        let h = if self.menu == 4 { 42. } else { 50. };
        Box2(b.0, 332. + h * i as f32, b.2, h)
    }
    fn at(&self, x: f32, y: f32) -> usize {
        for (i, b) in TILES.iter().enumerate() {
            if b.hit(x, y) {
                return i + 1;
            }
        }
        for i in 0..self.rows().len() {
            if self.row(i).hit(x, y) {
                return i + 10;
            }
        }
        0
    }
    fn click(&mut self, k: usize) -> Option<&'static str> {
        match k {
            1 | 2 | 4 => {
                self.menu = if self.menu == k { 0 } else { k };
                None
            }
            3 => Some("gallery"),
            5 => Some("options"),
            10..=13 => self.rows().get(k - 10).map(|a| a.2),
            _ => Some("close"),
        }
    }
}
struct Layer {
    hwnd: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    size: SIZE,
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.dc);
        }
    }
}
struct Paint {
    scale:f32,
    rt: ID2D1DCRenderTarget,
    layer: Layer,
    brush: ID2D1SolidColorBrush,
    fonts: HashMap<u32, IDWriteTextFormat>,
    glyphs: HashMap<&'static str,ID2D1PathGeometry>,
    logo_mode: u8,
    pics: HashMap<&'static str, ID2D1Bitmap>,
    accent: u32,
}
fn icon_pixels(data: &[u8], tint: bool, accent: u32, size: Option<usize>) -> (Vec<u8>,u32,u32) {
    let mut decoder = png::Decoder::new(data);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).unwrap();
    let col = rgb(accent);
    let low = col.r.min(col.g).min(col.b);
    let high = col.r.max(col.g).max(col.b);
    let mut pixels = Vec::new();
    for px in buf.chunks_exact(if info.color_type == png::ColorType::Rgba {
        4
    } else {
        3
    }) {
        let a = px.get(3).copied().unwrap_or(255);
        for (i, ch) in [(2, col.b), (1, col.g), (0, col.r)] {
            let v = if tint && accent != 0xff7589 {
                px[1] as f32
                    + px[0].saturating_sub(px[1]) as f32
                        * if low == high {
                            0.77
                        } else {
                            (ch - low) / (high - low)
                        }
            } else {
                px[i] as f32
            };
            pixels.push((v * a as f32 / 255.).round() as u8)
        }
        pixels.push(a)
    }
    let (width, height) = if let Some(n) = size {
        debug_assert_eq!(info.width, info.height);
        let src = info.width as usize;
        let mut out = Vec::with_capacity(n * n * 4);
        // Area average in premultiplied BGRA, with exact integer coverage.
        for y in 0..n {
            for x in 0..n {
                let (l, t) = (x * src, y * src);
                let (r, b) = (l + src, t + src);
                let mut sum = [0usize; 4];
                for j in t / n..b.div_ceil(n) {
                    let dy = b.min((j + 1) * n) - t.max(j * n);
                    for i in l / n..r.div_ceil(n) {
                        let weight = dy * (r.min((i + 1) * n) - l.max(i * n));
                        for c in 0..4 {
                            sum[c] += pixels[(j * src + i) * 4 + c] as usize * weight;
                        }
                    }
                }
                out.extend(sum.map(|v| ((v + src * src / 2) / (src * src)) as u8));
            }
        }
        pixels = out;
        (n as u32, n as u32)
    } else {
        (info.width, info.height)
    };
    (pixels,width,height)
}

impl Paint {
    unsafe fn new(hwnd: HWND, w: u32, h: u32, scale: f32, accent: u32) -> Result<Self> {
        let f: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let rt = f.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96. * scale,
            dpiY: 96. * scale,
            ..Default::default()
        })?;
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let bitmap =
            CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0).inspect_err(|_| {
                let _ = DeleteDC(dc);
            })?;
        let layer = Layer {
            hwnd,
            dc,
            bitmap,
            original: SelectObject(dc, bitmap),
            size: SIZE {
                cx: w as i32,
                cy: h as i32,
            },
        };
        rt.BindDC(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: w as i32,
                bottom: h as i32,
            },
        )?;
        rt.SetDpi(96. * scale, 96. * scale);
        let brush = rt.CreateSolidColorBrush(&rgb(FG), None)?;
        let mut fonts = HashMap::new();
        
        for sz in 10..=36 {
            let fmt = dw.CreateTextFormat(
                w!("Segoe UI"),
                None,
                if sz <= 16 {
                    DWRITE_FONT_WEIGHT_NORMAL
                } else {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                sz as f32,
                w!("ru-RU"),
            )?;
            fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            fonts.insert(sz, fmt);
        }
        let mut p = Self {
            scale,
            rt,
            layer,
            fonts,
            brush,
            glyphs: skin::glyphs(&f)?,
            logo_mode: skin::logo_mode(),
            pics: HashMap::new(),
            accent,
        };
        let frames: &[u8] = match accent {
            0x76b900 => include_bytes!("../assets/title-76b900.png"),
            0x56a8ff => include_bytes!("../assets/title-56a8ff.png"),
            0xfafafa => include_bytes!("../assets/title-fafafa.png"),
            0xbb91ff => include_bytes!("../assets/title-bb91ff.png"),
            0xffb842 => include_bytes!("../assets/title-ffb842.png"),
            _ => include_bytes!("../assets/title-ff7589.png"),
        };
        p.bitmap("title", frames, false)?;
        macro_rules! pic {
            ($n:literal,$file:literal,$t:expr) => {
                p.bitmap($n, include_bytes!(concat!("../assets/", $file, ".png")), $t)?
            };
        }
        pic!("rb", "replay-red", true);
        pic!("badge", "replay-red", true);
        pic!("off", "replay-silver", false);
        pic!("rec", "rec-red", true);
        pic!("ready", "rec-silver", false);
        pic!("smallmic", "mic-red", true);
        pic!("smallmute", "mic-dim", false);
        pic!("mic", "mic-red", true);
        pic!("mute", "mic-dim", false);
        pic!("gal", "gallery-red", true);
        pic!("gear", "gear-red", true);
        pic!("up", "up-red", true);
        pic!("down", "down-silver", false);
        pic!("sound", "sound-red", true);
        pic!("settings", "gear-silver", false);

        Ok(p)
    }
    unsafe fn bitmap(&mut self, name: &'static str, data: &[u8], tint: bool) -> Result<()> {
        let logical = match name {
            "badge"|"gal"|"gear"=>36.,
            "mic"|"mute"=>30.,
            "smallmic"|"smallmute"|"sound"=>21.,
            "settings"=>22.,
            "up"|"down"=>24.,
            _=>0.,
        };
        let size = (logical>0.).then(|| (logical * self.scale).round() as usize);
        let (pixels, width, height) = icon_pixels(data, tint, self.accent, size);
        let bmp = self.rt.CreateBitmap(
            D2D_SIZE_U { width, height },
            Some(pixels.as_ptr().cast()),
            width * 4,
            &D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
            },
        )?;
        self.pics.insert(name, bmp);
        Ok(())
    }
    unsafe fn fill(&self, b: Box2, c: u32) {
        self.brush.SetColor(&rgb(c));
        self.rt.FillRectangle(&b.rect(), &self.brush)
    }
    unsafe fn text(&self, b: Box2, s: &str, sz: u32, c: u32) {
        self.brush.SetColor(&rgb(c));
        self.rt.DrawText(
            &s.encode_utf16().collect::<Vec<_>>(),
            &self.fonts[&sz],
            &b.rect(),
            &self.brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        )
    }
    unsafe fn icon(&self, key: &str, x: f32, y: f32, n: f32) {
        if n<=36. {
            let z=self.scale;
            let size=(n*z).round();
            let left=(x*z-size*0.5).round();
            let top=(y*z-size*0.5).round();
            self.rt.DrawBitmap(&self.pics[key],Some(&Box2(left/z,top/z,size/z,size/z).rect()),
                1.,D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,None);
            return;
        }
        self.rt.DrawBitmap(
            &self.pics[key],
            Some(&Box2(x - n / 2., y - n / 2., n, n).rect()),
            1.,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            None,
        )
    }
    unsafe fn frame(&self, s: &State, age: f32) -> Result<()> {
        let t = |a, b| s.tr(a, b);
        let g = self.accent;
        self.rt.BeginDraw();
        self.rt.Clear(Some(&D2D1_COLOR_F::default()));
        self.fill(Box2(0., 0., 864., 60.), 0);
        self.fill(Box2(0., 59., 864., 1.), 0x151515);
        let z = self.scale;
        if self.logo_mode!=3 {
        let edge = ((if self.logo_mode==1{26.}else{36.}) * z).round() / z;
        self.rt.DrawBitmap(
            &self.pics[if self.logo_mode==2{"off"}else{"badge"}],
            Some(&Box2(32.-edge/2.,30.-edge/2., edge, edge).rect()),
            1.,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            None,
        );
        }
        let frame = (age * 60.).floor().min(36.) as usize;
        let src = Box2(
            ((frame % 7) * 196) as f32,
            ((frame / 7) * 58) as f32,
            196.,
            58.,
        );
        self.rt.DrawBitmap(
            &self.pics["title"],
            Some(&Box2(334., 0., 196., 58.).rect()),
            1.,
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            Some(&src.rect()),
        );
        if s.rec {
            self.text(Box2(58., 9., 69., 42.), "● REC", 15, 0xff5959);
        }
        self.text(TILES[5], "×", 21, if s.hover == 6 { FG } else { 0x606066 });
        for (i, b) in TILES[..5].iter().enumerate() {
            self.fill(
                *b,
                if s.hover == i + 1 || s.menu == i + 1 {
                    g
                } else {
                    0x121212
                },
            );
            self.fill(Box2(b.0 + 2., b.1 + 2., b.2 - 4., b.3 - 4.), 0x060606)
        }
        let duration = if s.limit % 60 == 0 {
            format!("{} {}", s.limit / 60, t("мин", "min"))
        } else {
            format!("{}:{:02}", s.limit / 60, s.limit % 60)
        };
        let label = t("Выключен", "Off");
        for (i, x, title, icon, status, on) in [
            (
                1,
                0.,
                t("Мгновенный повтор", "Instant Replay"),
                if s.rb { "rb" } else { "off" },
                label,
                s.rb,
            ),
            (
                2,
                308.,
                t("Запись", "Recording"),
                if s.rec { "rec" } else { "ready" },
                if s.rec {
                    t("Идёт запись", "Recording")
                } else {
                    t("Не записывается", "Not recording")
                },
                s.rec,
            ),
        ] {
            self.text(Box2(x, 111., 288., 42.), title, 18, FG);
            self.icon(icon, x + 144., 216., 86.);
            if i == 1 && on {
                let cx = x + if s.limit % 60 == 0 { 134. } else { 128. };
                self.text(Box2(cx - 52., 281., 50., 36.), t("Вкл", "On"), 16, g);
                self.brush.SetColor(&rgb(0xffffff));
                self.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx, y: 300. },
                        radiusX: 2.1,
                        radiusY: 2.1,
                    },
                    &self.brush,
                );
                self.text(
                    Box2(
                        cx + 3.,
                        281.,
                        if s.limit % 60 == 0 { 66. } else { 78. },
                        36.,
                    ),
                    &duration,
                    16,
                    g,
                );
            } else {
                self.text(
                    Box2(x + 20., 281., 248., 36.),
                    status,
                    16,
                    if on { g } else { GREY },
                );
            }
            self.icon(if s.menu == i { "up" } else { "down" }, x + 256., 299., 24.);
        }
        self.icon("gal", 691., 151., 36.);
        self.text(Box2(712., 125., 109., 52.), t("Галерея", "Gallery"), 19, FG);
        self.icon(if s.mute { "mute" } else { "mic" }, 656., 276., 30.);
        self.text(
            Box2(673., 252., 52., 48.),
            if s.mute {
                t("Выкл", "Off")
            } else {
                t("Вкл", "On")
            },
            15,
            if s.mute { GREY } else { g },
        );
        self.icon("gear", 808., 276., 36.);
        let rows=s.rows();
        if !rows.is_empty(){
            let b=s.row(0);
            self.fill(Box2(b.0,b.1,b.2,b.3*rows.len() as f32),0x070707);
        }
        for (i,(label,hint,cmd)) in rows.iter().enumerate(){
            let b=s.row(i);
            let hot=s.hover==i+10;
            let mid=b.1+b.3/2.+1.5;
            if i!=0{self.fill(Box2(b.0+12.,b.1+1.,b.2-24.,1.),0x29282e);}
            if hot{self.fill(b,0x202023);}
            if s.menu==4 {
                if i==3 {self.symbol("gear",b.0+56.,mid,20.,if hot{g}else{FG}); continue;}
                let checked=i==s.mute as usize;
                self.symbol(["mic","mute","pitch"][i],b.0+20.,mid,19.,if checked||hot||i==2{g}else{GREY});
                self.left(Box2(b.0+38.,b.1+1.5,46.,b.3),label,14,FG);
                if checked{self.symbol("check",b.0+94.,mid,16.,g)}
            }else{
                let icon=match *cmd {
                    "length"|"video"=>"gear",
                    "save"=>"save",
                    "toggle" if s.rb=>"stop",
                    "rec" if s.rec=>"stop",
                    _=>"record",
                };
                self.symbol(icon,b.0+26.,mid,21.,if hot{g}else{FG});
                self.left(Box2(b.0+47.,b.1+0.5,128.,b.3),label,15,FG);
                self.aligned(Box2(b.0+149.,b.1+1.5,b.2-166.,b.3),hint,if hint.len()>15{11}else{13},GREY,DWRITE_TEXT_ALIGNMENT_TRAILING);
            }
        }
        self.present()
    }
    unsafe fn present(&self) -> Result<()> {
        self.rt.EndDraw(None, None)?;
        let l = &self.layer;
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        };
        UpdateLayeredWindow(
            l.hwnd,
            None,
            None,
            Some(&l.size),
            l.dc,
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )
    }
}
#[path = "control.rs"]
mod control;
use control::*;

unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_MEASUREITEM if w.0 == 0 && l.0 != 0 => control::measure(l),
        WM_DRAWITEM if w.0 == 0 && l.0 != 0 => control::draw_menu(l),
        TRAY => {
            let _ = PostMessageW(h, COMMAND, w, l);
            LRESULT(0)
        }
        WM_POWERBROADCAST if w.0 == 18 => {
            let _ = PostMessageW(h, WM_APP + 91, w, l);
            LRESULT(1)
        }
        WM_ENDSESSION if w.0 != 0 => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_MOUSEACTIVATE if GetWindowLongW(h, GWL_EXSTYLE) & WS_EX_NOACTIVATE.0 as i32 != 0 => {
            LRESULT(MA_NOACTIVATE as isize)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_CLOSE => {
            let _ = PostMessageW(h, WM_APP + 2, WPARAM(0), LPARAM(0));
            LRESULT(0)
        }
        _ => DefWindowProcW(h, msg, w, l),
    }
}
// Keep the game in the foreground until Alt is released. Never synthesize Alt+Esc.
const PAUSE_WAIT: usize = 106;
const OPEN_AFTER_PAUSE: u32 = WM_APP + 107;
unsafe fn lunar_game(game: HWND) -> bool {
    if game.0.is_null() || !IsWindowVisible(game).as_bool() || IsIconic(game).as_bool() {
        return false;
    }
    let mut class = [0u16; 80];
    let n = GetClassNameW(game, &mut class);
    let class = String::from_utf16_lossy(&class[..n as usize]);
    let mut name = [0u16; 256];
    let n = GetWindowTextW(game, &mut name);
    minecraft_window(&class, &String::from_utf16_lossy(&name[..n as usize]))
}
fn minecraft_window(class: &str, title: &str) -> bool {
    let title = title.to_ascii_lowercase();
    matches!(class, "GLFW30" | "LWJGL" | "LWJGL3") && !title.contains("launcher")
        && (title.contains("lunar client") || title.contains("minecraft") || title.contains("badlion"))
}
// Only Minecraft can receive the existing pause action. Other games keep
// ordinary activation. Never change the game's resolution or style.
unsafe fn track_game(game: HWND) -> bool {
    let mut class = [0u16; 96];
    let n = GetClassNameW(game, &mut class);
    matches!(String::from_utf16_lossy(&class[..n as usize]).as_str(),
        "UnityWndClass" | "UnrealWindow" | "Valve001" | "SDL_app" |
        "RobloxPlayerBeta" | "WINDOWSCLIENT" | "GLFW30" | "LWJGL" | "LWJGL3")
}
unsafe fn switched_apps(game: HWND, hud: HWND) -> bool {
    let foreground = GetForegroundWindow();
    if foreground.0.is_null() || foreground == hud {
        return false;
    }
    if foreground == game {
        return !IsWindowVisible(game).as_bool() || IsIconic(game).as_bool();
    }
    let mut pid = 0;
    GetWindowThreadProcessId(foreground, Some(&mut pid));
    pid != 0 && pid != std::process::id()
}
fn allow_game_focus(is_badlion: bool, mode: &serde_json::Value) -> bool {
    is_badlion && mode.as_bool().unwrap_or(true)
}
#[test]
fn badlion_focus_defaults() {
    use serde_json::json;
    assert!(allow_game_focus(true, &json!({})["badlion_borderless"]));
    assert!(allow_game_focus(true, &json!(true)));
    assert!(!allow_game_focus(true, &json!(false)));
    assert!(!allow_game_focus(false, &json!(true)));
    assert!(!allow_game_focus(false, &json!(null)));
}
unsafe fn badlion(game: HWND) -> bool {
    let mut name = [0u16; 256];
    let len = GetWindowTextW(game, &mut name);
    String::from_utf16_lossy(&name[..len as usize])
        .to_ascii_lowercase()
        .contains("badlion")
}
unsafe fn fullscreen_game(game: HWND) -> bool {
    if !lunar_game(game) {
        return false;
    }
    let mut r = RECT::default();
    let m = overlay_monitor_for(game);
    let mut client = RECT::default();
    GetWindowRect(game, &mut r).is_ok()
        && GetClientRect(game, &mut client).is_ok()
        && covers_display(r, client, m)
}
fn covers_display(r: RECT, client: RECT, m: RECT) -> bool {
    // Maximised frames can cover a display while client content does not.
    m.right > m.left && m.bottom > m.top
        && r.left <= m.left && r.top <= m.top
        && r.right >= m.right && r.bottom >= m.bottom
        && client.right - client.left >= m.right - m.left
        && client.bottom - client.top >= m.bottom - m.top
}
// A non-activating HUD receives no WM_CHAR. Reserve only the duration
// field's keys and only while the user is actually editing that field.
fn duration_key(i: usize) -> (u32, HOT_KEY_MODIFIERS, usize) {
    match i {
        0..=9 => (48 + i as u32, MOD_NOREPEAT, 48 + i),
        10..=19 => (96 + (i - 10) as u32, MOD_NOREPEAT, 48 + i - 10),
        20 => (8, MOD_NOREPEAT, 8),
        21 => (13, MOD_NOREPEAT, 13),
        22 => (0xba, MOD_NOREPEAT | MOD_SHIFT, 58),
        _ => (54, MOD_NOREPEAT | MOD_SHIFT, 58),
    }
}
unsafe fn duration_input(h: HWND, enabled: bool) {
    for i in 0..24 {
        let id = 300 + i as i32;
        if enabled {
            let (key, mods, _) = duration_key(i);
            let _ = RegisterHotKey(h, id, mods, key);
        } else {
            let _ = UnregisterHotKey(h, id);
        }
    }
}
const GAME_ESC: i32 = 82;
const CHECK_GAME: usize = 112;
// LWJGL 2 can set a fully transparent HCURSOR with CURSOR_SHOWING still set.
// Probe only this cursor, never game memory or the colour of the desktop.
unsafe fn empty_cursor(cursor: HCURSOR) -> bool {
    if cursor.0.is_null() || LoadCursorW(None, IDC_ARROW).ok()==Some(cursor) {
        return false;
    }
    let dc = CreateCompatibleDC(None);
    if dc.0.is_null() {
        return false;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 48,
            biHeight: -48,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let Ok(bmp) = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
        let _ = DeleteDC(dc);
        return false;
    };
    let old = SelectObject(dc, bmp);
    let mut blank = !bits.is_null() && !old.0.is_null();
    if blank {
        let _ = GdiFlush();
        std::ptr::write_bytes(bits.cast::<u8>(), 91, 48 * 48 * 4);
        let ok = DrawIconEx(dc, 0, 0, HICON(cursor.0), 48, 48, 0, None, DI_NORMAL).is_ok();
        let _ = GdiFlush();
        blank = ok
            && std::slice::from_raw_parts(bits.cast::<u32>(), 48 * 48)
                .iter()
                .all(|px| px & 0xffffff == 0x5b5b5b);
    }
    SelectObject(dc, old);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(dc);
    blank
}
unsafe fn captured() -> bool {
    let mut ci = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if GetCursorInfo(&mut ci).is_err() {
        return false;
    }
    if ci.flags.0 == 0 {
        return true;
    }
    if ci.flags != CURSOR_SHOWING {
        return false;
    }
    empty_cursor(ci.hCursor)
}
unsafe fn escape_once(game: HWND) -> bool {
    if GetForegroundWindow() != game || !lunar_game(game) || !captured() {
        return false;
    }
    if [VK_MENU, VK_CONTROL, VK_SHIFT, VK_LWIN, VK_RWIN, VK_ESCAPE]
        .iter()
        .any(|key| GetAsyncKeyState(key.0 as i32) < 0)
    {
        return false;
    }
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_ESCAPE,
                wScan: 1,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    // Give the game a frame to observe the key before releasing it.
    if GetForegroundWindow() != game {
        return false;
    }
    let size = std::mem::size_of::<INPUT>() as i32;
    if SendInput(&[key(KEYBD_EVENT_FLAGS(0))], size) != 1 {
        return false;
    }
    std::thread::sleep(std::time::Duration::from_millis(32));
    let _ = SendInput(&[key(KEYEVENTF_KEYUP)], size);
    true
}
pub unsafe fn run(engine: crate::engine::Engine, verify: bool) -> Result<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let inst = HINSTANCE(GetModuleHandleW(None)?.0);
    let class = w!("EclipseNativePanel");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: inst,
        lpszClassName: class,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
        ..Default::default()
    };
    RegisterClassW(&wc);
    let flags = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
    let dim = CreateWindowExW(
        flags | WS_EX_NOACTIVATE,
        class,
        w!(""),
        WS_POPUP,
        0,
        0,
        1,
        1,
        None,
        None,
        inst,
        None,
    )?;
    let h = CreateWindowExW(
        flags,
        class,
        w!("Eclipse 2"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        None,
        None,
        inst,
        None,
    )?;
    SetLayeredWindowAttributes(dim, COLORREF(0), 174, LWA_ALPHA)?;

    let mut app = Control::new(h, engine, verify)?;
    if !verify && app.e.cfg["welcome"] == true {
        app.note("Eclipse готов к работе");
        app.e.cfg["welcome"] = false.into();
        if let Err(e) = app.e.persist() {
            eprintln!("{e}");
        }
    }
    let restart = RegisterWindowMessageW(w!("TaskbarCreated"));
    let log = app.e.base.join("status.txt");
    let _ = std::fs::write(
        &log,
        format!(
            "pid={} hotkeys={} replay={} fps={} test={}",
            std::process::id(),
            app.registered,
            app.e.active(),
            app.e.fps,
            verify
        ),
    );
    if verify && std::env::args().any(|a| a == "--preview") {
        if let Some(path) = std::env::var_os("QA_REPLAY") {
            app.note(&toast::replay_message(std::path::Path::new(&path)));
        } else {
            app.note("Eclipse готов к работе");
        }
        let mut msg = MSG::default();
        SetTimer(h, 98, 3000, None);
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if msg.message == WM_TIMER && msg.wParam.0 == 98 {
                break;
            }
            if msg.message == WM_TIMER && msg.wParam.0 == toast::ANIM {
                if let Some(t) = app.toast.as_mut() {
                    if !t.tick() {
                        app.toast = None;
                        break;
                    }
                }
            } else {
                DispatchMessageW(&msg);
            }
        }
    }
    if verify && !std::env::args().any(|a| a == "--ui-test") {
        SetWindowPos(h, None, 0, 0, 864, 504, SWP_NOACTIVATE | SWP_NOZORDER)?;
        let canvas = Paint::new(h, 864, 504, 1., 0xff7589)?;
        for percent in [85,100,115]{
            let mut cfg=app.e.cfg.clone();
            cfg["notify_size"]=serde_json::json!(percent);
            cfg["notice_style"]=serde_json::json!(match percent{85=>"text",115=>"icons",_=>"emoji"});
            let mut indicator=toast::Toast::new(h,"Сохраняю повтор…",0xff7589,true,&cfg).expect("progress");
            indicator.progress(64,2048*1024*1024);
            assert!(indicator.saving && indicator.tick());
            app.toast=Some(indicator);app.dismiss_progress();assert!(app.toast.is_none());
        }
        let mut pages=settings::Settings::default();
        for page in 1..=9 {
            pages.open(page,&app);
            pages.draw(&canvas,&app)?;
        }
        let mut s = app.state();
        for i in [0, 1, 2, 4] {
            s.menu = i;
            canvas.frame(&s, 1.)?;
        }
        return Ok(());
    }
    let mut settings = settings::Settings::default();
    let mut state = State::default();
    let mut pending_pause: Option<(HWND, Instant, Option<Instant>)> = None;
    let mut passive = false;
    let mut watching_game = false;
    let mut typing = false;
    let mut visible = false;
    let mut gallery_since: Option<Instant> = None;
    let mut scale = 1.;
    let mut surface: Option<Paint> = None;
    let mut start = Instant::now();
    let mut msg = MSG::default();
    let mut pressed = 0;
    let mut replay_wanted = app.e.active();
    let mut health=ReplayHealth::default();
    let mut waking=false;
    let mut wake_pending=false;
    let mut last_wake:Option<Instant>=None;
    SetTimer(h, 89, 10000, None);
    if !verify {
        SetTimer(h, 111, 2700, None);
        SetTimer(h,192,800,None);
        SetTimer(h,193,5000,None);
    }
    if verify {
        SetTimer(h, 991, 30000, None);
    }
    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
        if app.toast.as_ref().is_some_and(|t|t.owns_progress(msg.hwnd)) && matches!(msg.message,WM_LBUTTONDOWN|WM_LBUTTONUP|WM_RBUTTONDOWN|WM_RBUTTONUP|WM_MOUSEMOVE){
            if matches!(msg.message,WM_LBUTTONUP|WM_RBUTTONUP){app.dismiss_progress();}
            continue;
        }
        if msg.message==WM_HOTKEY && matches!(msg.wParam.0,271|272){msg.wParam.0-=270;}
        let previous_page = settings.page;
        let mut redraw = false;
        let mut opening = false;
        if msg.message == WM_TIMER && msg.wParam.0 == 110 {
            let _ = KillTimer(h, 110);
            if visible && GetForegroundWindow() == h && !verify {
                let _ = app.library(false);
            }
            continue;
        }
        let mut action = None;
        if msg.message == WM_TIMER && msg.wParam.0 == PAUSE_WAIT {
            if let Some((game, began, sent)) = pending_pause {
                if game == GetForegroundWindow() && lunar_game(game) {
                    if let Some(at) = sent {
                        if at.elapsed().as_millis() < 85
                            || (captured() && at.elapsed().as_millis() < 310)
                        {
                            continue;
                        }
                    } else if captured() && began.elapsed().as_millis() < 600 {
                        if escape_once(game) {
                            pending_pause = Some((game, began, Some(Instant::now())));
                        }
                        continue;
                    }
                    let _ = PostMessageW(h, OPEN_AFTER_PAUSE, WPARAM(0), LPARAM(game.0 as isize));
                }
            }
            pending_pause = None;
            let _ = KillTimer(h, PAUSE_WAIT);
            continue;
        }
        if visible && settings.page==7 && app.bind_input(&msg) {
            state=app.state();
            if let Some(p)=surface.as_ref(){settings.draw(p,&app)?;}
            continue;
        }
        if msg.message == WM_HOTKEY && (300..324).contains(&msg.wParam.0) {
            if !typing || GetForegroundWindow() != app.previous {
                continue;
            }
            msg.message = WM_CHAR;
            msg.wParam = WPARAM(duration_key(msg.wParam.0 - 300).2);
        }
        if msg.message == WM_HOTKEY && msg.wParam.0 == GAME_ESC as usize {
            if !visible || !passive {
                continue;
            }
            msg.message = WM_KEYDOWN;
            msg.wParam = WPARAM(27);
            msg.lParam = LPARAM(0);
        }
        let trigger = match msg.message {
            WM_TIMER
                if msg.wParam.0 == CHECK_GAME
                    && visible && watching_game
                    && switched_apps(app.previous, h) =>
            {
                Some("close")
            }
            OPEN_AFTER_PAUSE if GetForegroundWindow().0 as isize == msg.lParam.0 && !visible => {
                Some("show")
            }
            WM_HOTKEY => ["close", "show", "save", "rec", "toggle", "mute"]
                .get(msg.wParam.0)
                .copied(),
            COMMAND if msg.lParam.0 as u32 == WM_LBUTTONUP => Some("show"),
            COMMAND if msg.lParam.0 as u32 == WM_RBUTTONUP => Some(app.tray()),
            _ => None,
        };
        if let Some(cmd) = trigger {
            if cmd == "show" && app.e.cfg["hud_diagnostics"] == true {
                eprintln!(
                    "hud toggle visible={visible} pending={} minecraft={} captured={}",
                    pending_pause.is_some(),
                    lunar_game(GetForegroundWindow()),
                    captured()
                );
            }
            if pending_pause.take().is_some() {
                let _ = KillTimer(h, PAUSE_WAIT);
                if cmd == "show" {
                    continue;
                }
            }
            if !visible && gallery_since.is_none() {
                app.previous = GetForegroundWindow();
                app.group = group()
            }
            if cmd == "show" && !visible && app.dismiss_gallery() {
                continue;
            }
            let game_mode=matches!(cmd,"show"|"options") && !visible
                && !app.e.base.join("Gallery/panel-off.flag").exists();
            if cmd == "show"
                && game_mode
                && msg.message == WM_HOTKEY
                && !visible
                && gallery_since.is_none()
                && lunar_game(app.previous)
                && captured()
            {
                pending_pause = Some((app.previous, Instant::now(), None));
                SetTimer(h, PAUSE_WAIT, 10, None);
                continue;
            }
            if (cmd != "show" && cmd != "options") || visible {
                action = Some(if cmd == "show" { "close" } else { cmd })
            } else {
                // Exclusive LWJGL needs no-activate. A borderless Badlion window can
                // instead release mouse capture by allowing the HUD to take focus.
                passive = game_mode && app.previous == GetForegroundWindow()
                    && fullscreen_game(app.previous)
                    && !allow_game_focus(badlion(app.previous), &app.e.cfg["badlion_borderless"]);
                let ex = if passive {
                    flags | WS_EX_NOACTIVATE
                } else {
                    flags
                };
                SetWindowLongW(h, GWL_EXSTYLE, ex.0 as i32);
                watching_game = passive || (game_mode && track_game(app.previous));
                if watching_game {
                    SetTimer(h, CHECK_GAME, 100, None);
                }
                if passive {
                    let _ = RegisterHotKey(h, GAME_ESC, MOD_NOREPEAT, VK_ESCAPE.0 as u32);
                }
                gallery_since = None;
                let _ = KillTimer(h, 105);
                state = app.state();
                settings.open(if cmd == "options" { 1 } else { 0 }, &app);
                let rc = overlay_monitor_for(app.previous);
                let sw = rc.right - rc.left;
                let sh = rc.bottom - rc.top;
                let z = (sh as f32 / 1440.)
                    .clamp(0.85, 1.6)
                    .min((sw - 16) as f32 / 864.)
                    .min((sh - 16) as f32 / 504.);
                let (w, hg) = ((864. * z).round() as i32, (504. * z).round() as i32);
                let y = ((sh as f32 * 0.19) as i32).min(sh - hg);
                let affinity = if app.e.cfg["capture"] == false {
                    WDA_EXCLUDEFROMCAPTURE
                } else {
                    WDA_NONE
                };
                SetWindowDisplayAffinity(dim, affinity)?;
                SetWindowDisplayAffinity(h, affinity)?;
                SetWindowPos(dim, HWND_TOPMOST, rc.left, rc.top, sw, sh, SWP_NOACTIVATE)?;
                SetWindowPos(
                    h,
                    HWND_TOPMOST,
                    rc.left + (sw - w) / 2,
                    rc.top + y,
                    w,
                    hg,
                    SWP_NOACTIVATE,
                )?;
                if scale != z || surface.as_ref().map(|p| p.accent) != Some(state.accent) {
                    surface = Some(Paint::new(h, w as u32, hg as u32, z, state.accent)?);
                }
                if let Some(p)=surface.as_mut(){p.logo_mode=skin::logo_mode();}
                scale = z;
                start = Instant::now();
                opening = true;
                visible = true;
                pressed = 0;
                redraw = true;
                if settings.page == 0 {
                    SetTimer(h, 1, 15, None);
                }
            }
        } else {
            match msg.message {
                m if m == WM_APP + 105 || (m == WM_TIMER && msg.wParam.0 == 105) => {
                    if let Some(since) = gallery_since {
                        let pid = app.gallery_pid();
                        let mut ready = false;
                        if let Ok(win) = FindWindowW(None, w!("Eclipse Library")) {
                            let mut owner = 0;
                            GetWindowThreadProcessId(win, Some(&mut owner));
                            ready = pid == Some(owner) && IsWindowVisible(win).as_bool();
                        }
                        if ready {
                            gallery_since = Some(Instant::now());
                        } else if pid.is_none()
                            || (m == WM_APP + 105 && pid == Some(msg.wParam.0 as u32))
                            || since.elapsed().as_secs() >= 6
                        {
                            gallery_since = None;
                            let _ = KillTimer(h, 105);
                            if !visible {
                                let _ = ShowWindow(dim, SW_HIDE);
                            }
                        }
                    }
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 193 => {
                    if waking || wake_pending {continue}
                    let frames=app.e.replay_frames();
                    let busy=app.e.pending.is_some() || app.e.recording();
                    let stale=health.check(replay_wanted,busy,frames);
                    let delayed=health.delay(replay_wanted && !busy,app.e.packet_age());
                    if replay_wanted && !busy && (app.recovery_due || stale || delayed){
                        app.recovery_due=false;
                        app.replay_event(if stale {"no frames"}else if delayed {"late packets"}else{"recovery"});
                        match app.e.rebuild_replay(){
                            Ok(())=>{app.replay_event("restarted");app.note("Буфер повтора перезапущен");}
                            Err(e)=>{app.replay_event(&e);app.note("Ошибка буфера повтора");}
                        }
                    }
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 192 => {
                    if app.e.cfg["external_audio"]==false {app.e.refresh_game_audio();}
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 991 && verify => break,
                m if m == restart => app.readd(),
                m if m == WM_APP + 91 => {
                    if verify || waking || wake_pending || last_wake.is_some_and(|t|t.elapsed().as_secs()<30){continue}
                    last_wake=Some(Instant::now());
                    waking=true;
                    app.replay_event("resume");
                    health=ReplayHealth::default();
                    SetTimer(h, 92, 3500, None);
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 92 => {
                    let _ = KillTimer(h, 92);
                    if !waking && !wake_pending {continue}
                    waking=false;
                    let busy=app.e.pending.is_some() || app.e.recording() || app.e.base.join("active-recording.txt").is_file();
                    match wake_action(replay_wanted,busy,app.e.packet_age(),wake_pending){
                        WakeAction::Wait=>{
                            wake_pending=true;
                            SetTimer(h,92,2000,None);
                        }
                        WakeAction::Keep=>{
                            wake_pending=false;
                            app.replay_event("wake: no restart needed");
                        }
                        WakeAction::Restart=>{
                            wake_pending=false;
                            let result=std::env::current_exe().and_then(|exe|std::process::Command::new(exe)
                                .arg(format!("--after-wake={}",std::process::id())).spawn());
                            match result{
                                Ok(_)=>{
                                    app.replay_event("wake: restarting capture process");
                                    break;
                                }
                                Err(e)=>{app.replay_event(&format!("wake launch failed {e}"));app.note("Перезапусти Eclipse");}
                            }
                        }
                    }
                    continue;
                }
                WM_TIMER if msg.wParam.0 == toast::ANIM => {
                    if let Some(t) = app.toast.as_mut() {
                        if !t.tick() {
                            app.toast = None;
                        }
                    }
                    continue;
                }
                WM_TIMER if msg.wParam.0 == SAVE_TIMER => {
                    app.poll();
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 111 => {
                    let _ = KillTimer(h, 111);
                    let _ = app.library(false);
                    continue;
                }
                WM_TIMER if msg.wParam.0 == 89 => {
                    if !verify { SetTimer(h,89,60000,None); } else {let _ = KillTimer(h,89);}
                    let _ = std::fs::write(
                        &log,
                        format!(
                            "pid={} hotkeys={} replay={} {}",
                            std::process::id(),
                            app.registered,
                            app.e.active(),
                            app.e.stats()
                        ),
                    );
                    continue;
                }

                m if m == WM_APP + 2 => action = Some("close"),
                WM_TIMER if msg.wParam.0 == 2 => {
                    let _ = KillTimer(h, 2);
                    if !visible {
                        surface = None
                    }
                }
                WM_TIMER if visible && msg.wParam.0 == 1 => {
                    redraw = true;
                    if start.elapsed().as_millis() > 620 {
                        let _ = KillTimer(h, 1);
                    }
                }
                WM_CHAR if visible && settings.editing => {
                    match msg.wParam.0 {
                        8 => settings.backspace(),
                        13 => {
                            if let Err(err) = settings.apply_draft() {
                                app.note(&err)
                            }
                        }
                        n => {
                            if let Some(ch) = char::from_u32(n as u32) {
                                settings.type_char(ch)
                            }
                        }
                    }
                    redraw = true;
                }
                WM_KEYDOWN | WM_SYSKEYDOWN if visible && msg.wParam.0 == 27 => {
                    if msg.lParam.0 & (1 << 30) != 0 {
                        continue;
                    }
                    if settings.close_picker(){redraw=true;} else if settings.editing {
                        settings.cancel_edit();
                        redraw = true;
                    } else if settings.page != 0 {
                        settings.page = 0;
                        state = app.state();
                        redraw = true
                    } else if state.menu > 0 {
                        state.menu = 0;
                        redraw = true
                    } else {
                        action = Some("close")
                    }
                }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN if visible => {
                    let x = msg.lParam.0 as i16 as f32 / scale;
                    let y = (msg.lParam.0 >> 16) as i16 as f32 / scale;
                    let prefs = settings.page != 0;
                    let k = if msg.hwnd != h {
                        0
                    } else if prefs {
                        settings.hit(x, y)
                    } else {
                        state.at(x, y)
                    };
                    let hover = if prefs {
                        &mut settings.hover
                    } else {
                        &mut state.hover
                    };
                    if *hover != k {
                        *hover = k;
                        redraw = true
                    }
                    if msg.message == WM_RBUTTONDOWN {
                        if prefs {
                            settings.page = 0;
                            state = app.state();
                            redraw = true
                        } else if state.menu != 0 {
                            state.menu = 0;
                            redraw = true
                        } else {
                            action = Some("close")
                        }
                    } else if msg.message == WM_LBUTTONDOWN {
                        pressed = k;
                        if k == 0 && msg.hwnd != h {
                            action = Some("close")
                        } else if k == 0 && !prefs {
                            state.menu = 0;
                            redraw = true
                        }
                    } else if msg.message == WM_LBUTTONUP {
                        if pressed == k && k != 0 {
                            if prefs {
                                if k == 2 {
                                    action = Some("close")
                                } else {
                                    if let Err(e) = settings.click(k, &mut app) {
                                        app.note(&e)
                                    }
                                    state = app.state();
                                    if surface.as_ref().map(|p| p.accent) != Some(state.accent) {
                                        surface = Some(Paint::new(
                                            h,
                                            (864. * scale).round() as u32,
                                            (504. * scale).round() as u32,
                                            scale,
                                            state.accent,
                                        )?);
                                    }
                                }
                            } else {
                                action = state.click(k);
                                let page = match action {
                                    Some("options") => 1,
                                    Some("length") => 2,
                                    Some("video") => 3,
                                    Some("audio") => 4,
                                    Some("pitch") => 5,
                                    _ => 0,
                                };
                                if page > 0 {
                                    settings.open(page, &app);
                                    action = None;
                                    state.menu = 0;
                                    let _ = KillTimer(h, 1);
                                }
                            }
                            redraw = true;
                        }
                        pressed = 0;
                    }
                }
                WM_PAINT if msg.hwnd == h => {
                    let mut ps = PAINTSTRUCT::default();
                    let _ = BeginPaint(h, &mut ps);
                    let _ = EndPaint(h, &ps);
                    redraw = visible
                }
                _ => {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        if action.is_some() || settings.page!=7 {app.bind_cancel();}
        if app.e.listening && (settings.page != 5 || !visible || action.is_some()) {
            let _ = app.e.listen(false);
        }
        if let Some(cmd) = action {
            if visible {
                visible = false;
                if typing {
                    duration_input(h, false);
                    typing = false;
                }
                if passive {
                    let _ = UnregisterHotKey(h, GAME_ESC);
                    passive = false;
                }
                if watching_game {
                    let _ = KillTimer(h, CHECK_GAME);
                    watching_game = false;
                }
                let owned = GetForegroundWindow() == h;
                let _ = KillTimer(h, 1);
                SetWindowPos(
                    h,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_HIDEWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                )?;
                SetTimer(h, 2, 6000, None);
                if cmd != "gallery" {
                    let _ = ShowWindow(dim, SW_HIDE);
                    if owned && IsWindow(app.previous).as_bool()
                        && IsWindowVisible(app.previous).as_bool() && !IsIconic(app.previous).as_bool()
                    {
                        let _ = SetForegroundWindow(app.previous);
                    }
                }
            }
            if cmd == "gallery" {
                let rc = overlay_monitor_for(app.previous);
                let sw = rc.right - rc.left;
                let sh = rc.bottom - rc.top;
                SetWindowPos(dim, HWND_TOPMOST, rc.left, rc.top, sw, sh, SWP_NOACTIVATE)?;
                let _ = ShowWindow(dim, SW_SHOWNA);
                gallery_since = Some(Instant::now());
                SetTimer(h, 105, 400, None);
            }
            match app.act(cmd) {
                Ok(true) => break,
                Ok(false) => {
                    if cmd == "toggle" {
                        replay_wanted = app.e.active();app.recovery_due=false;health=ReplayHealth::default();
                    }
                }
                Err(e) => {
                    if cmd == "gallery" {
                        let _ = ShowWindow(dim, SW_HIDE);
                        gallery_since = None;
                        let _ = KillTimer(h, 105);
                    }
                    app.note(&e)
                }
            }
            continue;
        }
        if redraw && visible {
            if settings.page != 2 && settings.editing {
                settings.cancel_edit();
            }
            let wants_input = passive && settings.editing && settings.page == 2;
            if typing != wants_input {
                duration_input(h, wants_input);
                typing = wants_input;
            }
            if settings.page==0 && !opening && previous_page!=0{
                if let Some(p)=surface.as_mut(){p.logo_mode=skin::logo_mode();}
            }
            if let Some(p) = surface.as_ref() {
                if settings.page > 0 {
                    settings.draw(p, &app)?
                } else {
                    p.frame(&state, start.elapsed().as_secs_f32())?;
                }
            }
            if opening {
                let _ = ShowWindow(dim, SW_SHOWNA);
                if passive {
                    SetWindowPos(
                        h,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_SHOWWINDOW
                            | SWP_NOACTIVATE
                            | SWP_NOMOVE
                            | SWP_NOSIZE
                            | SWP_FRAMECHANGED,
                    )?;
                } else {
                    let _ = ShowWindow(h, SW_SHOW);
                    let _ = SetForegroundWindow(h);
                    let _ = SetWindowPos(
                        h,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE,
                    );
                }
                if app.e.cfg["hud_diagnostics"] == true {
                    eprintln!(
                        "hud shown passive={passive} focus={} minimized={}",
                        GetForegroundWindow() == h,
                        IsIconic(app.previous).as_bool()
                    );
                }
                if !verify && !lunar_game(app.previous) {
                    SetTimer(h, 110, 450, None);
                }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minecraft_pause_is_narrowly_scoped() {
        assert!(minecraft_window("LWJGL", "Badlion Minecraft 1.8.9"));
        assert!(minecraft_window("GLFW30", "Lunar Client"));
        assert!(!minecraft_window("Chrome_WidgetWin_1", "Minecraft - YouTube"));
        assert!(!minecraft_window("LWJGL3", "Minecraft Launcher"));
        assert!(!minecraft_window("WINDOWSCLIENT", "Roblox"));
        assert!(!minecraft_window("GLFW30", "Other game"));
    }
    #[test]
    fn fullscreen_on_left_monitor_excludes_window_frames() {
        let monitor = RECT { left: -1920, top: -80, right: 0, bottom: 1000 };
        let client = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert!(covers_display(monitor, client, monitor));
        assert!(!covers_display(monitor, RECT { bottom: 1040, ..client }, monitor));
        assert!(!covers_display(RECT { left: 0, right: 1920, ..monitor }, client, monitor));
        assert!(!covers_display(monitor, client, RECT::default()));
    }
    #[test]
    fn cursor_and_capture_modes() {
        unsafe {
            assert!(!empty_cursor(LoadCursorW(None, IDC_ARROW).unwrap()));
        }
        let mut prefs = settings::Settings::default();
        prefs.page = 3;
        for i in 0..9 {
            assert_eq!(
                prefs.hit(320. + (i % 3) as f32 * 188., 176. + (i / 3) as f32 * 62.),
                90 + i
            );
        }
    }
    #[test]
    fn duration_actions_are_distinct() {
        let mut settings = settings::Settings::default();
        settings.page = 2;
        for i in 0..7 {
            assert_eq!(settings.hit(293. + 79.43 * i as f32, 239.), 40 + i);
        }
        assert_eq!(settings.hit(701., 440.), 56);
    }
    #[test]
    fn menus() {
        let mut s = State::default();
        assert_eq!(s.at(299., 171.), 0);
        for k in [1, 2, 4] {
            s.click(k);
            let cmds: Vec<_> = s.rows().into_iter().map(|r| r.2).collect();
            for (i,cmd) in cmds.iter().enumerate() {
                let b = s.row(i);
                assert_eq!(s.click(s.at(b.0 + 20., b.1 + 10.)), Some(*cmd));
            }
        }
        s.rb = true;
        s.click(1);
        assert_eq!(s.click(11), Some("save"));
        assert_eq!(s.click(3), Some("gallery"));
        assert_eq!(s.click(5), Some("options"));
    }
}



#[derive(Default)]
struct ReplayHealth { previous:Option<i32>, stale:u8, cooldown:u8, late:u8 }
impl ReplayHealth {
    fn delay(&mut self,enabled:bool,age:Option<i64>)->bool {
        if !enabled || age.is_some_and(|ms|ms<=5000){self.late=0;return false}
        self.late=if self.late==252{241}else{self.late+1};
        self.late==2 || (self.late>2 && self.late%12==0)
    }
    // Five-second samples. Do not disturb a manual recording or a pending mux.
    fn check(&mut self,wanted:bool,busy:bool,frames:Option<i32>)->bool {
        if !wanted || busy {self.stale=0;self.previous=frames;return false}
        let changed=frames.is_some() && self.previous!=frames;
        self.previous=frames;
        if changed {self.stale=0;self.cooldown=0;return false}
        if self.cooldown>0 {self.cooldown-=1;return false}
        self.stale+=1;
        if self.stale<3{return false}
        self.stale=0;self.cooldown=9;true
    }
}
#[test]
fn replay_health_checks(){
    let mut h=ReplayHealth::default();
    assert!(!h.delay(true,Some(6000)));
    assert!(!h.delay(false,Some(6000)));
    assert!(!h.delay(true,Some(6000)));
    assert!(h.delay(true,Some(6500)));
    assert!(!h.delay(true,Some(7200)));
    assert!(!h.delay(true,Some(80)));
    assert!(!h.delay(true,None));
    assert!(h.delay(true,None));
    assert!(!h.delay(true,Some(90)));
    for i in 0..50{assert!(!h.check(true,false,Some(i)))}
    for _ in 0..2{assert!(!h.check(true,false,Some(49)))}
    assert!(h.check(true,false,Some(49)));
    for _ in 0..9{assert!(!h.check(true,false,None))}
    for _ in 0..20{assert!(!h.check(false,false,None));assert!(!h.check(true,true,None))}
    assert!(!h.check(true,false,None));assert!(!h.check(true,false,None));assert!(h.check(true,false,None));
}

#[derive(Debug,PartialEq)]
enum WakeAction {Keep,Wait,Restart}
fn wake_action(wanted:bool,busy:bool,age:Option<i64>,deferred:bool)->WakeAction{
    if !wanted{return WakeAction::Keep}
    if busy{return WakeAction::Wait}
    if !deferred && age.is_some_and(|ms|(-500..=2000).contains(&ms)){return WakeAction::Keep}
    WakeAction::Restart
}
#[test]
fn wake_does_not_interrupt_capture(){
    use WakeAction::*;
    assert_eq!(wake_action(true,false,Some(49785071),false),Restart);
    assert_eq!(wake_action(true,false,None,false),Restart);
    assert_eq!(wake_action(false,false,None,false),Keep);
    assert_eq!(wake_action(true,true,None,false),Wait);
    assert_eq!(wake_action(true,false,Some(100),false),Keep);
    assert_eq!(wake_action(true,false,None,true),Restart);
}
