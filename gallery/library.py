from engine import *
import ctypes as ct,traceback,types,tkinter as t
from PIL import Image,ImageTk
import palette,locale_ui as loc, bubble
k=ct.windll.kernel32;u=ct.windll.user32
k.CreateMutexW.restype=ct.c_void_p
test='--check' in sys.argv
warm='--warm' in sys.argv
shared=warm and '--shared-dim' in sys.argv
mx=my=0
full=False
def owner_window():
 if not warm:return u.FindWindowW('EclipseNativePanel','Eclipse 2')
 pid=int(sys.argv[sys.argv.index('--warm')+1]);hw=0
 while True:
  hw=u.FindWindowExW(0,hw,'EclipseNativePanel','Eclipse 2')
  if not hw:return 0
  who=ct.c_uint();u.GetWindowThreadProcessId(hw,ct.byref(who))
  if who.value==pid:return hw
lock=k.CreateMutexW(None,False,'Local\\EclipseLibraryTest' if test else 'Local\\EclipseLibrary')
if k.GetLastError()==183:sys.exit(0)
palette.select(next((key for key,v in palette.colors.items() if v[0]==cfg.get('accent')),'eclipse'),False)
G=palette.accent;K='#090909';F='#f7f7f7';A='#b6b6b6'
if (R/'VLC/libvlc.dll').exists():
 os.environ['PYTHON_VLC_LIB_PATH']=str(R/'VLC/libvlc.dll')
 os.environ['PYTHON_VLC_MODULE_PATH']=os.environ['VLC_PLUGIN_PATH']=str(R/'VLC/plugins')
 vlcdir=os.add_dll_directory(str(R/'VLC'))
import gallery as ga
display46.dpi()
root=t.Tk();root.withdraw();root.title('Eclipse Library');root.overrideredirect(True)
root.attributes('-topmost',True);root.configure(bg=K)
sw,sh=root.winfo_screenwidth(),root.winfo_screenheight()
shade=t.Toplevel(root);shade.withdraw();shade.overrideredirect(True);shade.configure(bg='black')
shade.title('Eclipse Library Shade');shade.attributes('-alpha',.004 if shared else .7);shade.attributes('-topmost',True);shade.geometry(f'{sw}x{sh}+0+0')
stage=None;page='';visible=False;toast=None;notice_job=None
def log(msg):
 with (R/'gallery.log').open('a',encoding='utf8') as f:print(time.ctime(),msg,file=f)
def error(*a):log(''.join(traceback.format_exception(*a)))
root.report_callback_exception=error
def textline(x,y,s,size=16,col=F,bold=False):
 l=t.Label(stage,text=s,font=('Segoe UI',-size,'bold' if bold else 'normal'),fg=col,bg=K,anchor='w',padx=0)
 l.place(x=x,y=y);return l
class Action(t.Label):
 def __init__(self,parent,command,**kw):
  super().__init__(parent,**kw)
  self.command=command;self.armed=False
  self.bind('<ButtonPress-1>',self.press)
  self.bind('<ButtonRelease-1>',self.release)
  self.bind('<Return>',lambda e:(self.invoke(),'break')[1])
  self.bind('<space>',lambda e:(self.invoke(),'break')[1])
 def config(self,**kw):
  if 'command' in kw:self.command=kw.pop('command')
  if kw:super().configure(**kw)
 def invoke(self):
  if self['state']!='disabled':return self.command()
 def press(self,e):
  self.armed=self['state']!='disabled'
  if self.armed:self.config(bg='#292929')
 def release(self,e):
  armed,self.armed=self.armed,False
  inside=0<=e.x<self.winfo_width() and 0<=e.y<self.winfo_height()
  self.config(bg='#202020' if inside else K)
  if inside and armed:self.invoke()
  return 'break'
def btn(x,y,w,h,txt,fn,sz=13,color=F,img=None):
 b=Action(stage,fn,text=txt,font=('Segoe UI',sz,'bold'),bg=K,fg=color,relief='flat',bd=0,highlightthickness=0,padx=0,pady=0,disabledforeground=A,cursor='hand2',compound='left',takefocus=True)
 if img:b.pic=ImageTk.PhotoImage(img);b.config(image=b.pic)
 b.place(x=x,y=y,width=w,height=h)
 b.bind('<Enter>',lambda e:b.config(bg='#202020',fg=G) if b['state']!='disabled' else None)
 b.bind('<Leave>',lambda e:b.config(bg=K,fg=color))
 return b
def notice_layout(im):
 size=cfg.get('notify_size',100)
 if size in (85,115):
  im=im.resize(tuple((n*size+50)//100 for n in im.size),Image.Resampling.LANCZOS)
 pos=cfg.get('notify_position',0)
 left=pos in (1,3)
 return im,mx+24 if left else mx+sw-im.width-24,my+sh-im.height-24 if pos in (2,3) else my+24,left
def banner(title,detail=''):
 global toast,notice_job
 if not ga.smooth.active():progress_close()
 if cfg.get('notify_enabled',True) is False and ('Копия сохранена' in detail or title in ('Копия сохранена','Обработка отменена')):return
 if toast:toast.close()
 if notice_job:root.after_cancel(notice_job)
 im=bubble.render(title,detail,Image.open(R/'eclipse_icons/gallery-red.png').convert('RGBA'))
 im,x,y,left=notice_layout(im)
 seconds=cfg.get('notify_seconds',3)
 if seconds not in (2,3,5):seconds=3
 current=toast=bubble.Toast(im,x,cfg.get('capture',True),y,left)
 start=time.perf_counter()
 def tick():
  global toast,notice_job
  age=time.perf_counter()-start
  if current!=toast:return
  if age>=seconds:
   current.close();toast=notice_job=None;finish();return
  current.frame(min(1,(seconds-age)/.32),age/seconds)
  notice_job=root.after(20 if age<.7 or age>seconds-.4 else 90,tick)
 tick()
notify=banner
progress_toast=None
progress_hidden=False
progress_poll=None
progress_icon=None
def _progress_poll():
 global progress_poll
 progress_poll=None
 if progress_toast:
  progress_toast.poll_click()
  if progress_toast:progress_poll=root.after(50,_progress_poll)
def progress_hide():
 global progress_hidden,progress_toast
 progress_hidden=True
 if progress_toast:
  progress_toast.close();progress_toast=None
def progress(title,detail,pct):
 global progress_toast,progress_icon,progress_poll
 if progress_hidden or cfg.get("notify_enabled",True) is False:return
 try:
  if progress_icon is None:
   icon=R/'eclipse_icons/replay-red.png'
   progress_icon=Image.open(icon if icon.exists() else R/'eclipse_icons/gallery-red.png').convert('RGBA')
  im,hit=bubble.render_progress(title,detail,pct,progress_icon)
  im,x,y,_=notice_layout(im)
  if progress_toast and (progress_toast.x,progress_toast.y)!=(x,y):
   progress_toast.close();progress_toast=None
  if progress_toast:progress_toast.paint(im,hit)
  else:progress_toast=bubble.ProgressToast(im,x,cfg.get('capture',True),hit,progress_hide,y)
  if progress_poll is None:progress_poll=root.after(50,_progress_poll)
 except Exception as e:
  log('progress toast '+str(e))
def progress_close():
 global progress_hidden,progress_poll
 progress_hide()
 progress_hidden=False
 if progress_poll is not None:
  root.after_cancel(progress_poll);progress_poll=None
def finish():
 if visible or test or warm:return
 if ga.cliptrim.busy or toast:root.after(300,finish)
 else:root.quit()
def hide(*args,returning=False,**kwargs):
 global visible,full
 if not visible:return
 visible=False
 end_game_mode()
 full=False
 root.attributes('-alpha',0.0)
 root.withdraw()
 if shade.winfo_exists():shade.withdraw()
 if shared and not returning:
  target=owner_window()
  if target:u.PostMessageW(target,0x8000+105,os.getpid(),0)
 ga.stop();root.after(150,finish)
def back(*a):
 if page=='viewer':
  if getattr(stage,'confirming',False):stage.confirming.cancel()
  elif ga.close_editor:ga.close_editor()
  else:show('gallery',True)
 else:
  hide(returning=True)
  if not test and '--from-hud' in sys.argv:
   h=owner_window()
   if h:u.AllowSetForegroundWindow(int(sys.argv[sys.argv.index('--warm')+1])) if warm else None
   if h:u.PostMessageW(h,786,1,0)
 return 'break'
def overlay_hwnd(win):
 return u.GetAncestor(win.winfo_id(),2)
def sync_monitor():
 global mx,my,sw,sh
 if not shared:return
 pid=int(sys.argv[sys.argv.index('--warm')+1]);hw=0
 while True:
  hw=u.FindWindowExW(0,hw,'EclipseNativePanel','')
  if not hw:return
  who=ct.c_uint();u.GetWindowThreadProcessId(hw,ct.byref(who))
  if who.value!=pid or not u.IsWindowVisible(hw):continue
  r=(ct.c_long*4)()
  if not u.GetWindowRect(hw,r):return
  mx,my,sw,sh=r[0],r[1],r[2]-r[0],r[3]-r[1]
  shade.geometry(f'{sw}x{sh}+{mx}+{my}')
  return
passive_game=0
key_window=None
key_queue=[]
@bubble.SubclassProc
def library_event(hwnd,msg,wp,lp,ident,ref):
 if msg==786 and wp in (201,202,203):
  key_queue.append(wp)
  return 0
 return bubble.default_proc(hwnd,msg,wp,lp)
def dispatch_keys():
 if not passive_game:return
 while key_queue and passive_game:
  key=key_queue.pop(0)
  if u.GetForegroundWindow()==passive_game:
   if key==201:escape()
   elif key==202 and page=='viewer':ga.pause()
   elif key==203:fullscreen_key(None)
 if passive_game:root.after(30,dispatch_keys)
def game_mode():
 global passive_game,key_window
 foreground=u.GetForegroundWindow()
 cls=ct.create_unicode_buffer(80)
 u.GetClassNameW(foreground,cls,80)
 if shared and cls.value in ('LWJGL','LWJGL3','GLFW30'):
  r=(ct.c_long*4)()
  if u.GetWindowRect(foreground,r) and r[0]<=mx and r[1]<=my and r[2]>=mx+sw and r[3]>=my+sh:
   passive_game=foreground
 hwnd=overlay_hwnd(root)
 ex=u.GetWindowLongW(hwnd,-20)
 u.SetWindowLongW(hwnd,-20,ex|0x08000000 if passive_game else ex&~0x08000000)
 if passive_game:
  key_window=bubble.create(0,'STATIC','',0,0,0,0,0,-3,None,None,None)
  if key_window and bubble.subclass(key_window,library_event,2,0):
   for i,key in enumerate((27,32,70)):u.RegisterHotKey(key_window,201+i,0x4000,key)
   dispatch_keys()
def end_game_mode():
 global passive_game,key_window
 passive_game=0
 if key_window:
  for i in range(3):u.UnregisterHotKey(key_window,201+i)
  bubble.destroy(key_window);key_window=None
 key_queue.clear()
def keep_game_focus(win,show=True):
 if not show:return
 hwnd=overlay_hwnd(win)
 if passive_game:
  if win==root:u.SetWindowPos(hwnd,-1,0,0,0,0,0x53)
  return
 win.lift()
 if win==root:
  u.SetForegroundWindow(hwnd)
  root.focus_force()
def place_library(x,y,w,h):
 x+=mx;y+=my
 root.geometry(f'{w}x{h}+{x}+{y}')
 root.update_idletasks()
 hwnd=overlay_hwnd(root)
 u.SetWindowPos(hwnd,-1,int(x),int(y),int(w),int(h),0x0050)
def set_full(on):
 global full
 full=bool(on)
 if not visible:return
 if page=='viewer' and full:
  place_library(0,0,sw,sh)
  if stage:stage.place_configure(width=sw,height=sh)
 elif page=='viewer':
  place_library(max(0,(sw-1032)//2),max(0,(sh-729)//2),1032,729)
  if stage:stage.place_configure(width=1032,height=729)
 root.attributes('-topmost',True)
 keep_game_focus(root,True)
def show(pg='gallery',returning=False):
 global stage,page,visible
 if not visible:sync_monitor()
 old=stage
 if visible and not test and page!=pg:root.attributes('-alpha',0.0)
 ga.stop();page=pg
 w,h=(1190,700) if pg=='gallery' else (1032,729)
 if pg!='viewer':
  global full
  full=False
 if pg=='viewer' and full:
  w,h=sw,sh
 stage=t.Frame(root,bg=K,bd=0,highlightthickness=0)
 if pg=='gallery':ga.gallery()
 else:ga.viewer()
 if pg=='viewer' and full:
  root.geometry(f'{sw}x{sh}+{mx}+{my}')
 else:
  root.geometry(f'{w}x{h}+{mx+max(0,(sw-w)//2)}+{my+max(0,(sh-h)//2)}')
 stage.place(x=0,y=0,width=w,height=h)
 if old:old.destroy()
 if not visible:
  visible=True
  if not test:
   root.attributes("-alpha",0.0)
   root.update_idletasks()
   game_mode()
   wins=(root,) if shared else (shade,root)
   for win in wins:
    hwnd=overlay_hwnd(win)
    if not u.SetWindowDisplayAffinity(hwnd,0 if cfg.get('capture',True) else 17) and not cfg.get('capture',True):raise RuntimeError('Capture exclusion unavailable')
    keep_game_focus(win,False)
    win.deiconify()
    keep_game_focus(win,True)
   root.update_idletasks()
   def reveal():
    if not visible or stage!=ready:return
    root.update_idletasks()
    u.RedrawWindow(u.GetAncestor(root.winfo_id(),2),None,None,0x181)
    root.update_idletasks()
    if not shared:keep_game_focus(shade,True)
    keep_game_focus(root,True)
    root.attributes('-alpha',1.0)
   ready=stage
   root.after(16,reveal)
 elif not test:
  root.update_idletasks()
  u.RedrawWindow(u.GetAncestor(root.winfo_id(),2),None,None,0x181)
  root.update_idletasks()
  if not shared:keep_game_focus(shade,True)
  keep_game_focus(root,True)
  root.attributes('-alpha',1.0)
def escape(*a):
 if ga.dismiss_sort():return 'break'
 if full and page=='viewer':
  set_full(False)
  if getattr(ga,'layout_viewer',None):ga.layout_viewer()
  return 'break'
 return back()
root.bind_all('<Escape>',escape)
def fullscreen_key(event):
 if page=='viewer' and not ga.close_editor and not getattr(stage,'confirming',False) and ga.layout_viewer:
  set_full(not full);ga.layout_viewer()
 return 'break'
root.bind_all('<f>',fullscreen_key)
root.protocol('WM_DELETE_WINDOW',hide);shade.protocol('WM_DELETE_WINDOW',hide);shade.bind('<Button-1>',back)
ga.init(sys.modules[__name__])
def standby():
 pid=int(sys.argv[sys.argv.index('--warm')+1])
 k.OpenEventW.restype=k.OpenProcess.restype=ct.c_void_p
 event=ct.c_void_p(k.OpenEventW(0x100000,False,'Local\\EclipseOpen'+str(pid)))
 owner=ct.c_void_p(k.OpenProcess(0x100000,False,pid))
 if not event or not owner:raise RuntimeError('Gallery owner unavailable')
 k.CreateEventW.restype=ct.c_void_p
 saved=ct.c_void_p(k.CreateEventW(None,False,False,'Local\\EclipseSaved'+str(pid)))
 last_accent=[G]
 idle=0
 def wait():
  global G,warm,stage
  nonlocal idle
  if k.WaitForSingleObject(owner,0)!=258:
   warm=False
   if visible:hide()
   else:finish()
   return
  if passive_game and u.GetForegroundWindow() not in (0,passive_game):hide()
  if saved and k.WaitForSingleObject(saved,0)==0 and visible and page=='gallery':
   ga.replay_ready()
  if k.WaitForSingleObject(event,0)==0:
   if not visible:
    config=R.parent/'settings.json'
    if config.exists():cfg.update(json.loads(config.read_text(encoding='utf-8-sig')))
    ga.set_destination(cfg.get('dir',ga.D))
    palette.select(next((key for key,v in palette.colors.items() if v[0]==cfg.get('accent')),'eclipse'),False)
    G=ga.G=palette.accent
    if ga.G!=last_accent[0]:
     ga.artwork.cache_clear();ga.row_surface.cache_clear();ga.transport.cache_clear();last_accent[0]=ga.G
    ga.open_gallery()
   else:
    if not shared:keep_game_focus(shade,True)
    keep_game_focus(root,True)

  if visible or ga.cliptrim.busy or toast or ga.smooth.active():idle=0
  elif not idle:idle=time.monotonic()
  elif time.monotonic()-idle>3:
   idle=0
   if (R/'economy.flag').is_file():
    ga.previews.clear()
    if stage and stage.winfo_exists():stage.destroy();stage=None
    import gc
    gc.collect()
    idle=float("inf")
  root.after(120 if visible else 40,wait)
 # Build the index only once while hidden. Never decode video until requested.
 def prime():
  source=ga.D
  try:items=ga.snapshot()
  except Exception:return
  def accept():
   if not visible and not ga.loaded and ga.D==source:
    ga.allclips,ga.versions=items;ga.loaded=True
    ga.glyph("folder",24)
  root.after(0,accept)
 ga.threading.Thread(target=prime,daemon=True).start()
 wait()
def main():
 if warm:root.after(0,standby)
 elif not test:ga.open_gallery()
 if test:
  from verify import check
  check(sys.modules[__name__])
 else:root.mainloop()
if __name__=='__main__':
 import ctypes
 folder=str(R)
 original=main
 try:main()
 except Exception:
  log(traceback.format_exc());raise
 finally:
  end_game_mode()
  ga.stop()
  if ga.instance:ga.instance.release()
  root.destroy()



