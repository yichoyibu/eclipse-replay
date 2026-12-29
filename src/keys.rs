use super::*;
type Combo = (u32,u32);
const DEFAULTS:[Combo;5]=[(1,90),(1,121),(1,120),(5,121),(3,77)];

pub(super) struct Bindings {
    pub(super) keys: [Combo;5],
    active: [bool;5],
    waiting: Option<usize>,
    verify: bool,
}
fn valid((mods,key):Combo)->bool {
    (1..=7).contains(&mods) && matches!(key,48..=57|65..=90|112..=122)
        && !(mods==1 && key==115)
}
fn label((mods,key):Combo)->String {
    let mut name=String::new();
    for (flag,prefix) in [(2,"Ctrl+"),(1,"Alt+"),(4,"Shift+")] {
        if mods&flag!=0 {name.push_str(prefix);}
    }
    if key>=112 { name.push_str(&format!("F{}",key-111)); }
    else { name.push(key as u8 as char); }
    name
}
fn decode(cfg:&Value)->[Combo;5] {
    serde_json::from_value::<[Combo;5]>(cfg["hotkeys"].clone()).ok()
        .filter(|keys|keys.iter().enumerate().all(|(i,&v)|valid(v)&&!keys[..i].contains(&v)))
        .unwrap_or(DEFAULTS)
}
impl Bindings {
    pub(super) fn new(cfg:&Value,verify:bool)->Self {
        Self{keys:decode(cfg),active:[false;5],waiting:None,verify}
    }
}
impl Control {
    pub(crate) unsafe fn register_bindings(&mut self){
        if !self.bindings.verify {
            for id in [271,272]{let _=UnregisterHotKey(self.hwnd,id);}
        }
        for (i,&(mods,key)) in self.bindings.keys.iter().enumerate() {
            if !self.bindings.active[i] {
                self.bindings.active[i]=self.bindings.verify ||
                    RegisterHotKey(self.hwnd,i as i32+1,HOT_KEY_MODIFIERS(mods)|MOD_NOREPEAT,key).is_ok();
            }
        }
        if !self.bindings.verify && !self.e.base.join("Gallery/panel-off.flag").is_file(){
            for (id,key) in [(271,118),(272,119)]{
                if !self.bindings.keys.contains(&(6,key)){
                    let _=RegisterHotKey(self.hwnd,id,MOD_CONTROL|MOD_SHIFT|MOD_NOREPEAT,key);
                }
            }
        }
        self.registered=self.bindings.active.iter().filter(|v|**v).count() as u32;
    }
    unsafe fn release_changed(&mut self,keys:&[Combo;5]){
        for (i,&new) in keys.iter().enumerate() {
            if self.bindings.keys[i]!=new && self.bindings.active[i] {
                if !self.bindings.verify {let _=UnregisterHotKey(self.hwnd,i as i32+1);}
                self.bindings.active[i]=false;
            }
        }
    }
    unsafe fn apply_bindings(&mut self,keys:[Combo;5],target:Option<usize>)->std::result::Result<(),String>{
        let old=self.bindings.keys;
        self.release_changed(&keys);
        self.bindings.keys=keys;
        self.register_bindings();
        let occupied=target.map_or(self.registered!=5,|i|!self.bindings.active[i]);
        let previous=self.e.cfg["hotkeys"].clone();
        let result=if occupied {
            Err("Сочетание занято другой программой".into())
        }else{
            self.e.cfg["hotkeys"]=json!(keys);
            self.e.persist()
        };
        if let Err(e)=result {
            self.e.cfg["hotkeys"]=previous;
            self.release_changed(&old);
            self.bindings.keys=old;
            self.register_bindings();
            return Err(e);
        }
        let tip=format!("Eclipse 2  •  {}",self.bind_label(0));
        put(&mut self.ni.szTip,&tip);
        if !self.bindings.verify {let _=Shell_NotifyIconW(NIM_MODIFY,&self.ni);}
        Ok(())
    }
    pub fn bind_label(&self,i:usize)->String {
        if self.bindings.waiting==Some(i) {return "Нажми сочетание…".into();}
        let mut text=label(self.bindings.keys[i]);
        if !self.bindings.verify && !self.bindings.active[i] {text.push_str("  !");}
        text
    }
    pub unsafe fn bind_start(&mut self,i:usize)->std::result::Result<(),String>{
        if i>=5 || GetForegroundWindow()!=self.hwnd {
            return Err("Настрой клавиши с рабочего стола".into());
        }
        self.bindings.waiting=Some(i);
        Ok(())
    }
    pub unsafe fn bind_cancel(&mut self){self.bindings.waiting=None;}
    pub unsafe fn bind_reset(&mut self)->std::result::Result<(),String>{
        self.bind_cancel();
        self.apply_bindings(DEFAULTS,None)
    }
    pub unsafe fn bind_input(&mut self,msg:&MSG)->bool{
        let Some(i)=self.bindings.waiting else{return false};
        if GetForegroundWindow()!=self.hwnd {self.bind_cancel();return false;}
        if msg.message==WM_HOTKEY && (1..=5).contains(&msg.wParam.0) {
            self.bind_cancel();
            if msg.wParam.0!=i+1 {self.note("Сочетание уже назначено");}
            return true;
        }
        if !matches!(msg.message,WM_KEYDOWN|WM_SYSKEYDOWN) {return false;}
        let key=msg.wParam.0 as u32;
        if msg.lParam.0&(1<<30)!=0 || matches!(key,16..=18|160..=165){return true;}
        self.bind_cancel();
        if key==27 {return true;}
        let down=|k|u32::from(GetKeyState(k)<0);
        let combo=(down(18)|down(17)<<1|down(16)<<2,key);
        let mut keys=self.bindings.keys;
        if !valid(combo)||down(91)+down(92)!=0 {
            self.note("Alt, Ctrl или Shift + буква, цифра или F1–F11");
        } else if keys.iter().enumerate().any(|(j,&k)|i!=j&&k==combo) {
            self.note("Сочетание уже назначено");
        } else {
            keys[i]=combo;
            if let Err(e)=self.apply_bindings(keys,Some(i)){self.note(&e);}
        }
        true
    }
}
#[test]
fn shortcuts(){
    assert_eq!(decode(&json!({})),DEFAULTS);
    assert_eq!(label(DEFAULTS[3]),"Alt+Shift+F10");
    let mut custom=DEFAULTS;
    custom[1]=(2,80);
    assert_eq!(decode(&json!({"hotkeys":custom})),custom);
    custom[2]=custom[1];
    assert_eq!(decode(&json!({"hotkeys":custom})),DEFAULTS);
    assert!(!valid((0,65)) && !valid((1,115)) && !valid((2,123)));
}
