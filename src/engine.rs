use serde_json::{json, Value};
use std::{
    ffi::{c_void, CStr, CString},
    fs,
    path::PathBuf,
    ptr::null_mut as nil,
    thread::sleep,
    time::{Duration, Instant},
};
type P = *mut c_void;
type S = *const i8;
// Prefix of libobs 33 encoder_packet on Windows x64. Read timestamps only.
#[repr(C)]
struct PacketHead {
    data:P,size:usize,pts:i64,dts:i64,num:i32,den:i32,kind:i32,key:u8,
    dts_us:i64,sys_us:i64,
}
use std::sync::atomic::{AtomicUsize,AtomicI64,Ordering};
static REPLAY_ID:AtomicUsize=AtomicUsize::new(0);
static VIDEO_TS:AtomicI64=AtomicI64::new(0);
unsafe extern "C" fn track_video(output:P,p:*const PacketHead,_:P,_:P){
    if output as usize==REPLAY_ID.load(Ordering::Relaxed) && !p.is_null() && (*p).kind==1 {
        VIDEO_TS.store((*p).sys_us,Ordering::Relaxed);
    }
}
#[test]
fn packet_timestamp_layout(){
    assert_eq!(std::mem::offset_of!(PacketHead,sys_us),56);
}

#[repr(C)]
struct Video {
    module: S,
    fps: u32,
    den: u32,
    width: u32,
    height: u32,
    ow: u32,
    oh: u32,
    format: u32,
    adapter: u32,
    gpu: bool,
    colorspace: u32,
    range: u32,
    scale: u32,
}
#[repr(C)]
struct Call {
    stack: P,
    len: usize,
    cap: usize,
    fixed: bool,
}
extern "C" {
    fn pitch_set(v: i32);
    fn pitch_register(reg: unsafe extern "C" fn(P, usize));
}
#[link(name = "obs", kind = "raw-dylib")]
extern "C" {
    fn obs_register_source_s(info: P, size: usize);
    fn obs_source_set_monitoring_type(s: P, mode: i32);
    fn obs_audio_monitoring_available() -> bool;
    fn obs_startup(loc: S, path: S, prof: P) -> bool;
    fn obs_shutdown();
    fn obs_get_version() -> u32;
    fn obs_reset_video(v: *mut Video) -> i32;
    fn obs_reset_audio(a: *const u32) -> bool;
    fn obs_open_module(m: *mut P, path: S, data: S) -> i32;
    fn obs_init_module(m: P) -> bool;
    fn obs_post_load_modules();
    fn obs_data_create_from_json(s: S) -> P;
    fn obs_data_release(d: P);
    fn obs_source_create(id: S, n: S, d: P, h: P) -> P;
    fn obs_source_release(s: P);
    fn obs_source_update(s: P, d: P);
    fn obs_get_source_properties(id:S)->P;
    fn obs_properties_get(props:P, key:S)->P;
    fn obs_property_list_item_count(prop:P)->usize;
    fn obs_property_list_item_name(prop:P,index:usize)->S;
    fn obs_property_list_item_string(prop:P,index:usize)->S;
    fn obs_properties_destroy(props:P);
    fn obs_get_source_output_flags(id:S)->u32;
    fn obs_source_set_volume(s: P, v: f32);
    fn obs_source_set_flags(s: P, flags: u32);
    fn obs_source_get_flags(s: P) -> u32;
    fn obs_source_set_muted(s: P, m: bool);
    fn obs_source_filter_set_index(s: P, f: P, index: usize);
    fn obs_source_set_enabled(s: P, on: bool);
    fn obs_source_filter_add(s: P, f: P);
    fn obs_set_output_source(index: u32, s: P);
    fn obs_source_set_audio_mixers(source: P, mixers: u32);
    fn obs_get_video() -> P;
    fn obs_get_audio() -> P;
    fn obs_video_encoder_create(id: S, n: S, d: P, h: P) -> P;
    fn obs_audio_encoder_create(id: S, n: S, d: P, m: usize, h: P) -> P;
    fn obs_encoder_set_video(e: P, v: P);
    fn obs_encoder_set_audio(e: P, v: P);
    fn obs_get_encoder_codec(id: S) -> S;
    fn obs_encoder_set_scaled_size(e: P, w: u32, h: u32);
    fn obs_encoder_set_frame_rate_divisor(e: P, n: u32) -> bool;
    fn obs_encoder_release(e: P);
    fn obs_output_create(id: S, n: S, d: P, h: P) -> P;
    fn obs_output_set_video_encoder(o: P, e: P);
    fn obs_output_set_audio_encoder(o: P, e: P, i: usize);
    fn obs_output_start(o: P) -> bool;
    fn obs_output_stop(o: P);
    fn obs_output_force_stop(o:P);
    fn os_gettime_ns()->u64;
    fn obs_output_add_packet_callback(o:P,cb:unsafe extern "C" fn(P,*const PacketHead,P,P),param:P);
    fn obs_output_active(o: P) -> bool;
    fn obs_output_get_last_error(o: P) -> S;
    fn obs_output_get_total_frames(o: P) -> i32;
    fn obs_output_get_proc_handler(o: P) -> P;
    fn proc_handler_call(p: P, s: S, d: P) -> bool;
    fn obs_output_release(o: P);
    fn calldata_get_string(d: P, n: S, s: *mut S) -> bool;
    fn bfree(p: P);
    fn obs_get_active_fps() -> f64;
    fn obs_get_total_frames() -> u32;
    fn obs_get_lagged_frames() -> u32;
}
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
fn path(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}
fn err(e: std::io::Error) -> String {
    e.to_string()
}
fn stamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!(
        "{:02}.{:02}.{} {:02}-{:02}-{:02}.{:03}",
        t.wDay, t.wMonth, t.wYear, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    )
}
unsafe fn data(v: Value) -> P {
    obs_data_create_from_json(c(&v.to_string()).as_ptr())
}
unsafe fn source(id: &str, name: &str, v: Value) -> Result<P, String> {
    let d = data(v);
    let s = obs_source_create(c(id).as_ptr(), c(name).as_ptr(), d, nil());
    obs_data_release(d);
    if s.is_null() {
        Err(format!("source {id}"))
    } else {
        Ok(s)
    }
}
unsafe fn filter(s: P, id: &str, name: &str, v: Value) -> Result<(), String> {
    let f = source(id, name, v)?;
    obs_source_filter_add(s, f);
    obs_source_release(f);
    Ok(())
}
unsafe fn start(o: P) -> Result<(), String> {
    if !obs_output_start(o) {
        let e = obs_output_get_last_error(o);
        return Err(if e.is_null() {
            "Cannot start output".into()
        } else {
            CStr::from_ptr(e).to_string_lossy().into()
        });
    }
    Ok(())
}
unsafe fn stop(o: P) -> Result<(), String> {
    if !o.is_null() && obs_output_active(o) {
        obs_output_stop(o);
        for _ in 0..300 {
            if !obs_output_active(o) {
                return Ok(());
            }
            sleep(Duration::from_millis(20))
        }
        return Err("Выход ещё занят".into());
    }
    Ok(())
}
pub fn video_choice(cfg:&Value)->&'static str {
    match cfg["video_codec"].as_str(){
        Some("h264")=>"h264", Some("hevc")=>"hevc", Some("av1")=>"av1",
        None if cfg["av1"]==true=>"av1", _=>"auto"
    }
}
fn codec_rank(choice:&str,id:&str)->u8 {
    let kind=if id.contains("av1"){"av1"}else if id.contains("hevc")||id.contains("h265"){"hevc"}else{"h264"};
    if kind==choice {0}
    else if choice=="auto" && (kind=="h264"||id=="obs_nvenc_hevc_tex"){0}
    else if kind=="h264"{1}
    else {2}
}
#[test]
fn codec_preferences(){
    assert_eq!(video_choice(&json!({"av1":true})),"av1");
    assert_eq!(video_choice(&json!({"av1":true,"video_codec":"auto"})),"auto");
    assert_eq!(video_choice(&json!({"video_codec":"bad"})),"auto");
    for id in ["h265_texture_amf","obs_qsv11_hevc_soft","obs_nvenc_hevc_tex"]{
        assert_eq!(codec_rank("hevc",id),0);
        assert_eq!(codec_rank("h264",id),2);
        assert_eq!(codec_rank("av1",id),2);
    }
    for id in ["obs_x264","obs_qsv11_v2","obs_nvenc_h264_tex","h264_texture_amf"]{
        assert_eq!(codec_rank("av1",id),1);
        assert_eq!(codec_rank("hevc",id),1);
        assert_eq!(codec_rank("h264",id),0);
    }
}
pub struct Engine {
    pub base: PathBuf,
    pub dir: PathBuf,
    pub mute: bool,
    pub listening: bool,
    pub seconds: u32,
    v: P,
    audio: [P; 3],
    rb: P,
    rec: P,
    mic: P,
    duck: P,
    pub pending: Option<Instant>,
    pub cfg: Value,
    pub name: String,
    last: String,
    file: Option<PathBuf>,
    pub fps: u32,
    pub encoder: &'static str,
    pub initial_codec:&'static str,
    pub fallback:bool,
    pub size: (u32, u32),
    test: bool,
    chat: P,
    desk: P,
    game_target: Option<(usize,u32)>,
}
impl Engine {
    pub unsafe fn new(base: PathBuf, test: bool, w: u32, h: u32, fps: u32) -> Result<Self, String> {
        let cfg: Value =
            serde_json::from_slice(&fs::read(base.join("settings.json")).unwrap_or_default())
                .unwrap_or(json!({}));
        let dir = if test {
            base.join("Clips")
        } else {
            cfg["dir"]
                .as_str()
                .map(PathBuf::from)
                .unwrap_or_else(|| base.join("Clips"))
        };
        // A disconnected removable drive must not lock users out of Settings.
        // Never silently redirect captures to a different drive.
        if test { fs::create_dir_all(&dir).map_err(err)?; }
        else { let _=fs::create_dir_all(&dir); }
        if obs_get_version() >> 24 != 33 {
            return Err("Requires libobs 33".into());
        }
        if !obs_startup(
            c"en-US".as_ptr(),
            c(&path(&base.join("config"))).as_ptr(),
            nil(),
        ) {
            return Err("obs_startup".into());
        }
        if !test {
            let _ = fs::remove_file(base.join("active-recording.txt"));
        }
        let limit = cfg["seconds"].as_u64().unwrap_or(180).clamp(10, 420) as u32;
        let cq = cfg["cq"].as_u64().unwrap_or(16).clamp(12, 28);
        let mut e = Self {
            cfg,
            name: "Desktop".into(),
            last: String::new(),
            encoder: "",
            initial_codec:"auto",fallback:false,
            size: (w, h),
            file: None,
            fps,
            test,
            chat:nil(),
            desk: nil(),
            game_target: None,
            dir,
            base,
            mute: true,
            listening: false,
            seconds: if test { 3 } else { limit },
            v: nil(),
            audio: [nil(); 3],
            rb: nil(),
            rec: nil(),
            mic: nil(),
            duck: nil(),
            pending: None,
        };
        let dimensions = |limit: u32| {
            let ratio = (limit as f64 / w.max(h) as f64).min(1.0);
            let fit = |n: u32| ((n as f64 * ratio / 2.).round() as u32 * 2).max(2);
            (fit(w), fit(h))
        };
        let canvas = dimensions(if e.cfg["adaptive"] == true {
            1920
        } else {
            w.max(h)
        });
        let mut video = Video {
            module: c"libobs-d3d11".as_ptr(),
            fps,
            den: 1,
            width: w,
            height: h,
            ow: canvas.0,
            oh: canvas.1,
            format: 2,
            adapter: 0,
            gpu: true,
            colorspace: 2,
            range: 1,
            scale: 2,
        };
        let code = obs_reset_video(&mut video);
        if code != 0 {
            return Err(format!("D3D11 {code}"));
        }
        if !obs_reset_audio([48000u32, 2].as_ptr()) {
            return Err("Audio".into());
        }
        for id in [
            "obs-ffmpeg",
            "obs-nvenc",
            "obs-qsv11",
            "obs-x264",
            "obs-filters",
            "win-wasapi",
            "win-capture",
        ] {
            let folder = e.base.join("core").join(id);
            let mut m = nil();
            let code = obs_open_module(
                &mut m,
                c(&path(&folder.join(format!("{id}.dll")))).as_ptr(),
                c(&path(&folder.join("data"))).as_ptr(),
            );
            if code != 0 || !obs_init_module(m) {
                if matches!(id, "obs-nvenc" | "obs-qsv11" | "obs-x264") {
                    continue;
                }
                return Err(format!("module {id}: {code}"));
            }
        }
        pitch_register(obs_register_source_s);
        obs_post_load_modules();
        let screen = if test {
            source(
                "ffmpeg_source",
                "Pattern",
                json!({"local_file":path(&e.base.join("test.mp4")),"is_local_file":true,"looping":true}),
            )?
        } else {
            source(
                "monitor_capture",
                "Monitor",
                json!({"method":if e.cfg["adaptive"]==true{0}else{1},"monitor_id":e.cfg["monitor_id"].as_str().unwrap_or(""),"capture_cursor":true}),
            )?
        };
        if test && std::env::args().any(|a| a == "--audio-check") {
            obs_source_set_muted(screen, true);
        }
        let split = e.cfg["separate_audio"] == true;
        if test && split {
            obs_source_set_audio_mixers(screen, 0b011);
        }
        obs_set_output_source(0, screen);
        obs_source_release(screen);
        if !test {
            // WASAPI retries an unavailable explicit endpoint. Never replace a
            // disconnected headset with another device or overwrite the user's ID.
            e.install_desktop(e.cfg["external_audio"] != false, None)?;
        }
        // Keep mix zero first for players that only decode the default track.
        // Both outputs share the same AAC encoders and source filter chains.
        for (i, label) in [c"AAC", c"Desktop", c"Microphone"].iter().enumerate() {
            if i > 0 && !split { break; }
            let d = data(json!({"bitrate":256}));
            let enc = obs_audio_encoder_create(c"ffmpeg_aac".as_ptr(), label.as_ptr(), d, i, nil());
            obs_data_release(d);
            if enc.is_null() {
                return Err("AAC".into());
            }
            e.audio[i] = enc;
            obs_encoder_set_audio(enc, obs_get_audio());
        }
        if !test {
            let _ = fs::remove_file(e.base.join("active-recording.txt"));
        }
        if test && std::env::args().any(|a| a == "--audio-check") {
            e.mic(true)?;
        }
        if !test {
            if e.cfg["mic"] == true {
                if e.mic(true).is_err() {
                    e.mute = true;
                }
            } else if e.cfg.get("mic").is_none() {
                e.cfg["mic"] = json!(false);
                e.persist()?;
            }
        }
        let cpu_only = test && std::env::args().any(|a| a == "--cpu-test");
        let nv = json!({"rate_control":"CQP","cqp":cq,"preset":"p2","multipass":"disabled","lookahead":false,"keyint_sec":1});
        let qsv = json!({"rate_control":"ICQ","icq_quality":cq,"keyint_sec":1});
        let amd = json!({"rate_control":"CQP","cqp":cq,"qp_i":cq,"qp_p":cq,"keyint_sec":1});
        let mut errors = Vec::new();
        let choice=video_choice(&e.cfg);
        e.initial_codec=choice;
        let mut candidates=[
            ("obs_nvenc_av1_tex", "NVENC AV1 • P2", nv.clone()),
            ("obs_qsv11_av1", "Intel Quick Sync AV1", qsv.clone()),
            ("obs_qsv11_av1_soft", "Intel Quick Sync AV1", qsv.clone()),
            ("av1_texture_amf", "AMD AMF AV1", amd.clone()),
            ("av1_fallback_amf", "AMD AMF AV1", amd.clone()),
            ("obs_nvenc_hevc_tex", "NVENC HEVC • P2", nv.clone()),
            ("obs_nvenc_h264_tex", "NVENC H.264 • P2", nv.clone()),
            ("obs_nvenc_h264_soft", "NVENC H.264 • P2", nv.clone()),
            ("obs_nvenc_hevc_soft", "NVENC HEVC • P2", nv.clone()),
            ("obs_nvenc_av1_soft", "NVENC AV1 • P2", nv),
            ("obs_qsv11_hevc", "Intel Quick Sync HEVC", qsv.clone()),
            ("obs_qsv11_hevc_soft", "Intel Quick Sync HEVC", qsv.clone()),
            ("h265_texture_amf", "AMD AMF HEVC", amd.clone()),
            ("h265_fallback_amf", "AMD AMF HEVC", amd.clone()),
            ("obs_qsv11_v2", "Intel Quick Sync H.264", qsv.clone()),
            ("obs_qsv11_soft_v2", "Intel Quick Sync H.264", qsv),
            ("h264_texture_amf", "AMD AMF H.264", amd.clone()),
            ("h264_fallback_amf", "AMD AMF H.264", amd),
            (
                "obs_x264",
                "CPU x264 • H.264",
                json!({"rate_control":"CRF","crf":cq.max(20),"preset":"superfast","keyint_sec":1}),
            ),
        ];
        candidates.sort_by_key(|(id,_,_)|codec_rank(choice,id));
        for (id,label,settings) in candidates {
            let rank=codec_rank(choice,id);
            if rank>1 {continue;}
            let cpu = id == "obs_x264";
            if cpu_only && !cpu {
                continue;
            }
            let key = c(id);
            if obs_get_encoder_codec(key.as_ptr()).is_null() {
                continue;
            }
            let settings = data(settings);
            e.v = obs_video_encoder_create(key.as_ptr(), key.as_ptr(), settings, nil());
            obs_data_release(settings);
            if e.v.is_null() {
                continue;
            }
            obs_encoder_set_video(e.v, obs_get_video());
            e.size = if cpu { dimensions(1280) } else { canvas };
            if e.size != canvas {
                obs_encoder_set_scaled_size(e.v, e.size.0, e.size.1);
            }
            e.fps = fps;
            if cpu && fps > 30 && obs_encoder_set_frame_rate_divisor(e.v, fps / 30) {
                e.fps = 30
            }
            match e.replay() {
                Ok(()) => {
                    e.encoder = label;
                    e.fallback=rank==1;
                    let _=fs::write(e.base.join("encoder-status.txt"), format!("requested={choice} active={id} fallback={} fps={} size={}x{}\n{}",e.fallback,e.fps,e.size.0,e.size.1,errors.join("\n")));
                    println!("Eclipse encoder {id} {:?} {} FPS", e.size, e.fps);
                    return Ok(e);
                }
                Err(err) => errors.push(format!("{id}: {err}")),
            }
            if !e.rb.is_null() {
                obs_output_release(e.rb);
                e.rb = nil();
            }
            obs_encoder_release(e.v);
            e.v = nil();
        }
        Err(format!(
            "Не удалось запустить запись. Проверь драйвер и папку клипов. {}",
            errors.join(" / ")
        ))
    }
    unsafe fn output(&self, id: &str, v: Value) -> Result<P, String> {
        let d = data(v);
        let o = obs_output_create(c(id).as_ptr(), c(id).as_ptr(), d, nil());
        obs_data_release(d);
        if o.is_null() {
            return Err(id.into());
        }
        obs_output_set_video_encoder(o, self.v);
        for (i, enc) in self.audio.iter().copied().enumerate() {
            if !enc.is_null() {
                obs_output_set_audio_encoder(o, enc, i);
            }
        }
        Ok(o)
    }
    pub unsafe fn active(&self) -> bool {
        !self.rb.is_null() && obs_output_active(self.rb)
    }
    pub unsafe fn replay_frames(&self)->Option<i32>{
        self.active().then(||obs_output_get_total_frames(self.rb))
    }
    pub unsafe fn rebuild_replay(&mut self)->Result<(),String>{
        if self.pending.is_some() || self.recording(){return Err("Выход занят".into())}
        if self.active(){
            // Normal stop waits for a future DTS and may never finish after suspend.
            obs_output_force_stop(self.rb);
            for _ in 0..50 {
                if !self.active(){break}
                sleep(Duration::from_millis(10));
            }
            if self.active(){return Err("Буфер ещё занят".into())}
        }
        self.replay()
    }
    pub unsafe fn recording(&self) -> bool {
        !self.rec.is_null() && obs_output_active(self.rec)
    }
    pub unsafe fn replay(&mut self) -> Result<(), String> {
        if self.active() {
            return stop(self.rb);
        }
        if !self.rb.is_null() {
            obs_output_release(self.rb);
            self.rb = nil()
        }
        self.rb=self.output("replay_buffer",json!({"directory":path(&self.dir),"extension":"mp4","format":"Eclipse Replay %CCYY-%MM-%DD %hh-%mm-%ss","allow_spaces":true,"max_time_sec":self.seconds,"max_size_mb":self.cfg["replay_mb"].as_u64().unwrap_or(2048).min(8192)}))?;
        REPLAY_ID.store(self.rb as usize,Ordering::Relaxed);
        VIDEO_TS.store(0,Ordering::Relaxed);
        obs_output_add_packet_callback(self.rb,track_video,nil());
        start(self.rb)
    }
    pub unsafe fn packet_age(&self)->Option<i64>{
        let ts=VIDEO_TS.load(Ordering::Relaxed);
        if ts<=0 || !self.active(){return None}
        Some(((os_gettime_ns()/1000) as i64-ts)/1000)
    }
    pub unsafe fn record(&mut self) -> Result<(), String> {
        if self.recording() {
            return self.stop_record();
        }
        if !self.rec.is_null() {
            obs_output_release(self.rec);
            self.rec = nil()
        }
        let folder = clip_folder(&self.dir,&self.name).ok_or("Недопустимая папка записи")?;
        fs::create_dir_all(&folder).map_err(err)?;
        let p = folder.join(format!("{} • Запись • {}.mp4", self.name, stamp()));
        if p.exists() {
            return Err("Файл уже существует".into());
        }
        self.file = Some(p.clone());
        self.rec=self.output("ffmpeg_muxer",json!({"path":path(&p),"muxer_settings":"movflags=+frag_keyframe+empty_moov+default_base_moof"}))?;
        let marker = self.base.join("active-recording.txt");
        if !self.test {
            fs::write(&marker, path(&p)).map_err(err)?;
        }
        let result = start(self.rec);
        if !self.test && result.is_err() {
            let _ = fs::remove_file(marker);
        }
        result
    }
    pub unsafe fn stop_record(&mut self) -> Result<(), String> {
        if !self.recording() {
            return Err("Запись не запущена".into());
        }
        stop(self.rec)?;
        if !self.test {
            let _ = fs::remove_file(self.base.join("active-recording.txt"));
        }
        if self
            .file
            .as_ref()
            .and_then(|p| p.metadata().ok())
            .map_or(true, |m| m.len() == 0)
        {
            return Err("Проверь файл записи".into());
        }
        Ok(())
    }
    pub fn replay_bytes(&self, start: Instant) -> u64 {
        // Only inspect temporary files directly in the output directory.
        let age_limit = start.elapsed() + Duration::from_secs(2);
        fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter(|f| {
                let name = f.file_name();
                let name = name.to_string_lossy();
                name.starts_with("Eclipse Replay ") && name.ends_with(".mp4")
            })
            // Directory enumeration can return a cached zero size on NTFS
            // until the writer closes its handle.
            .filter_map(|f| fs::File::open(f.path()).and_then(|file| file.metadata()).or_else(|_| f.metadata()).ok())
            .filter(|m| m.is_file() && m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age <= age_limit))
            .map(|m| m.len()).max().unwrap_or(0)
    }
    pub unsafe fn save(&mut self) -> Result<(), String> {
        if !self.dir.is_dir() {
            return Err("Папка недоступна. Выберите диск в настройках".into());
        }
        if !self.active() || obs_output_get_total_frames(self.rb) == 0 {
            return Err("Буфер ещё не готов".into());
        }
        if self.pending.is_some() {
            return Err("Повтор ещё сохраняется".into());
        }
        self.last = self.last_saved();
        // Two saves can share a second. Once the first was moved away,
        // OBS can reuse the same staging path for the next replay.
        if !self.last.is_empty() && matches!(PathBuf::from(&self.last).try_exists(), Ok(false)) {
            self.last.clear();
        }
        if !proc_handler_call(
            obs_output_get_proc_handler(self.rb),
            c"save".as_ptr(),
            nil(),
        ) {
            return Err("Save failed".into());
        }
        self.pending = Some(Instant::now());
        Ok(())
    }
    unsafe fn last_saved(&self) -> String {
        let mut d = Call {
            stack: nil(),
            len: 0,
            cap: 0,
            fixed: false,
        };
        let mut s = std::ptr::null();
        let ptr = (&mut d as *mut Call).cast();
        let value = if !self.rb.is_null()
            && proc_handler_call(
                obs_output_get_proc_handler(self.rb),
                c"get_last_replay".as_ptr(),
                ptr,
            )
            && calldata_get_string(ptr, c"path".as_ptr(), &mut s)
            && !s.is_null()
        {
            CStr::from_ptr(s).to_string_lossy().into_owned()
        } else {
            String::new()
        };
        if !d.stack.is_null() {
            bfree(d.stack)
        }
        value
    }
    pub unsafe fn saved(&mut self) -> Option<PathBuf> {
        let s = self.last_saved();
        if s.is_empty() || s == self.last {
            return None;
        }
        let p = PathBuf::from(s);
        // The reused name may appear before the muxer has closed the file.
        use std::os::windows::fs::OpenOptionsExt;
        let ready = fs::OpenOptions::new().read(true).share_mode(1 | 4).open(&p).ok()?;
        if ready.metadata().ok()?.len() == 0 {
            return None;
        }
        drop(ready);
        self.pending = None;
        if self.test {
            return Some(p);
        }
        let Some(folder)=clip_folder(&self.dir,&self.name) else{return Some(p)};
        let dest = folder.join(format!("{} • Повтор • {}.mp4", self.name, stamp()));
        if !dest.exists() && fs::create_dir_all(folder).is_ok() && fs::rename(&p, &dest).is_ok() {
            Some(dest)
        } else {
            Some(p)
        }
    }
    pub unsafe fn change_directory(&mut self, dir:PathBuf)->Result<(),String>{
        if self.pending.is_some() || self.recording() {
            return Err("Сначала завершите запись или сохранение повтора".into());
        }
        if !dir.is_absolute() || dir.starts_with(&self.base) {
            return Err("Выберите отдельную папку вне Eclipse".into());
        }
        fs::create_dir_all(&dir).map_err(err)?;
        let probe=dir.join(format!(".eclipse-write-{}-{}",std::process::id(),stamp()));
        let mut file=fs::OpenOptions::new().create_new(true).write(true).open(&probe)
            .map_err(|_|"Нет прав на запись в эту папку".to_string())?;
        let written=std::io::Write::write_all(&mut file,b"Eclipse").and_then(|_|file.sync_all());
        drop(file);
        fs::remove_file(probe).map_err(err)?;
        written.map_err(err)?;
        let running=self.active();
        if running {stop(self.rb)?;}
        let old=std::mem::replace(&mut self.dir,dir);
        let previous=self.cfg["dir"].clone();
        self.cfg["dir"]=json!(path(&self.dir));
        let result=if running {self.replay()} else {Ok(())}.and_then(|_|self.persist());
        if let Err(e)=result {
            if running && self.active(){stop(self.rb)?;}
            self.dir=old;
            self.cfg["dir"]=previous;
            if running {self.replay()?;}
            return Err(e);
        }
        Ok(())
    }
    pub unsafe fn change_length(&mut self, n: u32) -> Result<(), String> {
        if !(10..=420).contains(&n) {
            return Err("Длительность от 10 сек до 7:00".into());
        }
        if self.pending.is_some() {
            return Err("Дождись сохранения".into());
        }
        let running = self.active();
        if running {
            stop(self.rb)?
        }
        let previous = self.seconds;
        self.seconds = n;
        if running {
            if let Err(failure) = self.replay() {
                self.seconds = previous;
                self.replay()?;
                return Err(failure);
            }
        }
        self.cfg["seconds"] = json!(n);
        self.persist()
    }
    pub fn persist(&self) -> Result<(), String> {
        if self.test {
            return Ok(());
        }
        let tmp = self.base.join("settings.tmp");
        fs::write(&tmp, self.cfg.to_string())
            .and_then(|_| fs::rename(tmp, self.base.join("settings.json")))
            .map_err(err)
    }
    pub unsafe fn volume(&mut self, db: i32) -> Result<(), String> {
        let v = 10.0_f32.powf(db as f32 / 20.);
        if !self.chat.is_null(){obs_source_set_volume(self.chat,v);}
        if !self.desk.is_null() {
            obs_source_set_volume(self.desk, v)
        }
        self.cfg["volume"] = json!(v);
        self.persist()
    }
    pub unsafe fn stats(&self) -> String {
        let (w, h) = self.size;
        format!(
            "{w}×{h}   {:.1} / {} FPS   •   {} / {}",
            obs_get_active_fps().min(self.fps as f64),
            self.fps,
            obs_get_lagged_frames(),
            obs_get_total_frames()
        )
    }
    pub fn startup_link(&self) -> PathBuf {
        PathBuf::from(self.cfg["startup"].as_str().unwrap_or("")).join("Eclipse 2.lnk")
    }
    pub fn toggle_startup(&self) -> Result<(), String> {
        let p = self.startup_link();
        let template = self.base.join("Eclipse 2.lnk");
        if !p.is_absolute() || !template.is_file() {
            return Err("Нет ярлыка автозапуска".into());
        }
        if p.exists() {
            if fs::read(&p).map_err(err)? != fs::read(&template).map_err(err)? {
                return Err("Проверь ярлык в автозагрузке".into());
            }
            fs::remove_file(p).map_err(err)?
        } else {
            fs::copy(template, p).map_err(err)?;
        }
        Ok(())
    }
    pub fn pitch(&self) -> i32 {
        self.cfg["pitch10"].as_i64().unwrap_or(-29).clamp(-120, 120) as i32
    }
    pub unsafe fn sync_pitch(&self) {
        pitch_set(if !self.mute && self.cfg["pitch_on"] == true {
            self.pitch()
        } else {
            0
        });
    }
    pub unsafe fn listen(&mut self, on: bool) -> Result<(), String> {
        if self.listening == on {
            return Ok(());
        }
        if on && (self.mute || self.mic.is_null()) {
            return Err("Сначала включи микрофон".into());
        }
        if on && self.recording() {
            return Err("Сначала заверши запись".into());
        }
        if on && !obs_audio_monitoring_available() {
            return Err("Прослушивание недоступно".into());
        }
        obs_source_set_monitoring_type(self.mic, on as i32);
        self.listening = on;
        Ok(())
    }
    pub unsafe fn toggle_duck(&mut self) -> Result<(), String> {
        let on = self.cfg["ducking"] == false;
        self.cfg["ducking"] = on.into();
        if !self.duck.is_null() {
            obs_source_set_enabled(self.duck, on && !self.mute);
        }
        self.persist()
    }
    pub unsafe fn mic(&mut self, on: bool) -> Result<(), String> {
        if !on {
            self.listen(false)?;
        }
        if on && self.mic.is_null() {
            let m = if self.test {
                source(
                    "ffmpeg_source",
                    "Microphone",
                    json!({"local_file":path(&self.base.join("tone.wav")),"is_local_file":true,"looping":true}),
                )?
            } else {
                source(
                    "wasapi_input_capture",
                    "Microphone",
                    json!({"device_id":audio_endpoint(&self.cfg["mic_device"])}),
                )?
            };
            set_microphone_layout(m,&self.cfg);
            obs_source_set_volume(m, 0.944);
            obs_source_set_muted(m, true);
            if !self.audio[2].is_null() {
                obs_source_set_audio_mixers(m, 0b101);
            }
            for (id, s) in [
                ("noise_suppress_filter_v2", json!({"method":"rnnoise"})),
                (
                    "expander_filter",
                    json!({"ratio":1.4,"threshold":-55.0,"attack_time":4,"release_time":160,"detector":"RMS"}),
                ),
                ("basic_eq_filter", json!({"low":-2.5,"mid":0.5,"high":1.0})),
                (
                    "gain_filter",
                    json!({"db":self.cfg["mic_gain_db"].as_f64().unwrap_or(12.0).clamp(-12.,24.)}),
                ),
                (
                    "compressor_filter",
                    json!({"ratio":3.0,"threshold":-19.0,"attack_time":9,"release_time":120,"output_gain":6.0}),
                ),
                (
                    "limiter_filter",
                    json!({"threshold":-4.0,"release_time":85}),
                ),
            ] {
                if let Err(e) = filter(m, id, id, s) {
                    obs_source_release(m);
                    return Err(e);
                }
            }
            let pitch = match source("eclipse_pitch", "Pitch", json!({})) {
                Ok(f) => f,
                Err(e) => {
                    obs_source_release(m);
                    return Err(e);
                }
            };
            obs_source_filter_add(m, pitch);
            obs_source_filter_set_index(m, pitch, 1);
            obs_source_release(pitch);
            self.mic = m;
            obs_set_output_source(2, m);
            if !self.desk.is_null() {
                self.duck = make_duck(self.desk, false).unwrap_or(nil());
            }
        }
        if !self.mic.is_null() {
            obs_source_set_muted(self.mic, !on)
        }
        if !self.duck.is_null() {
            obs_source_set_enabled(self.duck, on && self.cfg["ducking"] != false);
        }
        self.mute = !on;
        self.cfg["mic"] = json!(on);
        self.sync_pitch();
        self.persist()?;
        Ok(())
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            for p in [self.rec, self.rb] {
                if !p.is_null() {
                    let _ = stop(p);
                    obs_output_release(p)
                }
            }
            if !self.duck.is_null() {
                obs_source_release(self.duck);
            }
            if !self.test {
                let _ = fs::remove_file(self.base.join("active-recording.txt"));
                let _ = self.persist();
            }
            for i in 0..4 {
                obs_set_output_source(i, nil())
            }
            if !self.mic.is_null() {
                obs_source_release(self.mic)
            }
            for p in std::iter::once(self.v).chain(self.audio) {
                if !p.is_null() {
                    obs_encoder_release(p)
                }
            }
            obs_shutdown();
        }
    }
}
 
// WASAPI provides the endpoint IDs itself. Never use a translated label as an ID.
unsafe fn wasapi_devices(source_id:&str) -> Vec<(String,String)> {
    let mut list=vec![("default".to_owned(),"По умолчанию Windows".to_owned())];
    let props=obs_get_source_properties(c(source_id).as_ptr());
    if props.is_null(){return list;}
    let choices=obs_properties_get(props,c"device_id".as_ptr());
    if !choices.is_null(){
        for i in 0..obs_property_list_item_count(choices) {
            let id=obs_property_list_item_string(choices,i);
            let name=obs_property_list_item_name(choices,i);
            if id.is_null() || name.is_null(){continue;}
            let id=CStr::from_ptr(id).to_string_lossy().into_owned();
            let name=CStr::from_ptr(name).to_string_lossy().into_owned();
            if !id.is_empty() && !name.is_empty() && !listed(&list,&id) {list.push((id,name));}
        }
    }
    obs_properties_destroy(props);
    distinguish_devices(&mut list);
    list
}
// OBS downmixes after converting the source to the project channel layout.
// A headset or a one-sided interface remains centered in the stereo recording.
const FORCE_MONO:u32=1<<1;
fn microphone_flags(flags:u32,cfg:&Value)->u32 {
    if cfg["mic_stereo"]==true { flags & !FORCE_MONO } else { flags | FORCE_MONO }
}
unsafe fn set_microphone_layout(m:P,cfg:&Value){
    obs_source_set_flags(m,microphone_flags(obs_source_get_flags(m),cfg));
}
fn audio_endpoint(v:&Value)->&str{
    v.as_str().filter(|s|!s.trim().is_empty()).unwrap_or("default")
}
fn distinguish_devices(list:&mut [(String,String)]){
    // Identically named USB headsets still have distinct stable endpoint IDs.
    let names:Vec<_>=list.iter().map(|(_,n)|n.clone()).collect();
    for (id,name) in list.iter_mut().skip(1){
        if names.iter().filter(|s|s.as_str()==name.as_str()).count()>1 {
            let suffix:String=id.trim_end_matches('}').chars().rev().take(5).collect::<Vec<_>>().into_iter().rev().collect();
            *name=format!("{suffix}  ·  {name}");
        }
    }
}
fn game_class(class:&str)->bool{
    matches!(class,"GLFW30"|"LWJGL"|"LWJGL3"|"UnityWndClass"|"UnrealWindow"|
        "Valve001"|"SDL_app"|"SDL2"|"SDL3"|"RobloxApp"|"UnrealWindowClass"|
        "Godot"|"GodotWindowClass"|"YYGameMakerYY"|"grcWindow"|"TankWindowClass")
}
fn windowed_game(exe:&str)->bool {
    matches!(exe.to_ascii_lowercase().as_str(),"robloxplayerbeta.exe"|"minecraft.windows.exe"|
        "cs2.exe"|"dota2.exe"|"valorant-win64-shipping.exe"|"fortniteclient-win64-shipping.exe"|
        "league of legends.exe"|"gta5.exe"|"gta5_enhanced.exe")
}
fn listed(list:&[(String,String)],id:&str)->bool{
    list.iter().any(|(key,_)|key.eq_ignore_ascii_case(id))
}
unsafe fn make_duck(desk:P,enabled:bool)->Result<P,String>{
    let duck=source("compressor_filter","Ducking",
        json!({"ratio":1.35,"threshold":-26.0,"attack_time":35,"release_time":360,
               "output_gain":0.0,"sidechain_source":"Microphone"}))?;
    obs_source_set_enabled(duck,enabled);
    obs_source_filter_add(desk,duck);
    obs_source_filter_set_index(desk,duck,1);
    Ok(duck)
}
unsafe fn update_audio_device(src:P,settings:Value){
    let d=data(settings);
    obs_source_update(src,d);
    obs_data_release(d);
}
fn window_token(title:&str,class:&str,exe:&str)->String{
    let encode=|s:&str|s.replace('#',"#22").replace(':',"#3A");
    format!("{}:{}:{}",encode(title),encode(class),encode(exe))
}
fn clip_folder(base:&std::path::Path,name:&str)->Option<std::path::PathBuf>{
    use std::os::windows::fs::MetadataExt;
    if name.is_empty() || name.ends_with(['.',' ']) || name.contains(['/', '\\', ':']) {return None;}
    let folder=base.join(name);
    match fs::symlink_metadata(&folder){
        Ok(m) if m.is_dir() && m.file_attributes()&0x400==0=>Some(folder),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Some(folder),
        _=>None,
    }
}
fn eligible_process(name:&str)->bool {
    let lower=name.to_ascii_lowercase();
    !lower.is_empty() && !lower.contains("discord") &&
    !matches!(lower.as_str(),"explorer.exe"|"applicationframehost.exe"|"shellexperiencehost.exe"|
        "searchhost.exe"|"startmenuexperiencehost.exe"|"dwm.exe"|"lockapp.exe"|
        "eclipse.exe"|"eclipsegallery.exe"|"eclipseplus.exe"|"telegram.exe"|"ayugram.exe"|
        "chrome.exe"|"firefox.exe"|"msedge.exe"|"thorium.exe"|"opera.exe"|"brave.exe"|
        "chatgpt.exe"|"teams.exe"|"ms-teams.exe"|"teamspeak.exe")
}
impl Engine {
    pub unsafe fn mic_devices(&self)->Vec<(String,String)> {
        wasapi_devices("wasapi_input_capture")
    }
    pub unsafe fn output_devices(&self)->Vec<(String,String)> {
        wasapi_devices("wasapi_output_capture")
    }
    pub unsafe fn set_mic_device(&mut self, id:&str)->Result<(),String> {
        if !listed(&self.mic_devices(),id){return Err("Микрофон недоступен".into());}
        self.save_device("mic_device",id)?;
        if !self.mic.is_null() && !self.test {
            update_audio_device(self.mic,json!({"device_id":id}));
            set_microphone_layout(self.mic,&self.cfg);
            obs_source_set_muted(self.mic,self.mute);
        }
        Ok(())
    }
    pub unsafe fn set_output_device(&mut self,id:&str)->Result<(),String> {
        if !listed(&self.output_devices(),id){return Err("Устройство вывода недоступно".into());}
        self.save_device("output_device",id)?;
        if self.cfg["external_audio"]!=false && !self.desk.is_null() && !self.test {
            update_audio_device(self.desk,json!({"device_id":id}));
        }
        Ok(())
    }
    fn save_device(&mut self,key:&str,id:&str)->Result<(),String>{
        let old=self.cfg[key].clone();
        self.cfg[key]=json!(id);
        if let Err(e)=self.persist(){self.cfg[key]=old;return Err(e);}
        Ok(())
    }
    pub unsafe fn toggle_chat(&mut self)->Result<(),String>{
        if self.cfg["external_audio"]!=false{return Ok(());}
        let prev=self.cfg["discord_audio"].clone();
        self.cfg["discord_audio"]=json!(prev!=true);
        if let Err(e)=self.persist(){self.cfg["discord_audio"]=prev;return Err(e);}
        self.refresh_chat();
        Ok(())
    }
    unsafe fn refresh_chat(&mut self){
        if self.test{return;}
        if self.cfg["external_audio"]!=false || self.cfg["discord_audio"]!=true{
            if !self.chat.is_null(){obs_set_output_source(3,nil());self.chat=nil();}
            return;
        }
        let Some(token)=discord_window() else{
            if !self.chat.is_null(){obs_set_output_source(3,nil());self.chat=nil();}
            return;
        };
        if !self.chat.is_null(){return;}
        if let Ok(ch)=source("wasapi_process_output_capture","Discord",json!({"window":token,"priority":2})){
            obs_source_set_audio_mixers(ch,if self.cfg["separate_audio"]==true{3}else{1});
            obs_source_set_volume(ch,self.cfg["volume"].as_f64().unwrap_or(0.708) as f32);
            obs_set_output_source(3,ch);
            self.chat=ch;
            obs_source_release(ch);
        }
    }
    pub unsafe fn set_external(&mut self,on:bool)->Result<(),String>{
        let previous=self.cfg["external_audio"].clone();
        if (previous!=false)==on{return Ok(());}
        self.cfg["external_audio"]=json!(on);
        if let Err(e)=self.persist(){self.cfg["external_audio"]=previous;return Err(e);}
        if let Err(e)=self.install_desktop(on,None){
            self.cfg["external_audio"]=previous;
            self.persist()?;
            return Err(e);
        }
        self.refresh_chat();
        Ok(())
    }
    unsafe fn install_desktop(&mut self, external:bool, window:Option<&str>)->Result<(),String>{
        let next=if external {
            source("wasapi_output_capture","Desktop",json!({
                "device_id":audio_endpoint(&self.cfg["output_device"])
            }))?
        }else if let Some(window)=window{
            source("wasapi_process_output_capture","Game",json!({"window":window,"priority":2}))?
        }else{
            // No game yet. Do not start a WASAPI reconnect loop with an empty target.
            nil()
        };
        let mut next_duck=nil();
        if !next.is_null(){
            obs_source_set_audio_mixers(next,if self.cfg["separate_audio"]==true {0b011} else {1});
            obs_source_set_volume(next,self.cfg["volume"].as_f64().unwrap_or(0.708) as f32);
            if let Err(e)=filter(next,"limiter_filter","Game limiter",json!({"threshold":-5.0,"release_time":110})){
                obs_source_release(next);return Err(e);
            }
            if !self.mic.is_null(){
                next_duck=make_duck(next,!self.mute && self.cfg["ducking"]!=false).unwrap_or(nil());
            }
        }
        if !self.desk.is_null(){obs_source_set_muted(self.desk,true);}
        obs_set_output_source(1,next);
        if !self.duck.is_null(){obs_source_release(self.duck);}
        self.duck=next_duck;
        self.desk=next;
        if !next.is_null(){obs_source_release(next);}
        self.game_target=None;
        Ok(())
    }
    // Called by the HUD timer. No polling of endpoint lists, process memory
    // or background windows. Keep the last game while the menu has focus.
    pub unsafe fn refresh_game_audio(&mut self){
        self.refresh_chat();
        if self.cfg["external_audio"]!=false || self.test {return;}
        use windows::{core::PWSTR,Win32::{
            Foundation::{CloseHandle,RECT},
            Graphics::Gdi::{GetMonitorInfoW,MonitorFromWindow,MONITORINFO,MONITOR_DEFAULTTONEAREST},
            System::Threading::{OpenProcess,QueryFullProcessImageNameW,PROCESS_QUERY_LIMITED_INFORMATION,PROCESS_NAME_WIN32},
            UI::WindowsAndMessaging::{GetClassNameW,GetForegroundWindow,GetWindowRect,GetWindowTextW,GetWindowThreadProcessId,IsIconic,IsWindowVisible}
        }};
        if let Some((handle,expected))=self.game_target {
            let mut actual=0;
            GetWindowThreadProcessId(windows::Win32::Foundation::HWND(handle as P),Some(&mut actual));
            if actual!=expected {
                let _=self.install_desktop(false,None);
            }
        }
        let h=GetForegroundWindow();
        let mut pid=0;
        if h.0.is_null() || GetWindowThreadProcessId(h,Some(&mut pid))==0 || pid==std::process::id(){return;}
        let key=(h.0 as usize,pid);
        if self.game_target==Some(key) || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool(){return;}
        let mut r=RECT::default();
        let mut mon=MONITORINFO{cbSize:std::mem::size_of::<MONITORINFO>() as u32,..Default::default()};
        if GetWindowRect(h,&mut r).is_err() || !GetMonitorInfoW(MonitorFromWindow(h,MONITOR_DEFAULTTONEAREST),&mut mon).as_bool(){return;}
        let m=mon.rcMonitor;
        let mut class=[0u16;128];
        let n=GetClassNameW(h,&mut class).max(0) as usize;
        let class=String::from_utf16_lossy(&class[..n]);
        let fullscreen = r.left<=m.left+1 && r.top<=m.top+1 && r.right>=m.right-1 && r.bottom>=m.bottom-1;
        if r.right-r.left<180 || r.bottom-r.top<120 {return;}
        let Ok(process)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid) else{return};
        let mut path=[0u16;2048];
        let mut len=path.len() as u32;
        let result=QueryFullProcessImageNameW(process,PROCESS_NAME_WIN32,PWSTR(path.as_mut_ptr()),&mut len);
        let _=CloseHandle(process);
        if result.is_err(){return;}
        let path=String::from_utf16_lossy(&path[..len as usize]);
        let Some(exe)=path.rsplit('\\').next().filter(|s|eligible_process(s)) else{return};
        if !fullscreen && !game_class(&class) && !windowed_game(exe){return;}
        let mut title=[0u16;1024];
        let n=GetWindowTextW(h,&mut title).max(0) as usize;
        let title=String::from_utf16_lossy(&title[..n]);
        if class.is_empty() || title.is_empty(){return;}
        let token=window_token(&title,&class,exe);
        if self.desk.is_null() {
            if obs_get_source_output_flags(c"wasapi_process_output_capture".as_ptr())==0 ||
                self.install_desktop(false,Some(&token)).is_err() {return;}
        }else{
            update_audio_device(self.desk,json!({"window":token,"priority":2}));
        }
        self.game_target=Some(key);
    }
}
#[test]
fn audio_selection_and_isolation(){
    let list=vec![("default".into(),"Default".into()),("{A}".into(),"Mic".into())];
    assert!(listed(&list,"{a}"));
    assert!(!listed(&list,"stale"));
    assert_eq!(window_token("Minecraft: 1#","LWJGL","javaw.exe"),"Minecraft#3A 1#22:LWJGL:javaw.exe");
    assert!(!eligible_process("DiscordCanary.exe"));
    assert!(!eligible_process("EclipseGallery.exe"));
    assert!(eligible_process("javaw.exe"));
    assert!(game_class("SDL3") && game_class("LWJGL") && game_class("UnityWndClass"));
    assert!(windowed_game("RobloxPlayerBeta.exe") && windowed_game("CS2.exe"));
    assert!(!game_class("Chrome_WidgetWin_1") && !windowed_game("DiscordCanary.exe"));
}

unsafe fn discord_window()->Option<String>{
    use windows::{core::{PWSTR,w},Win32::{Foundation::CloseHandle,System::Threading::*,UI::WindowsAndMessaging::*}};
    let mut last=None;
    for _ in 0..128 {
        let Ok(h)=FindWindowExW(None,last.as_ref(),w!("Chrome_WidgetWin_1"),None) else{break};
        last=Some(h);
        let mut title=[0u16;512];
        let n=GetWindowTextW(h,&mut title);
        if n<=0{continue;}
        let mut pid=0;
        GetWindowThreadProcessId(h,Some(&mut pid));
        let Ok(proc)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid) else{continue};
        let mut buf=[0u16;1024];let mut len=1024;
        let result=QueryFullProcessImageNameW(proc,PROCESS_NAME_WIN32,PWSTR(buf.as_mut_ptr()),&mut len);
        let _=CloseHandle(proc);
        if result.is_err(){continue;}
        let path=String::from_utf16_lossy(&buf[..len as usize]);
        let exe=path.rsplit('\\').next()?;
        if matches!(exe.to_ascii_lowercase().as_str(),"discord.exe"|"discordcanary.exe"|"discordptb.exe"){
            return Some(window_token(&String::from_utf16_lossy(&title[..n as usize]),"Chrome_WidgetWin_1",exe));
        }
    }
    None
}



#[test]
fn headset_layout_and_device_changes(){
    assert_eq!(microphone_flags(0b1000,&json!({})),0b1010);
    assert_eq!(microphone_flags(0b1010,&json!({"mic_stereo":true})),0b1000);
    assert_eq!(audio_endpoint(&Value::Null),"default");
    assert_eq!(audio_endpoint(&json!(" ")),"default");
    let explicit=json!("{disconnected}");
    assert_eq!(audio_endpoint(&explicit),"{disconnected}");
    let mut list=vec![("default".into(),"Windows".into()),("{aaaaa}".into(),"USB".into()),("{bbbbb}".into(),"USB".into())];
    distinguish_devices(&mut list);
    assert_ne!(list[1].1,list[2].1);
    assert_eq!(list[1].0,"{aaaaa}");
    assert_eq!(list[0].1,"Windows");
}
