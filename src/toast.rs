use super::*;
const W: i32 = 236;
const H: i32 = 56;
pub const ANIM: usize = 93;
fn ease(x: f32) -> f32 {
    let q = x.clamp(0., 1.);
    q * q * (3. - 2. * q)
}
const SAVED: &str = "Повтор сохранён";
fn mp4_seconds(path: &std::path::Path) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let mut end = f.metadata().ok()?.len();
    let mut pos = 0u64;
    let mut movie = false;
    // Skip the video payload, including extended-size mdat boxes above 4 GiB.
    for _ in 0..128 {
        if pos.checked_add(8)? > end {
            return None;
        }
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut b = [0u8; 8];
        f.read_exact(&mut b).ok()?;
        let mut size = u32::from_be_bytes(b[..4].try_into().ok()?) as u64;
        let mut head = 8;
        if size == 1 {
            let mut big = [0; 8];
            f.read_exact(&mut big).ok()?;
            size = u64::from_be_bytes(big);
            head = 16;
        } else if size == 0 {
            size = end - pos;
        }
        if size < head || size > end - pos {
            return None;
        }
        if !movie && &b[4..] == b"moov" {
            movie = true;
            end = pos + size;
            pos += head;
            continue;
        }
        if movie && &b[4..] == b"mvhd" {
            let mut data = [0u8; 32];
            if size < head + 32 {
                return None;
            }
            f.read_exact(&mut data).ok()?;
            let get = |i: usize| u32::from_be_bytes(data[i..i + 4].try_into().unwrap()) as u64;
            let (scale, ticks) = match data[0] {
                0 if get(16) != u32::MAX as u64 => (get(12), get(16)),
                1 => (get(20), u64::from_be_bytes(data[24..32].try_into().ok()?)),
                _ => return None,
            };
            if scale == 0 || ticks == 0 || ticks > scale * 86400 {
                return None;
            }
            return Some((ticks + scale / 2) / scale);
        }
        pos += size;
    }
    None
}
fn duration_label(n: u64) -> String {
    match (n / 60, n % 60) {
        (0, 0) => "Меньше секунды".into(),
        (0, s) => format!("{s} сек"),
        (m, 0) => format!("{m} мин"),
        (m, s) => format!("{m} мин {s} сек"),
    }
}
pub fn replay_message(path: &std::path::Path) -> String {
    mp4_seconds(path)
        .map(|n| format!("{SAVED} · {}", duration_label(n)))
        .unwrap_or_else(|| SAVED.to_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durations() {
        assert_eq!(duration_label(23), "23 сек");
        assert_eq!(duration_label(60), "1 мин");
        assert_eq!(duration_label(125), "2 мин 5 сек");
        assert_eq!(duration_label(180), "3 мин");
        if let Some(path) = std::env::var_os("QA_REPLAY") {
            let n = mp4_seconds(std::path::Path::new(&path)).unwrap();
            println!("clip seconds {n}");
            assert_eq!(duration_label(n), "2 мин 59 сек");
        }
    }
}
fn image(s: &str) -> Option<&'static [u8]> {
    Some(match s {
        "Eclipse готов к работе" => {
            include_bytes!("../assets/toast-welcome.png")
        }
        "Запись началась" => include_bytes!("../assets/toast-rec.png"),
        "Запись сохранена" => include_bytes!("../assets/toast-end.png"),
        "Сохраняю повтор…" | "Повтор сохранён" => include_bytes!("../assets/toast-saved.png"),
        "Повтор включён" => include_bytes!("../assets/toast-on.png"),
        "Повтор выключен" => include_bytes!("../assets/toast-off.png"),
        "Микрофон включён" => include_bytes!("../assets/toast-mic.png"),
        "Микрофон выключен" => include_bytes!("../assets/toast-mute.png"),
        _ => return None,
    })
}
pub fn standard(text: &str) -> bool {
    image(text.split(" · ").next().unwrap_or(text)).is_some() || text == "Сохраняю повтор…"
}
fn dimensions(cfg:&serde_json::Value) -> (i32,i32,u64,f32) {
    let percent=match cfg["notify_size"].as_i64() {Some(85)=>85,Some(115)=>115,_=>100};
    let position=cfg["notify_position"].as_u64().filter(|n| *n<4).unwrap_or(0);
    let seconds=match cfg["notify_seconds"].as_u64(){Some(2)=>2.,Some(5)=>5.,_=>3.};
    ((W*percent+50)/100,(H*percent+50)/100,position,seconds)
}
#[test]
fn notice_preferences() {
    use serde_json::json;
    assert_eq!(dimensions(&json!({})),(236,56,0,3.));
    assert_eq!(dimensions(&json!({"notify_size":85,"notify_position":2,"notify_seconds":5})),(201,48,2,5.));
    assert_eq!(dimensions(&json!({"notify_size":115,"notify_position":3,"notify_seconds":2})),(271,64,3,2.));
    assert!(standard("Повтор сохранён · 10 с"));
    assert!(!standard("Ошибка записи"));
}
fn decorate(rgba:&mut [u8],style:&str,title:&str,accent:u32){
    if !matches!(style,"icons"|"text"){return;}
    let stride=W as usize*4;
    for y in 4..52{
        let row=&mut rgba[y*stride..(y+1)*stride];
        for px in row[10*4..62*4].chunks_exact_mut(4){px.copy_from_slice(&[9,10,11,255]);}
        if style=="text" {
            row.copy_within(62*4..226*4,16*4);
            for px in row[180*4..226*4].chunks_exact_mut(4){px.copy_from_slice(&[9,10,11,255]);}
        }
    }
    if style=="text"{return;}
    let (data,tint):(&[u8],bool)=match title{
        "Запись началась"=>(include_bytes!("../assets/rec-red.png"),true),
        "Микрофон включён"=>(include_bytes!("../assets/mic-red.png"),true),
        "Микрофон выключен"=>(include_bytes!("../assets/mic-dim.png"),false),
        "Повтор выключен"=>(include_bytes!("../assets/replay-silver.png"),false),
        "Запись сохранена"|"Повтор сохранён"=>(include_bytes!("../assets/gallery-red.png"),true),
        _=>(include_bytes!("../assets/replay-red.png"),true)
    };
    let (icon,_,_)=icon_pixels(data,tint,accent,Some(36));
    for (i,px) in icon.chunks_exact(4).enumerate(){
        let j=((i/36+10)*W as usize+16+i%36)*4;
        for c in 0..3{
            rgba[j+c]=px[2-c].saturating_add(((255-px[3]) as u16*rgba[j+c] as u16/255) as u8);
        }
    }
}
#[test]
fn notification_styles(){
    for name in ["Запись началась","Микрофон включён","Микрофон выключен","Повтор выключен",SAVED,"Сохраняю повтор…"]{
        let mut pixels=vec![0;(W*H*4) as usize];
        decorate(&mut pixels,"emoji",name,0xff7589);
        assert!(pixels.iter().all(|v|*v==0));
        decorate(&mut pixels,"icons",name,0xff7589);
        assert!(pixels.chunks_exact(4).any(|p|p[0]>50));
        decorate(&mut pixels,"text",name,0xff7589);
        assert!(!pixels.chunks_exact(4).any(|p|p[0]>50));
    }
}
pub struct Toast {
    plain:bool,
    width:i32,
    height:i32,
    position:u64,
    seconds:f32,
    h: HWND,
    owner: HWND,
    dc: HDC,
    bmp: HBITMAP,
    orig: HGDIOBJ,
    bits: *mut u8,
    rgba: Vec<u8>,
    accent: [u8; 3],
    start: Instant,
    full: bool,
    pub saving:bool,
}
impl Toast {
    pub unsafe fn new(owner: HWND, text: &str, accent: u32, capture: bool, cfg: &serde_json::Value) -> Option<Self> {
        let (width,height,position,seconds)=dimensions(cfg);
        let stride_width=width.max(W);
        let (title, detail) = text.split_once(" · ").unwrap_or((text, ""));
        let bytes = image(title)?;
        let mut reader = png::Decoder::new(bytes).read_info().ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut rgba).ok()?;
        if rgba.len() != (W * H * 4) as usize {
            return None;
        }
        let saving=title=="Сохраняю повтор…";
        let click=if saving{WINDOW_EX_STYLE(0)}else{WS_EX_TRANSPARENT};
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | click | WS_EX_NOACTIVATE,
            w!("EclipseNativePanel"),
            w!("Eclipse Notice"),
            WS_POPUP,
            0,
            0,
            W,
            H,
            None,
            None,
            HINSTANCE(GetModuleHandleW(None).ok()?.0),
            None,
        )
        .ok()?;
        if !capture && SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE).is_err() {
            let _ = DestroyWindow(h);
            return None;
        }
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: stride_width,
                biHeight: -height.max(H),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(dc);
            let _ = DestroyWindow(h);
            return None;
        };
        let orig = SelectObject(dc, bmp);
        if saving || (title == SAVED && !detail.is_empty()) {
            let stride = W as usize * 4;
            if !saving { for y in 6..32 {
                let start = y * stride + 62 * 4;
                rgba.copy_within(start + 9 * stride..(y + 10) * stride - 20 * 4, start);
            }
            }
            let pixels = std::slice::from_raw_parts_mut(bits.cast::<u8>(), (stride_width*H*4) as usize);
            pixels.fill(0);
            let font = CreateFontW(
                if saving {-14} else {-13},
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                w!("Segoe UI Semibold"),
            );
            let old = SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xffffff));
            let mut caption = (if saving {title} else {detail}).encode_utf16().collect::<Vec<_>>();
            let mut rect = RECT {
                left: 68,
                top: if saving {4} else {28},
                right: 219,
                bottom: if saving {30}else{50},
            };
            DrawTextW(
                dc,
                &mut caption,
                &mut rect,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            let _ = GdiFlush();
            SelectObject(dc, old);
            let _ = DeleteObject(font);
            for y in (if saving {6} else {32})..50 {
                for x in 62..222 {
                    let i = y * stride + x * 4;
                    let a = pixels[(y*stride_width as usize+x)*4] as u32;
                    for (ch, base) in [9u32, 10, 11].into_iter().enumerate() {
                        rgba[i + ch] = (base + (235 - base) * a / 255) as u8;
                    }
                }
            }
        }
        let style=cfg["notice_style"].as_str().unwrap_or("emoji");
        decorate(&mut rgba,style,title,accent);
        // Scale once before animating. Pad rows to the scratch DIB stride for the small size.
        if width!=W {
            let mut scaled=vec![0u8;(stride_width*height*4) as usize];
            let coord=|i:i32,src:i32,dst:i32| ((i as f32+0.5)*src as f32/dst as f32-0.5).clamp(0.,(src-1) as f32);
            for y in 0..height {
                let v=coord(y,H,height);
                let b=v.fract();
                for x in 0..width {
                    let u=coord(x,W,width);
                    let a=u.fract();
                    for c in 0..4 {
                        let at=|i:i32,j:i32| rgba[((j.min(H-1)*W+i.min(W-1))*4+c) as usize] as f32;
                        let row=|j| at(u as i32,j)*(1.-a)+at(u as i32+1,j)*a;
                        scaled[((y*stride_width+x)*4+c) as usize]=(row(v as i32)*(1.-b)+row(v as i32+1)*b).round() as u8;
                    }
                }
            }
            rgba=scaled;
        }
        let mut toast = Self {
            width,height,position,seconds,plain:style=="text",
            h,
            owner,
            dc,
            bmp,
            orig,
            bits: bits.cast(),
            rgba,
            accent: [(accent >> 16) as u8, (accent >> 8) as u8, accent as u8],
            start: Instant::now(),
            full: false, saving,
        };
        if !toast.tick() {
            return None;
        }
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        if saving {
            toast.progress(0,0);
            let _=SetWindowPos(h,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);
        }
        if !saving && SetTimer(owner, ANIM, 15, None) == 0 {
            return None;
        }
        Some(toast)
    }
    pub fn owns_progress(&self,h:HWND)->bool{self.saving && self.h==h}
    pub unsafe fn progress(&mut self,sec:u64,bytes:u64){
        if !self.saving{return;}
        let scale=self.width as f32/W as f32;
        let x=|n:f32|(scale*n).round() as i32;
        let stride=self.width.max(W) as usize;
        let buf=std::slice::from_raw_parts_mut(self.bits,self.rgba.len());
        let label=if bytes>0{format!("{} МБ  ·  {} с",bytes.div_ceil(1048576),sec)}
            else if sec>0{format!("Запись на диск  ·  {} с",sec)}
            else{"Запись на диск".to_string()};
        let font=CreateFontW(-x(13.),0,0,0,400,0,0,0,1,0,0,4,0,w!("Segoe UI"));
        let old=SelectObject(self.dc,font);
        SetBkMode(self.dc,TRANSPARENT);
        SetTextColor(self.dc,COLORREF(0xc7c4c0));
        for (mut r,text) in [(RECT{left:x(if self.plain{22.}else{68.}),top:x(29.),right:x(201.),bottom:x(49.)},label.as_str()),
            (RECT{left:x(208.),top:x(6.),right:x(227.),bottom:x(30.)},"×")]{
            for y in r.top..r.bottom{for i in r.left..r.right{
                let k=(y as usize*stride+i as usize)*4;
                buf[k..k+4].copy_from_slice(&[11,10,9,255]);
            }}
            let mut t=text.encode_utf16().collect::<Vec<_>>();
            DrawTextW(self.dc,&mut t,&mut r,DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_NOPREFIX);
            let _=GdiFlush();
            for y in r.top..r.bottom{for i in r.left..r.right{buf[(y as usize*stride+i as usize)*4+3]=255;}}
        }
        SelectObject(self.dc,old);let _=DeleteObject(font);
        self.tick();
    }
    pub unsafe fn tick(&mut self) -> bool {
        let t = if self.saving{0.7}else{self.start.elapsed().as_secs_f32()};
        let fade_at=self.seconds-0.36;
        if t >= self.seconds {
            return false;
        }
        if !self.full {
            let dst = std::slice::from_raw_parts_mut(self.bits, self.rgba.len());
            let left = (1. - ease(t / 0.17)) * self.width as f32;
            let edge = 5. + (self.width - 5) as f32 * (1. - ease((t - 0.16) / 0.25));
            let fade = ease((t - 0.26) / 0.37);
            for (i, (src, out)) in self
                .rgba
                .chunks_exact(4)
                .zip(dst.chunks_exact_mut(4))
                .enumerate()
            {
                let x = (i % self.width.max(W) as usize) as f32;
                let a = if x < left { 0 } else { src[3] };
                out[3] = a;
                for j in 0..3 {
                    let v = if x < edge {
                        self.accent[j] as f32
                    } else {
                        (9 + j) as f32 * (1. - fade) + src[j] as f32 * fade
                    };
                    out[2 - j] = (v * a as f32 / 255.).round() as u8;
                }
            }
            self.full = t >= 0.63;
            if self.full && !self.saving {
                SetTimer(self.owner, ANIM, ((fade_at-t)*1000.).ceil().max(15.) as u32, None);
            }
        } else if self.saving {
            // Refreshed by SAVE_TIMER, no continuous animation.
        } else if t < fade_at {
            SetTimer(self.owner,ANIM,15,None);
            return true;
        } else {
            SetTimer(self.owner, ANIM, 15, None);
        }
        let alpha = 1. - ease((t - fade_at) / 0.36);
        let rc = super::overlay_monitor_for(super::GetForegroundWindow());
        let pos = POINT {
            x: if self.position%2==1 {rc.left+24-(34.*(1.-alpha)) as i32} else {rc.right-self.width-24+(34.*(1.-alpha)) as i32},
            y: if self.position>=2 {rc.bottom-self.height-24} else {rc.top+24},
        };
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: (alpha * 255.) as u8,
            AlphaFormat: 1,
        };
        UpdateLayeredWindow(
            self.h,
            None,
            Some(&pos),
            Some(&SIZE { cx: self.width, cy: self.height }),
            self.dc,
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )
        .is_ok()
    }
}
impl Drop for Toast {
    fn drop(&mut self) {
        unsafe {
            let _ = KillTimer(self.owner, ANIM);
            let _ = DestroyWindow(self.h);
            SelectObject(self.dc, self.orig);
            let _ = DeleteObject(self.bmp);
            let _ = DeleteDC(self.dc);
        }
    }
}

