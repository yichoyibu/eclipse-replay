use super::*;
const COLORS: [u32; 6] = [0xff7589, 0x76b900, 0x56a8ff, 0xfafafa, 0xbb91ff, 0xffb842];
const LENGTH: [u32; 7] = [30, 60, 90, 120, 180, 300, 420];
const LENGTH_NAME: [&str; 7] = ["0:30", "1:00", "1:30", "2:00", "3:00", "5:00", "7:00"];
const MIN_LEN: u32 = 10;
const MAX_LEN: u32 = 420;
const QUALITY: [(u32, u32); 9] = [
    (180, 15),
    (180, 16),
    (180, 18),
    (120, 15),
    (120, 16),
    (120, 18),
    (60, 15),
    (60, 16),
    (60, 20),
];
const BAR: Box2 = Box2(14., 9., 48., 42.);
const EXIT: Box2 = Box2(802., 9., 48., 42.);
fn tab(i: usize) -> Box2 {
    Box2(12., 72. + i as f32 * 44. + if i>=3{9.}else{0.} + if i>=6{9.}else{0.}, 212., 40.)
}
fn cell(i: usize, n: usize, y: f32) -> Box2 {
    let w = 564. / n as f32;
    Box2(264. + w * i as f32, y, w - 8., 50.)
}
fn length_btn(i: usize) -> Box2 {
    let w = 556. / 7.;
    Box2(264. + w * i as f32, 218., w - 6., 44.)
}
fn custom_minus() -> Box2 {
    Box2(352., 281., 52., 48.)
}
fn custom_field() -> Box2 {
    Box2(412., 281., 132., 48.)
}
fn custom_plus() -> Box2 {
    Box2(552., 281., 52., 48.)
}
fn apply_btn() -> Box2 {
    Box2(621., 416., 199., 48.)
}
fn format_len(n: u32) -> String {
    format!("{}:{:02}", n / 60, n % 60)
}
fn parse_len(s: &str) -> std::result::Result<u32, String> {
    let t = s.trim().replace(' ', "");
    if t.is_empty() {
        return Err("Введи длительность".into());
    }
    let n = if let Some((m, sec)) = t.split_once(':') {
        if m.is_empty()
            || sec.is_empty()
            || !m.chars().all(|c| c.is_ascii_digit())
            || !sec.chars().all(|c| c.is_ascii_digit())
        {
            return Err("Формат 1:30 или секунды".into());
        }
        let minutes: u32 = m
            .parse()
            .map_err(|_| "Формат 1:30 или секунды".to_string())?;
        let seconds: u32 = sec
            .parse()
            .map_err(|_| "Формат 1:30 или секунды".to_string())?;
        if seconds >= 60 {
            return Err("Секунды должны быть меньше 60".into());
        }
        minutes.saturating_mul(60).saturating_add(seconds)
    } else if t.chars().all(|c| c.is_ascii_digit()) {
        t.parse()
            .map_err(|_| "Формат 1:30 или секунды".to_string())?
    } else {
        return Err("Формат 1:30 или секунды".into());
    };
    if n > MAX_LEN {
        return Err("Максимум 7:00".into());
    }
    if n < MIN_LEN {
        return Err("Минимум 10 сек".into());
    }
    Ok(n)
}
fn dot(i: usize) -> Box2 {
    Box2(266. + i as f32 * 89., 115., 52., 52.)
}
fn toggle(i: usize) -> Box2 {
    Box2(706., 248. + i as f32 * 77., 114., 42.)
}
#[derive(Default)]
pub struct Settings {
    pub page: usize,
    pub hover: usize,
    chosen: u32,
    stats: String,
    pub editing: bool,
    draft: String,
    destination: std::path::PathBuf,
    sources: [Vec<(String,String)>;2],
    picker:Option<usize>,
    offset:usize,
    eco:bool,
    game:bool,
    logo:usize,
    memory:u32,
}
impl Settings {
    pub unsafe fn open(&mut self, page: usize, app: &Control) {
        self.page = page;
        self.picker=None;
        self.offset=0;
        if page==4 {self.sources=[app.e.mic_devices(),app.e.output_devices()];}
        let dir=app.e.base.join("Gallery");
        self.eco=dir.join("economy.flag").is_file();
        self.game=!dir.join("panel-off.flag").is_file();
        self.logo=std::fs::read_to_string(dir.join("logo-mode.txt")).ok().and_then(|s|s.trim().parse().ok()).unwrap_or(0);
        self.memory=app.e.cfg["replay_mb"].as_u64().unwrap_or(2048) as u32;
        self.destination = app.e.dir.clone();
        self.chosen = app.e.seconds.clamp(MIN_LEN, MAX_LEN);
        self.hover = 0;
        self.stats = app.e.stats();
        self.editing = false;
        self.draft = format_len(self.chosen)
    }
    pub fn begin_edit(&mut self) {
        self.editing = true;
        self.draft.clear();
    }
    pub fn type_char(&mut self, c: char) {
        if !self.editing {
            return;
        }
        if (c.is_ascii_digit() || c == ':') && self.draft.len() < 5 {
            self.draft.push(c)
        }
    }
    pub fn backspace(&mut self) {
        if self.editing {
            self.draft.pop();
        }
    }
    pub fn cancel_edit(&mut self) {
        self.editing = false;
        self.draft = format_len(self.chosen)
    }
    pub fn apply_draft(&mut self) -> std::result::Result<(), String> {
        if self.editing {
            self.chosen = parse_len(&self.draft)?;
            self.editing = false;
            self.draft = format_len(self.chosen)
        }
        Ok(())
    }
    fn nudge(&mut self, delta: i32) {
        let next = (self.chosen as i32 + delta).clamp(MIN_LEN as i32, MAX_LEN as i32) as u32;
        self.chosen = next;
        self.editing = false;
        self.draft = format_len(next)
    }
    pub fn close_picker(&mut self)->bool {self.picker.take().is_some()}
    pub fn hit(&self, x: f32, y: f32) -> usize {
        if let Some(i)=self.picker {
            for j in 0..self.sources[i].len().saturating_sub(self.offset).min(6){
                if device_line(j).hit(x,y){return 200+j;}
            }
            if self.offset>0 && prev_page().hit(x,y){return 207;}
            if self.offset+6<self.sources[i].len() && next_page().hit(x,y){return 208;}
            return 209;
        }
        if BAR.hit(x, y) {
            return 1;
        }
        if EXIT.hit(x, y) {
            return 2;
        }
        for i in 0..9 {
            if tab(i).hit(x, y) {
                return 10 + i;
            }
        }
        for id in 100..=137 {
            if let Some(b)=extra(self.page,id) {
                if b.hit(x,y){return id;}
            }
        }
        if self.page==6 {
            for i in 0..3 {
                if storage_button(i).hit(x,y) {return 80+i;}
            }
        }
        match self.page {
            1 => {
                for i in 0..4 {if logo_box(i).hit(x,y){return 160+i;}}
                for i in 0..4 {if interface_switch(i).hit(x,y){return 30+i;}}
                for i in 0..6 {
                    if dot(i).hit(x, y) {
                        return 20 + i;
                    }
                }

            }
            2 => {
                for i in 0..4 {if memory_box(i).hit(x,y){return 150+i;}}
                for i in 0..7 {
                    if length_btn(i).hit(x, y) {
                        return 40 + i;
                    }
                }
                if custom_minus().hit(x, y) {
                    return 47;
                }
                if custom_plus().hit(x, y) {
                    return 48;
                }
                if custom_field().hit(x, y) {
                    return 49;
                }
                if apply_btn().hit(x, y) {
                    return 56;
                }
            }
            3 => {
                for i in 0..QUALITY.len() {
                    if cell(i % 3, 3, 152. + (i / 3) as f32 * 62.).hit(x, y) {
                        return 90 + i;
                    }
                }
            }
            4 => {
                for i in 0..4 {if gain_box(i).hit(x,y){return 60+i;}}
                if Box2(264.,216.,556.,32.).hit(x,y) {return 69;}
                for i in 0..5 {if sound_box(i).hit(x,y){return 64+i;}}
            }
            5 => {
                if toggle(0).hit(x, y) {
                    return 70;
                }
                if toggle(1).hit(x, y) {
                    return 76;
                }
                for i in 0..5 {
                    if cell(i, 5, 158.).hit(x, y) {
                        return 71 + i;
                    }
                }
            }
            _ => {}
        }
        0
    }
    pub unsafe fn click(&mut self, k: usize, app: &mut Control) -> std::result::Result<(), String> {
        app.bind_cancel();
        match k {
            100..=104=>app.bind_start(k-100)?,
            105=>app.bind_reset()?,
            110..=121 | 130..=137=>{
                let (name,value)=match k {
                    110=>("notify_enabled",Value::Bool(app.e.cfg["notify_enabled"]==false)),
                    111..=114=>("notify_position",(k-111).into()),
                    115..=117=>("notify_seconds",[2,3,5][k-115].into()),
                    118..=120=>("notify_size",[85,100,115][k-118].into()),
                    121=>{
                        app.toast=None;
                        app.toast=toast::Toast::new(app.hwnd,"Повтор сохранён · Пример",app.state().accent,
                            app.e.cfg["capture"]!=false,&app.e.cfg);
                        if app.toast.is_none(){return Err("Не удалось показать пример".into());}
                        return Ok(());
                    },
                    130|131|133|134=>("video_codec",Value::String(match k{131=>"av1",133=>"h264",134=>"hevc",_=>"auto"}.into())),
                    135..=137=>("notice_style",Value::String(["emoji","icons","text"][k-135].into())),
                    _=>("separate_audio",Value::Bool(app.e.cfg["separate_audio"]!=true)),
                };
                let prev=app.e.cfg[name].clone();
                app.e.cfg[name]=value;
                if let Err(e)=app.e.persist(){app.e.cfg[name]=prev;return Err(e);}
                if name=="notice_style"{
                    app.toast=None;
                    app.toast=toast::Toast::new(app.hwnd,"Повтор сохранён · Пример",app.state().accent,app.e.cfg["capture"]!=false,&app.e.cfg);
                }
            }
            1 => self.page = 0,
            10..=18 => self.open(k - 9, app),
            80 => {
                if let Some(dir)=pick_folder(app.hwnd,&self.destination)? {
                    self.destination=dir;
                }
            }
            81 => {
                std::process::Command::new("explorer.exe").arg(&app.e.dir)
                    .spawn().map_err(|e|e.to_string())?;
            }
            82 if self.destination!=app.e.dir => {
                app.e.change_directory(self.destination.clone())?;
                app.note("Папка клипов изменена");
            }
            20..=25 => {
                app.e.cfg["accent"] = serde_json::json!(format!("#{:06x}", COLORS[k - 20]));
                app.e.persist()?
            }
            30 => {
                app.act("capture")?;
            }
            31 => {
                app.act("autostart")?;
            }
            32|33=>{
                let file=app.e.base.join("Gallery").join(if k==32 {"economy.flag"} else {"panel-off.flag"});
                if file.exists(){std::fs::remove_file(&file)}else{std::fs::File::create_new(&file).map(|_|())}.map_err(|e|e.to_string())?;
                if k==32{self.eco=file.is_file();if !self.eco && app.e.base.join("Gallery/EclipseGallery.exe").is_file(){app.library(false)?;}}else{self.game=!self.game;app.register_bindings();}
            }
            160..=163=>{
                std::fs::write(app.e.base.join("Gallery/logo-mode.txt"),(k-160).to_string()).map_err(|e|e.to_string())?;
                self.logo=k-160;
            }
            150..=153=>self.memory=LIMITS[k-150],
            56 => {
                self.apply_draft()?;
                if self.chosen != app.e.seconds || self.memory!=app.e.cfg["replay_mb"].as_u64().unwrap_or(2048) as u32 {
                    let old=app.e.cfg["replay_mb"].clone();
                    app.e.cfg["replay_mb"]=self.memory.into();
                    if let Err(e)=app.e.change_length(self.chosen){app.e.cfg["replay_mb"]=old;return Err(e);}
                }
            }
            40..=46 => {
                self.chosen = LENGTH[k - 40];
                self.editing = false;
                self.draft = format_len(self.chosen)
            }
            47 => self.nudge(-15),
            48 => self.nudge(15),
            49 => self.begin_edit(),
            90..=98 => {
                let (fps, cq) = QUALITY[k - 90];
                app.e.cfg["fps"] = fps.into();
                app.e.cfg["cq"] = cq.into();
                app.e.persist()?
            }
            60..=63 => app.e.volume(-3 * (k as i32 - 60))?,
            64 => app.e.mic(app.e.mute)?,
            65 => app.e.toggle_duck()?,
            69 => app.e.toggle_chat()?,
            66 => app.e.set_external(app.e.cfg["external_audio"]==false)?,
            67|68=>{
                let i=k-67;
                self.sources[i]=if i==0{app.e.mic_devices()}else{app.e.output_devices()};
                self.picker=Some(i);
                self.offset=0;
            }
            200..=205=>{
                if let Some(i)=self.picker.take(){
                    if let Some((id,_))=self.sources[i].get(self.offset+k-200){
                        if i==0{app.e.set_mic_device(id)?}else{app.e.set_output_device(id)?}
                    }
                }
            }
            207=>self.offset=self.offset.saturating_sub(6),
            208=>self.offset+=6,
            209=>self.picker=None,
            76 => app.e.listen(!app.e.listening)?,
            70..=75 => {
                if k == 70 {
                    app.e.cfg["pitch_on"] = (app.e.cfg["pitch_on"] != true).into();
                } else {
                    let n = if k == 73 {
                        0
                    } else {
                        app.e.pitch() + [-10, -1, 0, 1, 10][k - 71]
                    };
                    app.e.cfg["pitch10"] = n.clamp(-120, 120).into();
                }
                app.e.sync_pitch();
                app.e.persist()?
            }
            _ => {}
        }
        Ok(())
    }
    pub unsafe fn draw(&self, p: &Paint, app: &Control) -> Result<()> {
        let g = p.accent;
        p.rt.BeginDraw();
        p.rt.Clear(Some(&D2D1_COLOR_F::default()));
        let sections=[
            "Интерфейс",
            "Повтор",
            "Качество записи",
            "Звук и микрофон",
            "Высота голоса",
            "Папка клипов",
            "Горячие клавиши",
            "Уведомления",
            "Кодек и дорожки",
        ];
        p.fill(Box2(0.,0.,864.,504.),0x0d0d0f);
        p.fill(Box2(0.,0.,236.,504.),0x131315);
        p.fill(Box2(236.,0.,1.,504.),0x242427);
        p.fill(Box2(260.,59.,560.,1.),0x27272a);
        p.text(BAR,"‹",25,if self.hover==1{g}else{GREY});
        p.text(EXIT,"×",21,if self.hover==2{g}else{GREY});
        p.left(Box2(64.,0.,169.,60.),"Настройки",18,FG);
        p.left(Box2(264.,0.,520.,60.),sections[self.page.saturating_sub(1).min(8)],19,FG);
        let button = |b: Box2, txt: &str, id: usize, active: bool| {
            let hot=id==self.hover;
            let action=matches!(id,56|82|121);
            let col=if active && action {g} else if active {skin::tone(0x151517,g,if hot{0.24}else{0.15})} else if hot {0x303034} else {0x202023};
            let pad=if b.3>=44.{4.}else{2.};
            p.rounded(Box2(b.0+1.,b.1+pad,b.2-2.,b.3-pad*2.),6.,col);
            let font=if b.2<90. || txt.chars().count()>19 {14} else {15};
            p.text(b,txt,font,if active && !action{skin::tone(g,0xffffff,0.22)}else{ink(col)})
        };
        let switch=|b:Box2,id:usize,on:bool|{
            let col=if on{g}else if self.hover==id{0x53535b}else{0x38383f};
            p.rounded(Box2(b.0+b.2-40.,b.1+b.3/2.-11.,40.,22.),11.,col);
            p.rounded(Box2(b.0+b.2-if on{20.}else{38.},b.1+b.3/2.-9.,18.,18.),9.,if on && ink(g)==0x070709{0x19191c}else{FG});
        };
        let symbols=["interface","replay","record","sound","pitch","folder","keys","bell","codec"];
        for (i, name) in sections
        .iter()
        .enumerate()
        {
            let b=tab(i);
            let active=self.page==i+1;
            if active || self.hover==10+i {p.rounded(Box2(b.0,b.1+1.,b.2,b.3-2.),6.,if active{0x27272b}else{0x1f1f22});}
            p.symbol(symbols[i],b.0+21.,b.1+20.,16.,if active{g}else{0xbcbcc6});
            p.left(Box2(b.0+42.,b.1,b.2-44.,b.3),name,15,if active{FG}else{0xc3c3ca});
        }
        for y in [206.,347.] {p.fill(Box2(28.,y,178.,1.),0x29292c);}
        let title = |y, txt: &str| p.left(Box2(264., y, 556., 38.), txt, 17, FG);
        let small = |y, txt: &str| p.left(Box2(264., y, 556., 34.), txt, 14, 0xaaaab3);
        let row = |i: usize, txt: &str, on: bool| {
            let b = toggle(i);
            p.fill(Box2(264., b.1 - 16., 556., 1.), 0x252525);
            p.left(Box2(264., b.1, 419., 42.), txt, 15, FG);
            switch(b,if i==0{70}else{76},on)
        };
        match self.page {
            1 => {
                title(72., "Цвет интерфейса");
                for (i, c) in COLORS.into_iter().enumerate() {
                    let b = dot(i);
                    let circle = |r| D2D1_ELLIPSE {
                        point: D2D_POINT_2F {
                            x: b.0 + 26.,
                            y: b.1 + 26.,
                        },
                        radiusX: r,
                        radiusY: r,
                    };
                    p.brush.SetColor(&rgb(c));
                    p.rt.FillEllipse(
                        &circle(if self.hover == 20 + i { 17. } else { 15. }),
                        &p.brush,
                    );
                    if c == g {
                        p.rt.DrawEllipse(&circle(20.), &p.brush, 2., None);
                        p.symbol("check",b.0+26.,b.1+26.,16.,ink(c))
                    }
                }
                small(173.,"Логотип Eclipse");
                for (i,label) in ["В цвет темы","Мини","Белый","Скрыть"].iter().enumerate(){button(logo_box(i),label,160+i,self.logo==i);}
                for (i,(label,on)) in [("Показывать HUD в трансляциях",app.e.cfg["capture"]!=false),("Запускать вместе с Windows",app.e.startup_link().is_file()),("Экономия RAM   ·   Галерея по запросу",self.eco),("Игровой режим",self.game)].iter().enumerate(){
                    let b=interface_switch(i);
                    p.left(Box2(264.,b.1,455.,b.3),label,15,FG);
                    switch(b,30+i,*on);
                }
                p.left(Box2(264.,442.,200.,42.),"Значки уведомлений",15,FG);
                let style=app.e.cfg["notice_style"].as_str().unwrap_or("emoji");
                for (i,(key,label)) in [("emoji","Эмодзи"),("icons","Eclipse"),("text","Без значка")].iter().enumerate(){
                    button(extra(1,135+i).unwrap(),label,135+i,style==*key);
                }
            }
            2 => {
                title(78., "Длительность повтора");
                let shown = if self.editing {
                    if self.draft.is_empty() {
                        " ".into()
                    } else {
                        self.draft.clone()
                    }
                } else {
                    format_len(self.chosen)
                };
                p.left(Box2(264., 119., 556., 54.), &shown, 36, g);
                small(172., "Быстрый выбор");
                for i in 0..7 {
                    button(
                        length_btn(i),
                        LENGTH_NAME[i],
                        40 + i,
                        !self.editing && self.chosen == LENGTH[i],
                    )
                }
                p.left(Box2(264., 287., 80., 36.), "Вручную", 15, GREY);
                button(custom_minus(), "−", 47, false);
                let custom_on = self.editing || !LENGTH.contains(&self.chosen);
                button(custom_field(), &shown, 49, custom_on);
                button(custom_plus(), "+", 48, false);
                p.left(Box2(264.,344.,140.,42.),"Буфер в ОЗУ",15,FG);
                for (i,t) in ["1 ГБ","2 ГБ","3 ГБ","Без лимита"].iter().enumerate(){button(memory_box(i),t,150+i,self.memory==LIMITS[i]);}
                let changed=self.chosen!=app.e.seconds || self.editing || self.memory!=app.e.cfg["replay_mb"].as_u64().unwrap_or(2048) as u32;
                p.left(Box2(264.,404.,345.,66.),if changed{"Применение сбросит текущий буфер."}else{"При заполнении буфера клип будет короче."},14,GREY);
                button(
                    apply_btn(),
                    if changed {
                        "Применить"
                    } else {
                        "Применено"
                    },
                    56,
                    changed,
                )
            }
            3 => {
                title(92., app.e.encoder);
                for (i, (fps, cq)) in QUALITY.into_iter().enumerate() {
                    button(
                        cell(i % 3, 3, 152. + (i / 3) as f32 * 62.),
                        &format!("{fps} FPS     Q {cq}"),
                        90 + i,
                        app.e.cfg["fps"] == fps && app.e.cfg["cq"] == cq,
                    )
                }
                small(
                    337.,
                    "Чем ниже Q, тем выше качество и больше размер файла.",
                );
                small(
                    371.,
                    "Новый режим включится после перезапуска Eclipse.",
                );
                small(416., &self.stats)
            }
            4 => {
                let external=app.e.cfg["external_audio"]!=false;
                for (i,label,on) in [(0,"Микрофон",!app.e.mute),(1,"Приглушать звук во время речи",app.e.cfg["ducking"]!=false),(2,"Записывать внешние звуки",external)]{
                    let b=sound_box(i);
                    p.left(Box2(264.,b.1,445.,b.3),label,16,FG);
                    switch(b,64+i,on);
                }
                for i in 0..2{
                    let b=sound_box(3+i);
                    let id=app.e.cfg[if i==0{"mic_device"}else{"output_device"}].as_str().unwrap_or("default");
                    let label=self.sources[i].iter().find(|x|x.0==id).map(|x|x.1.as_str()).unwrap_or(if id=="default"{"По умолчанию Windows"}else{"Устройство отключено"});
                    p.rounded(b,6.,if self.hover==67+i{0x303036}else{0x202024});
                    p.symbol(if i==0{"pitch"}else{"sound"},b.0+22.,b.1+22.,17.,g);
                    p.left(Box2(b.0+43.,b.1,463.,b.3),&short(label,48),14,FG);
                    p.text(Box2(b.0+510.,b.1,44.,b.3),"⌄",20,GREY);
                }
                if external {small(214.,"Включая Discord на выбранном устройстве вывода");}
                else {
                    p.left(Box2(264.,216.,435.,32.),"Добавить Discord к звуку игры",14,FG);
                    switch(Box2(748.,216.,72.,32.),69,app.e.cfg["discord_audio"]==true);
                }
                p.left(Box2(264.,308.,540.,34.),"Громкость звука в клипе",15,FG);
                for i in 0..4{
                    let db= -3*i as i32;
                    button(gain_box(i),&format!("{db} дБ"),60+i,(app.e.cfg["volume"].as_f64().unwrap_or(0.708)-10f64.powf(db as f64/20.)).abs()<0.01);
                }
                if let Some(i)=self.picker{
                    p.rounded(Box2(254.,73.,587.,414.),16.,0x16161b);
                    p.left(Box2(278.,82.,455.,44.),if i==0{"Выбор микрофона"}else{"Устройство вывода"},18,FG);
                    p.text(Box2(779.,80.,44.,44.),"×",21,GREY);
                    let selected=app.e.cfg[if i==0{"mic_device"}else{"output_device"}].as_str().unwrap_or("default");
                    for (j,(id,label)) in self.sources[i].iter().skip(self.offset).take(6).enumerate(){
                        let b=device_line(j);
                        let active=selected==id;
                        if active || self.hover==200+j {p.rounded(b,9.,if active{shade(g)}else{0x29292f});}
                        p.left(Box2(b.0+13.,b.1,493.,b.3),&short(label,50),14,if active{g}else{FG});
                        if active{p.text(Box2(775.,b.1,40.,b.3),"✓",17,g);}
                    }
                    if self.offset>0{button(prev_page(),"Назад",207,false);}
                    if self.offset+6<self.sources[i].len(){button(next_page(),"Далее",208,false);}
                }
            }
            5 => {
                title(
                    92.,
                    &format!(
                        "Сдвиг    {:+.1} полутона",
                        app.e.pitch() as f32 / 10.
                    ),
                );
                for (i, t) in ["−1", "−0,1", "Сброс", "+0,1", "+1"].iter().enumerate() {
                    button(cell(i, 5, 158.), t, i + 71, false);
                }
                row(0, "Изменять голос в клипах", app.e.cfg["pitch_on"] == true);
                row(1, "Слушать в наушниках", app.e.listening);
                small(
                    388.,
                    if app.e.mute {
                        "Микрофон выключен"
                    } else {
                        "Только новые записи и повторы"
                    },
                );
                small(
                    424.,
                    "При выходе прослушивание отключится. Звук может попасть в повтор.",
                );
            }
            6 => {
                let changed=self.destination!=app.e.dir;
                title(88.,"Куда сохранять видео");
                small(127.,"Записи, повторы, обрезка и Blur");
                p.rounded(Box2(264.,176.,556.,54.),10.,0x1c1c20);
                let label=folder_label(&self.destination);
                p.left(Box2(272.,176.,540.,54.),&label,16,if changed {g} else {FG});
                button(storage_button(0),"Выбрать папку",80,false);
                button(storage_button(1),"Открыть текущую",81,false);
                small(314.,"В галерее откроется новая папка. Старые файлы останутся на месте.");
                if changed && app.e.active() {
                    small(351.,"При смене папки несохранённый буфер повтора сбросится.");
                }
                button(storage_button(2),if changed {"Применить"} else {"Сохранено"},82,changed);
            }
            7=>{
                title(78.,"Действия");
                small(113.,"Нажми на сочетание и введи новое. Esc отменяет ввод.");
                for (i,label) in ["Открыть Eclipse","Сохранить повтор","Начать или остановить запись","Включить или выключить повтор","Переключить микрофон"].iter().enumerate(){
                    let b=extra(7,100+i).unwrap();
                    p.left(Box2(264.,b.1,306.,b.3),label,15,FG);
                    button(b,&app.bind_label(i),100+i,false);
                }
                button(extra(7,105).unwrap(),"Вернуть стандартные",105,false);
            }
            8=>{
                let cfg=&app.e.cfg;
                let enabled=cfg["notify_enabled"]!=false;
                let option=|id,label:&str,active|button(extra(8,id).unwrap(),label,id,active);
                p.left(Box2(262.,77.,370.,44.),"Показывать уведомления",17,FG);
                switch(extra(8,110).unwrap(),110,enabled);
                small(122.,"Положение на экране");
                for (i,label) in ["Верх слева","Верх справа","Низ слева","Низ справа"].iter().enumerate(){
                    let v=i^1;
                    option(111+v,label,cfg["notify_position"].as_u64().unwrap_or(0)==v as u64);
                }
                small(206.,"Длительность");
                for (i,v) in [2,3,5].iter().enumerate(){
                    option(115+i,&format!("{v} сек"),cfg["notify_seconds"].as_u64().unwrap_or(3)==*v);
                }
                small(289.,"Размер");
                for (i,v) in [85,100,115].iter().enumerate(){
                    option(118+i,&format!("{v}%"),cfg["notify_size"].as_u64().unwrap_or(100)==*v);
                }
                button(extra(8,121).unwrap(),"Проверить",121,false);
                small(438.,"Сообщения об ошибках останутся видны.");
            }
            9=>{
                let choice=crate::engine::video_choice(&app.e.cfg);
                let split=app.e.cfg["separate_audio"]==true;
                title(80.,"Кодировщик видео");
                small(121.,&format!("Сейчас используется {}",app.e.encoder));
                for (id,key,label) in [(130,"auto","Авто"),(133,"h264","H.264"),(134,"hevc","H.265 / HEVC"),(131,"av1","AV1")]{
                    button(extra(9,id).unwrap(),label,id,choice==key);
                }
                small(210.,if choice!=app.e.initial_codec{"Выбранный кодек включится после перезапуска."}
                    else if app.e.fallback{"Выбранный кодек не запустился. Запись идёт в H.264."}
                    else {match choice{
                        "hevc"=>"Компактные файлы. Для просмотра нужен декодер HEVC.",
                        "av1"=>"Для записи и просмотра нужна поддержка AV1.",
                        "h264"=>"Для совместимости с проигрывателями и видеоредакторами.",
                        _=>"Если видео не открывается в Windows, выбери H.264."
                    }});
                p.fill(Box2(264.,266.,556.,1.),0x262626);
                p.left(Box2(265.,285.,377.,44.),"Раздельные аудиодорожки",17,FG);
                switch(extra(9,132).unwrap(),132,split);
                small(342.,"1   Общий микс       2   Звук компьютера       3   Микрофон");
                small(377.,"Дорожки сохраняются в исходных записях и повторах.");
                p.left(Box2(264.,427.,556.,34.),"Изменения вступят в силу после перезапуска Eclipse.",15,g);
            }
            _ => {}
        }
        p.present()
    }
}

fn storage_button(i:usize)->Box2 {
    [Box2(264.,246.,270.,46.),Box2(550.,246.,270.,46.),Box2(430.,403.,224.,48.)][i]
}
fn folder_label(dir:&std::path::Path)->String {
    let path=dir.to_string_lossy().replace('/',"\\");
    let chars:Vec<_>=path.chars().collect();
    if chars.len()<=49 {path} else {
        format!("{}…{}",chars[..14].iter().collect::<String>(),chars[chars.len()-32..].iter().collect::<String>())
    }
}
unsafe fn pick_folder(hwnd:HWND,current:&std::path::Path)->std::result::Result<Option<std::path::PathBuf>,String>{
    use windows::Win32::{System::Com::*,UI::Shell::*};
    let run=|| -> Result<Option<std::path::PathBuf>> {
        let picker:IFileOpenDialog=CoCreateInstance(&FileOpenDialog,None,CLSCTX_INPROC_SERVER)?;
        picker.SetOptions(picker.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_DONTADDTORECENT)?;
        picker.SetTitle(w!("Куда сохранять клипы Eclipse"))?;
        let initial=HSTRING::from(current.as_os_str());
        if let Ok(folder)=SHCreateItemFromParsingName::<_,_,IShellItem>(&initial,None){
            let _=picker.SetFolder(&folder);
        }
        match picker.Show(hwnd) {
            Err(e) if e.code().0 as u32==0x800704c7=>return Ok(None),
            other=>other?,
        }
        let raw=picker.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let text=raw.to_string();
        CoTaskMemFree(Some(raw.0.cast()));
        let mut dir=std::path::PathBuf::from(text?);
        if dir.parent().is_none(){dir.push("Eclipse");}
        Ok(Some(dir))
    };
    run().map_err(|e|e.to_string())
}
#[test]
fn storage_controls(){
    let mut settings=Settings::default();
    assert_eq!(settings.hit(100.,320.),15);
    settings.page=6;
    for i in 0..3 {
        let b=storage_button(i);
        assert_eq!(settings.hit(b.0+10.,b.1+10.),80+i);
    }
    assert!(folder_label(std::path::Path::new(&"Видео".repeat(25))).chars().count()<50);
}

fn extra(page:usize,id:usize)->Option<Box2>{
    let choice=|i,n,y|{let mut b=cell(i,n,y);b.3=43.;b};
    Some(match (page,id){
        (7,100..=104)=>Box2(571.,157.+(id-100) as f32*51.,249.,42.),
        (7,105)=>Box2(415.,425.,254.,42.),
        (8,110)=>Box2(674.,77.,146.,42.),
        (8,111..=114)=>choice((id-111)^1,4,157.),
        (8,115..=117)=>choice(id-115,3,241.),
        (8,118..=120)=>choice(id-118,3,324.),
        (8,121)=>Box2(432.,389.,220.,43.),
        (1,135..=137)=>Box2(465.+(id-135) as f32*120.,442.,115.,42.),
        (9,130|131|133|134)=>choice(match id{130=>0,133=>1,134=>2,_=>3},4,161.),
        (9,132)=>Box2(674.,285.,146.,44.),
        _=>return None,
    })
}
#[test]
fn extra_settings_hit(){
    let mut prefs=Settings::default();
    for page in [1,7,8,9] {
        prefs.page=page;
        for id in 100..=137{
            if let Some(b)=extra(page,id){assert_eq!(prefs.hit(b.0+10.,b.1+10.),id);}
        }
    }
}

const LIMITS:[u32;4]=[1024,2048,3072,0];
fn memory_box(i:usize)->Box2{Box2(400.+i as f32*104.,343.,if i==3{108.}else{98.},44.)}
fn logo_box(i:usize)->Box2{Box2(264.+i as f32*141.,207.,132.,40.)}
fn interface_switch(i:usize)->Box2{Box2(264.,251.+i as f32*46.,556.,44.)}
fn gain_box(i:usize)->Box2{Box2(264.+i as f32*141.,347.,132.,42.)}
fn sound_box(i:usize)->Box2{[Box2(748.,73.,72.,42.),Box2(748.,410.,72.,44.),Box2(748.,175.,72.,42.),Box2(264.,118.,556.,44.),Box2(264.,251.,556.,44.)][i]}
fn device_line(i:usize)->Box2{Box2(268.,134.+i as f32*48.,558.,44.)}
fn prev_page()->Box2{Box2(271.,431.,135.,41.)}
fn next_page()->Box2{Box2(686.,431.,135.,41.)}
fn short(s:&str,n:usize)->String{
 if s.chars().count()<=n{return s.to_string();}
 format!("{}…{}",s.chars().take(n-11).collect::<String>(),s.chars().skip(s.chars().count()-10).collect::<String>())
}
fn ink(c:u32)->u32{
 let channel=|i:u32|{let v=((c>>i)&255) as f32/255.;if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}};
 if 0.2126*channel(16)+0.7152*channel(8)+0.0722*channel(0)>0.179{0x070709}else{0xffffff}
}
fn shade(c:u32)->u32{let f=|i:u32|(((c>>i)&255)+24*5)/6;(f(16)<<16)|(f(8)<<8)|f(0)}

