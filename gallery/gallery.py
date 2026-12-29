import palette
import cliptrim,sys,smooth,videozoom
from locale_ui import L
close_editor=None
from engine import *
import tkinter as t,ctypes as ct,io,re,math,threading,queue,datetime as dt
from PIL import Image,ImageTk,ImageDraw,ImageOps
from functools import lru_cache
from collections import Counter,OrderedDict
previews=OrderedDict()
import imageio_ffmpeg
G=palette.accent;F='#f7f7f7';A='#babec4';K='#101010'
@lru_cache(maxsize=64)
def artwork(kind,n,tone):
 with Image.open(R/'eclipse_icons'/(kind+'-'+tone+'.png')) as im:
  return (palette.tint(im.convert('RGBA')) if tone=='red' else im.convert('RGBA')).resize((n,n),Image.Resampling.LANCZOS)
def glyph(kind,n=40,color=F):
 return artwork(kind,n,'red' if kind in ('gear','folder') or color==G else 'silver')
def arrow(c,up):
 c.arrowpic=ImageTk.PhotoImage(glyph('up' if up else 'down',25,G if up else F))
 c.itemconfigure('arrow',image=c.arrowpic)
names={'desktop':'Рабочий стол','explorer':'Рабочий стол','cs2':'Counter-Strike 2','counter-strike 2':'Counter-Strike 2','dota2':'Dota 2','javaw':'Minecraft','fl64':'FL Studio 2025','osu':'osu!','hogwartslegacy':'Hogwarts Legacy','discordcanary':'Discord','chrome':'Chrome','thorium':'Thorium'}
def foreground():
 u=ct.windll.user32;k=ct.windll.kernel32;pid=ct.c_ulong()
 u.GetWindowThreadProcessId(u.GetForegroundWindow(),ct.byref(pid))
 k.OpenProcess.restype=ct.c_void_p
 h=ct.c_void_p(k.OpenProcess(4096,False,pid.value))
 if not h:return 'Рабочий стол'
 try:
  buf=ct.create_unicode_buffer(2048);size=ct.c_ulong(2048)
  if k.QueryFullProcessImageNameW(h,0,buf,ct.byref(size)):
   s=Path(buf.value).stem
   if s.lower() not in ('pythonw','python','obs64'):return names.get(s.lower(),s)
 finally:k.CloseHandle(h)
 return 'Рабочий стол'
source='Рабочий стол';record_source=None
db=R/'clip-groups.json'
try:meta=json.loads(db.read_text(encoding='utf8'))
except Exception:meta={}
def remember(path,group,kind):
 try:write_meta(path,group,kind)
 except OSError as e:hud.log(str(e))
def write_meta(path,group,kind):
 meta[str(Path(path))]=[group,kind]
 q=db.with_suffix('.tmp');q.write_text(json.dumps(meta,ensure_ascii=False),encoding='utf8');q.replace(db)
def folder(group):
 safe=re.sub(r'[<>:"/\\|?*\x00-\x1f•]+',' ',group).strip(' .')[:65].rstrip(' .') or 'Рабочий стол'
 if Path(safe).is_reserved():safe='_'+safe
 target=D/safe
 if target.resolve().parent!=D.resolve() or target.is_junction() or target.is_symlink():raise OSError('Invalid directory')
 target.mkdir(exist_ok=True,parents=True)
 return target
def finish_clip(p,group,kind):
 if p.parent!=D or not p.name.startswith(('Replay_', 'Replay Replay_', 'Screenshot_')):return p,p.name
 m=re.search(r'(\d{4}-\d\d-\d\d_\d\d-\d\d-\d\d)',p.stem)
 date=dt.datetime.strptime(m[1],'%Y-%m-%d_%H-%M-%S') if m else dt.datetime.fromtimestamp(p.stat().st_mtime)
 safe=re.sub(r'[<>:"/\\|?*\x00-\x1f•]+',' ',group).strip(' .')[:65] or 'Рабочий стол'
 name=f'{safe} • {kind} • {date:%d.%m.%Y %H-%M-%S}'
 detail=f'{safe}   •   {date:%d.%m.%Y   %H:%M:%S}'
 for i in range(1,1000):
  target=folder(group)/(name+('' if i==1 else f' ({i})')+p.suffix)
  if target.exists():continue
  try:p.rename(target)
  except FileExistsError:continue
  return target,detail
 raise FileExistsError(name)
def entries(base):
 if base.is_symlink() or base.is_junction():return
 stack=[base]
 while stack:
  try:
   with os.scandir(stack.pop()) as items:
    for item in items:
     try:
      if item.is_dir(follow_symlinks=False):
       if not os.path.isjunction(item.path):stack.append(item.path)
      elif item.name.lower().endswith(('.mp4','.mkv','.mov','.webm','.png','.jpg','.jpeg')) and item.is_file(follow_symlinks=False) and not item.stat(follow_symlinks=False).st_file_attributes&0x400:
       yield item.path,item.stat()
     except OSError:continue
  except OSError:continue
def still_writing(path):
 # Exclude an OBS staging MP4 until its writer closes. Do not decode it
 # or let the gallery hold a file handle while OBS is finalizing the clip.
 user=ct.windll.kernel32
 user.CreateFileW.restype=ct.c_void_p
 handle=user.CreateFileW(str(path),0x80000000,5,None,3,128,None)
 if handle==ct.c_void_p(-1).value:return True
 user.CloseHandle(ct.c_void_p(handle))
 return False
def scan(stamps=None):
 out=[]
 prior={str(row[3]):row for row in allclips}
 previous=versions
 try:active=Path((R.parent/'active-recording.txt').read_text(encoding='utf8'))
 except (OSError,ValueError):active=None
 for base in (D,):
  for name,st in entries(base):
   if not st.st_size:continue
   old=prior.get(name)
   p=old[3] if old else Path(name)
   if p==active:continue
   if p.parent==D and p.name.startswith('Eclipse Replay ') and (time.time()-st.st_mtime<3 or still_writing(p)):continue
   stamp_key=(st.st_mtime_ns,st.st_ctime_ns,st.st_size,tuple(meta.get(name,())))
   if stamps is not None:stamps[name]=stamp_key
   if old and previous.get(name)==stamp_key:
    out.append(old);continue
   m=re.search(r'(\d{4})[.-](\d\d)[.-](\d\d)(?: - |_| )(\d\d)[.:-](\d\d)[.:-](\d\d)',p.stem)
   date=dt.datetime.fromtimestamp(st.st_mtime)
   if m:
    try:date=dt.datetime(*map(int,m.groups()))
    except ValueError:pass
   group=p.parent.name if p.parent!=base else 'Рабочий стол'
   if p.parent!=base:group=p.relative_to(base).parts[0]
   if base!=D and m and (p.parent==base or re.fullmatch(r'\d{4}[-.]\d\d',group) or group.upper()=='PLAYABLE'):
    group=p.stem[:m.start()].strip() or 'Рабочий стол'
   group=names.get(group.lower(),group)
   kind='Снимок' if p.suffix.lower() in ('.png','.jpg','.jpeg') else 'Повтор' if '.dvr' in p.name.lower() or p.name.lower().startswith(('replay ','eclipse replay ')) else 'Запись'
   label=re.fullmatch(r'(.+?) • (Повтор|Запись|Снимок) • (\d\d\.\d\d\.\d{4} \d\d-\d\d-\d\d)(?:\.\d{1,6})?(?: \(\d+\))?(?: • (?:Blur|Обрезка|Telegram|YouTube) .*)?',p.stem)
   if label:
    group,kind=label[1],label[2]
    try:date=dt.datetime.strptime(label[3],'%d.%m.%Y %H-%M-%S')
    except ValueError:pass
   saved=meta.get(str(p))
   if isinstance(saved,list) and len(saved)==2 and all(isinstance(t,str) for t in saved):group,kind=saved
   if any(tag in p.stem for tag in (' • Blur ',' • Обрезка ',' • Telegram HD',' • YouTube 4K')):date=dt.datetime.fromtimestamp(st.st_mtime)
   out.append((date,group,kind,p,st.st_size))
 return sorted(out,reverse=True)
def stamp(d):
 return f"{d.day} {'янв фев мар апр май июн июл авг сен окт ноя дек'.split()[d.month-1]} {d.year}    •    {d:%H:%M:%S}"
def clock(n):
 n=max(0,int(n));return (f'{n//3600}:' if n>=3600 else '')+f'{n//60%60:02}:{n%60:02}'
@lru_cache(maxsize=8)
def thumbnail(p,size,version=None):
 if p.suffix.lower() in ('.png','.jpg','.jpeg'):
  with Image.open(p) as im:
   im.thumbnail((580,326))
   return ImageOps.fit(im.convert('RGB'),(290,163)),''
 for seek in ('0.6','0'):
  a=subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(),'-hide_banner','-nostdin','-threads','2','-ss',seek,'-i',str(p),'-an','-filter_threads','1','-frames:v','1','-vf','scale=290:163:force_original_aspect_ratio=increase,crop=290:163','-f','image2pipe','-vcodec','mjpeg','-'],capture_output=True,timeout=8,creationflags=0x08004000)
  if a.stdout:
   m=re.search(rb'Duration: (\d+):(\d+):(\d+)',a.stderr)
   dur=clock(sum(int(x)*y for x,y in zip(m.groups(),[3600,60,1]))) if m else ''
   return Image.open(io.BytesIO(a.stdout)).convert('RGB'),dur
 return None,''
jobs=queue.LifoQueue();results=queue.Queue();gen=0
wanted=set()
def worker():
 while True:
  seq,i,p,size,version=jobs.get()
  if seq!=gen or (seq,i) not in wanted:continue
  try:result=thumbnail(p,size,version)
  except Exception:result=(None,'')
  if seq==gen and (seq,i) in wanted:results.put((seq,i,*result))
  del result
threading.Thread(target=worker,daemon=True).start()
allclips=[];group='Все';kind='Все';offset=0;side=0;selected=None;player=None;instance=None
layout_viewer=None
region_transport=None
def stop():
 if getattr(rail,'job',None) and rail.winfo_exists():rail.after_cancel(rail.job);rail.job=None
 dismiss_sort()
 global layout_viewer,region_transport
 region_transport=None
 layout_viewer=None
 global gen,player,grid,wanted,toggle_video,close_editor
 close_editor=None
 toggle_video=None
 gen+=1;grid=None;wanted=set()
 for q in (jobs,results):
  while True:
   try:q.get_nowait()
   except queue.Empty:break
 if player:
  p=player;player=None;p.stop();p.release()
def reveal(p):
 if not p.is_file():return missing()
 hud.hide()
 shell=ct.windll.shell32
 pidl=ct.c_void_p()
 result=shell.SHParseDisplayName(str(p),None,ct.byref(pidl),0,None)
 try:
  if result==0:result=shell.SHOpenFolderAndSelectItems(pidl,0,None,0)
 finally:
  if pidl:ct.windll.ole32.CoTaskMemFree(pidl)
 if result!=0:subprocess.Popen('explorer.exe /select,"'+str(p)+'"')
 return result
def init(h):
 global hud,root
 hud=h;root=h.root
 root.bind('<Button-1>',lambda e:dismiss_sort() if sort_popup is not None and e.widget!=sort_button else None,add='+')
 root.bind_all('<MouseWheel>',wheel)
 for key,step in [('Prior',-2),('Next',2),('Up',-1),('Down',1),('Home',-100000),('End',100000)]:
  root.bind_all('<'+key+'>',lambda e,n=step:grid.go(grid.target+n*ROW) if grid and hud.visible and hud.page=='gallery' else None)
 root.bind_all('<space>',lambda e:pause() if hud.visible and hud.page=='viewer' else None)
grid=None
ROW=248
HEIGHT=483
wanted=set()
rail=None
def rail_scroll(delta,absolute=False):
 global side
 r=rail
 if not r or not r.winfo_exists() or not r.limit:return
 if absolute:
  if r.job:r.after_cancel(r.job);r.job=None
  r.goal=max(0,min(r.limit,delta))
 else:
  base=side if delta*(r.goal-side)<0 else r.goal
  r.goal=max(0,min(r.limit,base+delta))
 def move():
  global side
  r.job=None
  if r is not rail or not grid or hud.page!='gallery':return
  gap=r.goal-side
  side=round(r.goal) if absolute or abs(gap)<2 else side+round(gap*.29)
  r.strip.place_configure(y=-side)
  top=round(side/r.limit*(435-r.thumb))
  r.bar.coords('handle',5,top+2,5,top+r.thumb-2)
  if round(r.goal)!=side:r.job=r.after(12,move)
 if not r.job:move()
def wheel(e):
 global side
 if not hud.visible or hud.page!='gallery' or not grid or not e.delta:return
 x=e.x_root-hud.stage.winfo_rootx();y=e.y_root-hud.stage.winfo_rooty()
 if not (0<=x<1190 and 0<=y<700):return
 if x<245:
  if len(groups)<=8:return
  rail_scroll(-e.delta*55/120)
 else:
  step=-e.delta*ROW/180
  base=offset if (grid.target-offset)*step<0 else grid.target
  grid.go(base+step)
 dismiss_sort()
 return 'break'
@lru_cache(maxsize=10)
def row_surface(selected,step):
 im=Image.new('RGB',(218,44),K)
 d=ImageDraw.Draw(im)
 for x in range(218):
  fade=(1-x/218)**1.5
  color=tuple(round(16+(t*fade if selected else 0)+step*(1 if selected else 2.5)*min(1,x/26,(217-x)/62)) for t in (round(x*.13) for x in palette.rgb))
  d.line((x,0,x,43),fill=color)
 if selected:
  dot=Image.new('RGB',(40,40),im.getpixel((13,22)))
  ImageDraw.Draw(dot).ellipse((5,5,34,34),fill=palette.accent)
  im.paste(dot.resize((8,8),Image.Resampling.LANCZOS),(10,18))
 return ImageTk.PhotoImage(im)
def row_hover(c,hot):
 c.rev+=1
 rev=c.rev
 target=4 if hot else 0
 def tick():
  if rev!=c.rev or not c.winfo_exists():return
  if c.level==target:return
  c.level+=1 if hot else -1
  c.itemconfigure('surface',image=row_surface(c.selected,c.level))
  if not c.selected:
   c.itemconfigure('label',fill=('#cbc8cc','#d6d3d7','#e3e1e4','#eeedef','#ffffff')[c.level])
  if c.level!=target:c.after(18,tick)
 tick()
def sidebar():
 import tkinter.font as tkfont
 if getattr(rail,'job',None):rail.after_cancel(rail.job)
 for c in rail.winfo_children():c.destroy()
 font=tkfont.Font(family='Segoe UI',size=-15,weight='bold')
 r=rail
 r.job=None;r.goal=side;r.limit=max(0,len(groups)-8)*55
 viewport=t.Frame(r,bg=K)
 viewport.place(x=0,y=55,width=218,height=435)
 r.strip=t.Frame(viewport,bg=K)
 r.strip.place(x=0,y=-side,width=218,height=max(435,len(groups)*55))
 r.rows=[]
 if r.limit:
  b=r.bar=t.Canvas(r,highlightthickness=0,bd=0,bg=K,cursor='hand2')
  b.place(x=218,y=55,width=10,height=435)
  r.thumb=max(40,round(435*435/(435+r.limit)))
  top=round(side/r.limit*(435-r.thumb))
  b.create_line(5,top+2,5,top+r.thumb-2,width=4,capstyle='round',fill='#66646b',tags='handle')
  b.bind('<Enter>',lambda e:b.itemconfigure('handle',fill=G))
  b.bind('<Leave>',lambda e:b.itemconfigure('handle',fill='#66646b'))
  def drag(e):rail_scroll((e.y-r.grip)*r.limit/(435-r.thumb),True)
  def grab(e):
   y=b.coords('handle')[1]-2
   r.grip=e.y-y if y<=e.y<=y+r.thumb else r.thumb/2
   drag(e)
  b.bind('<Button-1>',grab);b.bind('<B1-Motion>',drag)
 for i,g in enumerate(['Все']+list(groups)):
  on=g==group
  c=t.Canvas(r.strip if i else r,bg=K,highlightthickness=0,bd=0,cursor='hand2')
  c.category=g;c.selected=on;c.rev=c.level=0
  r.rows.append(c)
  c.place(x=0,y=max(0,i-1)*55,width=218,height=44)
  c.create_image(0,0,anchor='nw',image=row_surface(on,0),tags='surface')
  count=str(len(allclips) if i==0 else groups[g])
  title=g
  limit=204-26-12-font.measure(count)
  if font.measure(title)>limit:
   while title and font.measure(title+'…')>limit:title=title[:-1]
   title+='…'
  c.create_text(26,22,text=title,anchor='w',font=('Segoe UI',-15,'bold'),fill=F if on else '#cbc8cc',tags='label')
  c.create_text(204,22,text=count,anchor='e',font=('Segoe UI',-14,'bold'),fill='#ffffff')
  c.bind('<Button-1>',lambda e,v=g:change(g=v) if v!=group else None)
  c.bind('<Enter>',lambda e:row_hover(e.widget,True))
  c.bind('<Leave>',lambda e:row_hover(e.widget,False))
class Grid:
 def __init__(self):
  self.seq=gen;self.busy=False;self.timer=None;self.poller=None
  self.photos={};self.cards={};self.pending=set();self.hover=None;self.down=None
  self.limit=max(0,(math.ceil(len(filtered)/3)-2)*ROW)
  self.target=min(self.limit,offset)
  self.c=c=t.Canvas(hud.stage,bg=K,highlightthickness=0,bd=0,yscrollincrement=1,scrollregion=(0,0,908,self.limit+HEIGHT))
  c.place(x=256,y=140,width=908,height=HEIGHT)
  self.bar=b=t.Canvas(hud.stage,bg=K,highlightthickness=0,cursor='hand2')
  b.place(x=1167,y=140,width=19,height=HEIGHT)
  b.create_rectangle(8,0,11,HEIGHT,fill='#303030',width=0)
  self.thumb=b.create_rectangle(6,0,13,48,fill=G,width=0)
  self.length=max(35,HEIGHT**2/(HEIGHT+self.limit))
  import locale_ui
  self.counter=t.Frame(hud.stage,bg=hud.K)
  self.counter.place(x=256,y=661,anchor='w')
  def part(text='',number=False):
   label=t.Label(self.counter,text=text,bg=hud.K,fg='#ffffff' if number else '#a5a5aa',font=('Segoe UI',-16,'bold') if number else ('Segoe UI',-14),padx=0)
   label.pack(side='left',padx=(0,6))
   return label
  en=locale_ui.english()
  self.first=part(number=True);self.link=part('to' if en else 'по')
  self.span=part(number=True)
  self.of=part('of' if en else 'из');self.total=part(number=True)
  self.bounds=None
  self.arrows=[]
  for j,step in enumerate((-1,1)):
   a=hud.btn(1060+56*j,638,50,46,'',lambda n=step:self.go(self.target+n*2*ROW),img=glyph('up' if j==0 else 'down',22))
   self.arrows.append(a)

  c.bind('<Motion>',lambda e:self.point(e.x,e.y))
  c.bind('<Leave>',lambda e:self.point(-1,-1))
  c.bind('<ButtonPress-1>',self.press)
  c.bind('<ButtonRelease-1>',self.release)
  b.bind('<Button-1>',self.grab);b.bind('<B1-Motion>',self.drag)
  self.reset()
 def reset(self):
  global gen
  gen+=1;self.seq=gen
  for job in (self.timer,self.poller,getattr(self,'motion',None)):
   if job:root.after_cancel(job)
  self.timer=self.poller=self.motion=self.hover=self.down=self.bounds=None
  self.busy=False
  self.c.delete('all');self.cards.clear();self.photos.clear();self.pending.clear()
  self.limit=max(0,(math.ceil(len(filtered)/3)-2)*ROW)
  self.target=min(self.limit,offset);self.length=max(35,HEIGHT**2/(HEIGHT+self.limit))
  self.c.configure(scrollregion=(0,0,908,self.limit+HEIGHT))
  n=len(filtered)
  self.first.configure(text='')
  self.link.configure(text=('to' if hud.loc.english() else 'по') if n>1 else '')
  self.of.configure(text=('of' if hud.loc.english() else 'из') if n else '')
  self.total.configure(text=str(n) if n else '')
  if not n:self.c.create_text(454,220,text='Здесь пока нет файлов' if loaded else 'Загрузка…',fill=A,font=('Segoe UI',-20))
  self.paint(self.target)
 def grab(self,e):
  top=self.bar.coords(self.thumb)[1]
  self.dy=e.y-top if top<=e.y<=top+self.length else self.length/2
  self.drag(e)
 def drag(self,e):
  if self.limit:self.go((e.y-self.dy)*self.limit/(HEIGHT-self.length),True)
 def hit(self,x,y):
  if x<0 or y<0 or x>=908 or y>=HEIGHT:return None
  yy=int(self.c.canvasy(y));i=yy//ROW*3+x//307
  return i if x%307<294 and yy%ROW<235 and i in self.cards else None
 def point(self,x,y):
  i=self.hit(x,y)
  if self.hover==i:return
  if self.hover in self.cards:self.c.itemconfigure(self.cards[self.hover][0],outline='#2b2c2e')
  self.hover=i
  if i!=None:self.c.itemconfigure(self.cards[i][0],outline=G)
  self.c.configure(cursor='hand2' if i!=None else '')
 def press(self,e):
  self.target=offset;self.down=self.hit(e.x,e.y)
 def release(self,e):
  i=self.hit(e.x,e.y)
  if i!=None and i==self.down and gen==self.seq:view(filtered[i])
  self.down=None
 def go(self,pos,instant=False):
  if self.seq!=gen:return
  self.down=None;self.target=round(min(self.limit,max(0,pos)))
  if instant:
   if self.motion:root.after_cancel(self.motion)
   self.motion=None;self.busy=False;self.paint(self.target)
  elif not self.busy:self.tick()
 def tick(self):
  if gen!=self.seq:return
  gap=self.target-offset
  now=time.perf_counter()
  dt=min(.05,max(.008,now-self.last_tick)) if self.busy else .012
  self.last_tick=now
  self.paint(self.target if abs(gap)<=3 else offset+round(gap*(1-math.exp(-dt/.041))))
  self.busy=offset!=self.target
  if self.busy:self.motion=root.after(11,self.tick)
 def paint(self,pos):
  global offset,wanted
  offset=pos
  c=self.c;lo=pos//ROW*3;hi=min(len(filtered),((pos+HEIGHT-1)//ROW+1)*3)
  visible=set(range(lo,hi));wanted={(self.seq,i) for i in visible}
  self.pending.intersection_update(visible)
  for i in set(self.cards)-visible:
   c.delete('clip'+str(i));self.cards.pop(i);self.photos.pop(i,None)
   if self.hover==i:self.hover=None
  for i in sorted(visible-set(self.cards)):
   d,g,k,p,size=filtered[i];x=i%3*307;y=i//3*ROW;tag='clip'+str(i)
   box=c.create_rectangle(x+1,y+1,x+293,y+234,outline='#2b2c2e',width=2,fill='#191a1c',tags=tag)
   c.create_rectangle(x+2,y+2,x+292,y+165,fill='#141516',width=0,tags=tag)
   blank=c.create_text(x+147,y+82,text='▶' if k!='Снимок' else '▧',fill='#7c8084',font=('Segoe UI Symbol',-25),tags=tag)
   pic=c.create_image(x+2,y+2,anchor='nw',tags=tag)
   c.create_rectangle(x+12,y+12,x+100,y+38,fill='#101010',width=0,tags=tag)
   c.create_text(x+56,y+25,text=k.upper(),font=('Segoe UI',-13,'bold'),fill=G if k=='Повтор' else F,tags=tag)
   c.create_text(x+15,y+185,text=g[:24]+('…' if len(g)>24 else ''),anchor='w',fill=F,font=('Segoe UI',-17,'bold'),tags=tag)
   c.create_text(x+15,y+213,text=stamp(d),anchor='w',fill='#ffffff',font=('Segoe UI',-15,'bold'),tags=tag)
   self.cards[i]=(box,pic,blank)
   key=(p,versions.get(str(p)))
   if key in previews:
    previews.move_to_end(key);self.display(i,*previews[key])
  c.yview_moveto(pos/(self.limit+HEIGHT))
  top=(HEIGHT-self.length)*pos/max(1,self.limit)
  self.bar.coords(self.thumb,6,top,13,top+self.length)
  if self.bounds!=(lo,hi):
   self.bounds=(lo,hi)
   if len(filtered)>1:self.first.configure(text=str(lo+1))
   self.span.configure(text=str(hi) if hi else '')
  for b,ok in zip(self.arrows,(pos>0,pos<self.limit)):
   b.config(state='normal' if ok else 'disabled')
  self.point(c.winfo_pointerx()-c.winfo_rootx(),c.winfo_pointery()-c.winfo_rooty())
  if self.timer:root.after_cancel(self.timer)
  if set(self.cards)-set(self.photos):self.timer=root.after(35 if self.busy or self.target!=pos else 4,self.request)
 def request(self):
  self.timer=None
  if self.seq!=gen:return
  for i in sorted(set(self.cards)-self.pending-set(self.photos),reverse=True):
   a=filtered[i];self.pending.add(i);jobs.put((self.seq,i,a[3],a[4],versions.get(str(a[3]))))
  if not self.poller:self.poll()
 def poll(self):
  self.poller=None
  if self.seq!=gen:return
  while not results.empty():
   seq,i,im,dur=results.get()
   if seq!=self.seq or i not in self.cards or i in self.photos:continue
   self.pending.discard(i);self.photos[i]=None
   if im:
    p=filtered[i][3];key=(p,versions.get(str(p)))
    previews[key]=(ImageTk.PhotoImage(im),dur)
    if len(previews)>(12 if (R/'economy.flag').is_file() else 48):previews.popitem(last=False)
    self.display(i,*previews[key])
  if self.pending:self.poller=root.after(16,self.poll)
 def display(self,i,image,dur):
    self.photos[i]=image
    self.c.itemconfigure(self.cards[i][1],image=self.photos[i])
    self.c.itemconfigure(self.cards[i][2],state='hidden')
    if dur:
     x=i%3*307;y=i//3*ROW;tag='clip'+str(i)
     self.c.create_rectangle(x+216,y+130,x+284,y+156,fill='#090909',width=0,tags=tag)
     self.c.create_text(x+250,y+143,text=dur,font=('Segoe UI',-14,'bold'),fill=F,tags=tag)
def change(g=None,k=None):
 global group,kind,offset
 if grid and hud.page=='gallery' and (g is None or group==g) and (k is None or kind==k):return
 if g!=None:group=g
 if k!=None:kind=k
 offset=0
 if grid and hud.page=='gallery':refresh()
 else:hud.show('gallery')
import locale_ui,tempfile
sort_path=R.parent/'gallery-sort.txt'
sort_popup=sort_button=None
try:sort_mode=range(4)[int(sort_path.read_text('ascii'))] if '--check' not in sys.argv else 0
except (ValueError,OSError,IndexError):sort_mode=0
def ordered(rows):
 return sorted(rows,key=lambda a:a[0 if sort_mode<2 else 4],reverse=sort_mode in (0,2))
def sort_labels():
 return ('Newest first','Oldest first','Largest first','Smallest first') if locale_ui.english() else ('Сначала новые','Сначала старые','Сначала крупные','Сначала мелкие')
def dismiss_sort():
 global sort_popup
 if sort_popup is None:return False
 sort_popup.destroy();sort_popup=None
 return True
def choose_sort(i):
 global sort_mode,offset
 dismiss_sort()
 if i==sort_mode:return
 sort_mode=i;offset=0
 sort_button.itemconfigure('label',text=sort_labels()[i])
 refresh()
 if not hud.test:
  try:
   with tempfile.NamedTemporaryFile(dir=sort_path.parent,delete=False) as f:f.write(str(i).encode())
   os.replace(f.name,sort_path)
  except OSError:pass
def toggle_sort(*a):
 global sort_popup
 if dismiss_sort():return
 sort_popup=t.Frame(hud.stage,bg='#38373b')
 sort_popup.place(x=994,y=130,width=180,height=154)
 for i,label in enumerate(sort_labels()):
  bg='#252429' if i==sort_mode else '#151517'
  b=t.Label(sort_popup,text=label,anchor='w',padx=12,bg=bg,fg=G if i==sort_mode else F,font=('Segoe UI',-15),cursor='hand2')
  b.place(x=1,y=1+i*38,width=178,height=38)
  b.bind('<Enter>',lambda e:e.widget.configure(bg='#303034'))
  b.bind('<Leave>',lambda e,c=bg:e.widget.configure(bg=c))
  b.bind('<Button-1>',lambda e,n=i:choose_sort(n))
def sort_control():
 global sort_button
 c=sort_button=t.Canvas(hud.stage,bg='#202023',highlightthickness=0,bd=0,cursor='hand2')
 c.place(x=994,y=88,width=180,height=38)
 c.create_text(11,19,text=sort_labels()[sort_mode],anchor='w',font=('Segoe UI',-15),fill=F,tags='label')
 c.create_line(154,17,159,22,164,17,width=2,fill=A)
 c.bind('<Button-1>',toggle_sort)
 c.bind('<Enter>',lambda e:c.configure(bg='#303034'))
 c.bind('<Leave>',lambda e:c.configure(bg='#202023'))

def refresh():
 global filtered
 filtered=ordered([a for a in allclips if (group=='Все' or a[1]==group) and (kind=='Все' or a[2]==kind)])
 heading.configure(text=('Все приложения' if group=='Все' else group)+f'   /   {len(filtered)}')
 for key,c in tabs.items():
  c.faces[0]=c.active if key==kind else c.idle
  c.itemconfigure('bg',image=c.faces[0]);c.itemconfigure('caption',fill=G if key==kind else A)
 for c in rail.rows:
  on=c.category==group
  if c.selected!=on:
   c.rev+=1;c.selected=on;c.level=0
   c.itemconfigure('surface',image=row_surface(on,0))
   c.itemconfigure('label',fill=F if on else '#cbc8cc')
 grid.reset()
def set_destination(directory):
 global D,allclips,versions,group,side,offset,loaded,selected
 directory=Path(directory)
 if directory==D:return
 D=directory
 allclips=[];versions={};group='Все';side=offset=0;loaded=False;selected=None
 previews.clear()

def open_gallery():
 global side
 side=0;change('Все','Все')
versions={}
def snapshot():
 stamps={}
 return scan(stamps),stamps
loaded=False
def replay_ready():
 if not grid:return
 if getattr(grid,'scanning',False):
  grid.rescan=True
  return
 job=getattr(grid,'watch_job',None)
 if job:root.after_cancel(job)
 watch(grid)
def watch(seq):
 if seq is not grid or not grid or getattr(seq,'scanning',False):return
 seq.scanning=True
 seq.watch_job=None
 def later(delay):
  seq.scanning=False
  if getattr(seq,'rescan',False):
   delay=1;seq.rescan=False
  seq.watch_job=root.after(delay,lambda:watch(seq))
 result=queue.Queue()
 def read():
  try:result.put(snapshot())
  except Exception as exc:result.put(str(exc))
 def check():
  global allclips,versions,groups,group,side,offset,loaded
  if seq is not grid or not grid:return
  try:value=result.get_nowait()
  except queue.Empty:
   root.after(32,check);return
  if isinstance(value,str):hud.log(value)
  elif not loaded or value!=(allclips,versions):
   if grid.busy or grid.down is not None:
    later(300);return
   loaded=True
   allclips,versions=value
   groups=Counter(a[1] for a in allclips)
   if group!='Все' and group not in groups:group='Все';side=offset=0
   side=min(side,max(0,len(groups)-8)*55)
   sidebar();refresh()
  later(1500)
 threading.Thread(target=read,daemon=True).start()
 root.after(32,check)
def open_folder():
 try:os.startfile(D)
 except OSError:return hud.notify('Папка недоступна')
 hud.hide()
def missing():
 if hud.page=='viewer':hud.back()
 else:hud.show('gallery',True)
 hud.notify('Файл перемещён или удалён')
def trim_status():
 stage=hud.stage
 badge=getattr(stage,'trim_badge',None)
 if badge is None or not badge.winfo_exists():return
 active=cliptrim.source is not None
 for b in getattr(stage,'trim_controls',()):
  b.config(state='disabled' if active else 'normal',cursor='arrow' if active else 'hand2')
 badge.delete('all')
 if not active:return
 pct=cliptrim.percent
 title='Trimming' if hud.loc.english() else 'Обрезка'
 badge.create_text(4,12,text=title,anchor='w',fill=F,font=('Segoe UI',-14,'bold'))
 badge.create_text(152,12,text=f'{pct}%',anchor='e',fill=G,font=('Segoe UI',-14,'bold'))
 badge.create_rectangle(4,27,152,30,width=0,fill='#37343a')
 badge.create_rectangle(4,27,4+148*pct/100,30,width=0,fill=G)
def trim_indicator(x,y,*controls):
 stage=hud.stage
 stage.trim_controls=controls
 stage.trim_badge=t.Canvas(stage,bd=0,highlightthickness=0,bg=hud.K)
 stage.trim_badge.place(x=x,y=y,width=156,height=34)
 trim_status()
def gallery():
 global filtered,offset,groups,grid,rail,allclips,versions,group,side,selected,tabs,heading
 tabs={}
 selected=None

 h=hud
 h.btn(18,16,50,45,'‹',h.back,23)
 h.textline(88,19,'Галерея',26,F,True)
 trim_indicator(718,22)
 h.btn(1120,15,50,45,'×',h.hide,21)
 h.btn(905,17,195,43,'  '+('Open folder' if hud.loc.english() else 'Открыть папку'),open_folder,11,F,glyph('folder',24))
 for j,k in enumerate(['Все','Повтор','Запись']):
  c=t.Canvas(h.stage,bd=0,highlightthickness=0,bg=h.K,cursor='hand2')
  c.place(x=256+145*j,y=17,width=137,height=45)
  def surface(fill):
   im=Image.new('RGB',(548,180),h.K)
   ImageDraw.Draw(im).rounded_rectangle((0,0,547,179),21,fill)
   return ImageTk.PhotoImage(im.resize((137,45),Image.Resampling.LANCZOS))
  tabs[k]=c;c.active=surface('#212022');c.idle=surface('#101010')
  c.faces=[c.active if kind==k else c.idle,surface('#29272a')]
  c.create_image(0,0,anchor='nw',image=c.faces[0],tags='bg')
  c.create_text(68,22,tags='caption',text=['Все файлы','Повторы','Записи'][j],fill=G if kind==k else A,font=('Segoe UI',-16,'bold'))
  for event,n in [('<Enter>',1),('<Leave>',0)]:c.bind(event,lambda e,n=n:e.widget.itemconfig('bg',image=e.widget.faces[n]))
  c.bind('<Button-1>',lambda e,v=k:change(k=v))
 t.Frame(hud.stage,bg='#303030').place(x=0,y=78,width=1190,height=1)
 h.textline(26,104,'ИГРЫ И ПРИЛОЖЕНИЯ',13,A,True)
 groups=Counter(a[1] for a in allclips)
 if group!="Все" and group not in groups:group="Все";side=offset=0
 side=min(side,max(0,len(groups)-8)*55)
 rail=t.Frame(hud.stage,bg=K);rail.place(x=18,y=141,width=228,height=490)
 sidebar()
 filtered=ordered([a for a in allclips if (group=='Все' or a[1]==group) and (kind=='Все' or a[2]==kind)])
 heading=h.textline(258,94,('Все приложения' if group=='Все' else group)+f'   /   {len(filtered)}',19,F,True)
 sort_control()
 grid=Grid()
 root.after(1,lambda seq=grid:watch(seq))
def view(clip):
 global selected
 if not clip[3].is_file():return missing()
 selected=clip;hud.show('viewer')
toggle_video=None
def pause():
 if toggle_video:toggle_video()
 return 'break'
@lru_cache(maxsize=3)
def playback_icon(mode):
 im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im)
 if mode=='pause':
  for x in (18,56):d.rounded_rectangle((x,12,x+20,83),5,fill=G)
 elif mode=='play':
  d.polygon([(23,9),(84,48),(23,87)],fill=G)
 else:
  d.arc((12,12,84,84),-135,142,fill=G,width=12)
  d.polygon([(6,55),(36,55),(6,85)],fill=G)
 return ImageTk.PhotoImage(im.resize((22,22),Image.Resampling.LANCZOS))
@lru_cache(maxsize=12)
def transport(mode,hot=False):
 k=4;im=Image.new('RGB',(192,192),'#101012')
 d=ImageDraw.Draw(im)
 big=mode in ('play','pause')
 d.ellipse((4,4,187,187) if big else (24,24,167,167),fill=(palette.hover if hot else G) if big else (palette.soft if hot else '#211f23'),outline=None if big else ('#a24057' if hot else '#39353a'),width=4)
 if mode=='play':d.polygon([(76,56),(76,136),(136,96)],fill='#240912')
 elif mode=='pause':
  for x in [68,104]:d.rounded_rectangle((x,60,x+19,131),radius=5,fill='#240912')
 else:
  j=-1 if mode=='minus' else 1
  d.line([(96-j*12,74),(96+j*10,96),(96-j*12,118)],fill=F,width=8,joint='curve')
 return ImageTk.PhotoImage(im.resize((48,48),Image.Resampling.LANCZOS))

@lru_cache(maxsize=24)
def slider_art(kind,color):
 # Draw once at 8x. Transparent margins keep the antialiased edge intact.
 w,h={'dot':(14,14),'grip':(14,36),'pointer':(14,12)}[kind]
 im=Image.new('RGBA',(w*8,h*8))
 d=ImageDraw.Draw(im)
 if kind=='dot':
  d.ellipse((9,9,102,102),fill=color)
 elif kind=='grip':
  d.rounded_rectangle((8,8,103,279),radius=37,fill=color)
  d.rounded_rectangle((48,96,63,191),radius=8,fill='#19191c')
 else:
  d.rounded_rectangle((16,8,95,47),radius=12,fill=color)
  d.polygon([(16,36),(95,36),(56,85)],fill=color)
 return ImageTk.PhotoImage(im.resize((w,h),Image.Resampling.LANCZOS))

@lru_cache(maxsize=24)
def volume_art(level,color):
 im=Image.new('RGBA',(104,104));d=ImageDraw.Draw(im)
 d.polygon([(9,39),(26,39),(50,19),(50,85),(26,65),(9,65)],fill=color)
 if level:
  for radius in ([25,41] if level==2 else [25]):
   d.arc((48-radius,52-radius,48+radius,52+radius),-52,52,fill=color,width=7)
 else:
  d.line((63,39,89,65),fill=color,width=7);d.line((63,65,89,39),fill=color,width=7)
 return ImageTk.PhotoImage(im.resize((26,26),Image.Resampling.LANCZOS))
volume_file=R/'playback-level.json'
def read_volume():
 try:
  data=json.loads(volume_file.read_text('utf8'))
  level,previous=data['level'],data['previous']
  if type(level)==int and type(previous)==int and 0<=level<=200 and 1<=previous<=200:
   return level,level or previous
 except (OSError,ValueError,TypeError,KeyError):pass
 return 100,100
def volume_widget(stage):
 level,previous=read_volume()
 def save():
  try:
   tmp=volume_file.with_suffix('.tmp')
   tmp.write_text(json.dumps(dict(level=level,previous=previous)),encoding='utf8')
   tmp.replace(volume_file)
  except OSError as err:hud.log('Volume: '+str(err))
 def release(e):
  if c.sliding:save()
  c.sliding=False
 c=t.Canvas(stage,name='volume',width=172,height=51,bg=hud.K,highlightthickness=0,bd=0,cursor='hand2')
 c.place(x=360,y=656,width=172,height=51)
 icon=c.create_image(17,25)
 c.create_line(41,25,123,25,fill='#454449',width=4,capstyle='round')
 fill=c.create_line(41,25,41,25,fill=G,width=4,capstyle='round')
 c.dot=slider_art('dot','#ffffff')
 knob=c.create_image(41,25,image=c.dot)
 value=c.create_text(171,25,text='',font=('Segoe UI',-13,'bold'),anchor='e',fill=F)
 def apply():
  if not player:return
  # libVLC uses cubic volume. Keep maximum amplification near +6 dB.
  gain=round(100*(level/100)**(1/3)) if level>100 else level
  player.audio_set_volume(gain)
  if player.audio_get_mute() and level:player.audio_set_mute(False)
 def paint(hot=False):
  if getattr(c,'painted',None)==(level,hot):return
  c.painted=(level,hot)
  c.level=level
  c.itemconfigure(icon,image=volume_art(0 if not level else 1 if level<50 else 2,G if hot or not level else F))
  x=41+.41*level
  c.coords(fill,41,25,x,25);c.coords(knob,x,25);c.itemconfigure(value,text=f'{level}%')
 def update(n):
  nonlocal level,previous
  level=max(0,min(200,round(n)))
  if level:previous=level
  apply();paint()
 def press(e):
  c.sliding=e.x>=34
  if c.sliding:drag(e)
  else:update(0 if level else previous);save()
 def drag(e):
  if c.sliding:update((e.x-41)/.41)
 volume_steps=videozoom.WheelSteps()
 def wheel(e):
  n=volume_steps(e.delta)
  if n and not (level==0 and n<0 or level==200 and n>0):
   update(level+5*n);save()
  return 'break'
 c.sliding=False
 c.bind('<ButtonPress-1>',press);c.bind('<B1-Motion>',drag)
 c.bind('<ButtonRelease-1>',release)
 c.bind('<MouseWheel>',wheel);c.bind('<Motion>',lambda e:paint(e.x<34))
 c.bind('<Leave>',lambda e:paint())
 paint()
 return apply

def recycle(path):
 # Explicit recycle-only operation on local files. Never fall back to unlink.
 import uuid
 if not path.is_absolute() or path.is_symlink() or ct.windll.kernel32.GetDriveTypeW(path.anchor)!=3:
  raise OSError('Local file required')
 def guid(v):return ct.create_string_buffer(uuid.UUID(v).bytes_le)
 def check(hr):
  if hr<0:raise OSError(hex(hr & 0xffffffff))
 ptr=ct.c_void_p
 def call(obj,n,args=(),*values):
  table=ct.cast(obj,ct.POINTER(ct.POINTER(ptr))).contents
  return ct.WINFUNCTYPE(ct.c_long,ptr,*args)(table[n])(obj,*values)
 ole=ct.windll.ole32
 hr=ole.CoInitializeEx(None,2)
 op=ptr();item=ptr()
 try:
  check(ole.CoCreateInstance(guid('3ad05575-8857-4850-9277-11b85bdb8e09'),None,1,guid('947aab5f-0a5c-4c13-b4d6-4bf7836fc9f8'),ct.byref(op)))
  check(ct.windll.shell32.SHCreateItemFromParsingName(str(path),None,guid('43826d1e-e718-42ee-bc55-a1e261c37bfe'),ct.byref(item)))
  check(call(op,5,(ct.c_uint,),0x80000|0x40|0x4|0x400|0x10))
  check(call(op,18,(ptr,ptr),item,None))
  check(call(op,21))
  aborted=ct.c_int()
  check(call(op,22,(ptr,),ct.byref(aborted)))
  if aborted.value or path.exists():raise OSError('Recycle cancelled')
 finally:
  if item:call(item,2)
  if op:call(op,2)
  if hr>=0:ole.CoUninitialize()
def trash_button(h,p):
 im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im)
 d.line([(13,25),(83,25)],F,7)
 d.line([(34,24),(34,12),(62,12),(62,24)],F,6)
 d.line([(22,33),(26,82),(70,82),(74,33)],F,7)
 for x in (40,56):d.line([(x,40),(x,70)],F,5)
 try:initial=p.stat()
 except OSError:return
 token=gen
 def confirm():
  if gen!=token or close_editor:return
  if cliptrim.source==p:return h.banner('Идёт обрезка','Дождись сохранения копии')
  if getattr(h.stage,'confirming',False):return
  tip.place_forget()
  panel=t.Frame(h.stage,bg=h.K,bd=0,highlightthickness=0)
  panel.place(x=0,y=0,width=1032,height=68)
  panel.lift()
  h.stage.confirming=panel
  panel.removing=False
  def cancel():
   if panel.removing:return
   panel.master.confirming=None
   panel.destroy()
  panel.cancel=cancel
  icon=t.Label(panel,image=b.pic,bg=h.K,bd=0)
  icon.place(x=25,y=14,width=32,height=40)
  question=t.Label(panel,text='Переместить в корзину?',font=('Segoe UI',-17,'bold'),bg=h.K,fg=F,anchor='w')
  question.place(x=72,y=12,width=620,height=44)
  if smooth.active(p):question.config(text='Остановить обработку и переместить клип в корзину?')
  def choice(x,name,fn,primary):
   base=G if primary else '#202023'
   btn=h.Action(panel,fn,text=name,font=('Segoe UI',-15,'bold'),bg=base,fg='#080808' if primary else F,bd=0,highlightthickness=0,cursor='hand2',takefocus=True)
   btn.place(x=x,y=14,width=124,height=40)
   btn.bind('<Enter>',lambda e:btn.config(bg=palette.hover if primary else '#303033'))
   btn.bind('<Leave>',lambda e:btn.config(bg=base))
   btn.bind('<ButtonPress-1>',lambda e:btn.config(bg=palette.down if primary else '#19191b'),add='+')
   return btn
  def remove():
   global allclips,group
   if token!=gen or close_editor or cliptrim.source==p:cancel();return
   if panel.removing:return
   if smooth.active(p):
    panel.removing=True
    panel.accept.config(state='disabled');panel.reject.config(state='disabled')
    question.config(text='Остановка обработки…')
    smooth.cancel('Удаление')
    def resume():
     if gen!=token or not panel.winfo_exists():
      h.banner("Обработка отменена","Клип оставлен в галерее" if p.exists() else "Исходник удалён");return
     if smooth.active(p):root.after(50,resume);return
     panel.removing=False
     remove()
     if not p.exists():h.banner('Исходник удалён','Обработка остановлена')
    root.after(50,resume);return
   if not p.is_file():return missing()
   try:
    st=p.stat()
    if not os.path.samestat(initial,st) or (st.st_size,st.st_mtime_ns)!=(initial.st_size,initial.st_mtime_ns):raise OSError('File changed')
    if not h.test:root.attributes("-alpha",0.0)
    stop();recycle(p)
   except OSError as err:
    h.log('Recycle: '+str(err));h.show('gallery',True);h.banner('Не удалось удалить','Проверь файл в папке');return
   allclips=[a for a in allclips if a[3]!=p]
   versions.pop(str(p),None)
   for key in list(previews):
    if key[0]==p:previews.pop(key)
   h.show('gallery',True)
  panel.accept=choice(752,'Удалить',remove,True)
  panel.reject=choice(888,'Отмена',cancel,False)
  if not h.passive_game:panel.reject.focus_set()
  panel.lift()
 b=h.btn(923,12,44,44,'',confirm,img=im.resize((21,21),Image.Resampling.LANCZOS))
 tip=t.Label(h.stage,text='В корзину',bg='#201e21',fg=F,font=('Segoe UI',-13,'bold'),padx=8,pady=4)
 h.stage.trash=b
 b.bind('<Enter>',lambda e:None if getattr(h.stage,'confirming',False) else (tip.place(x=913,y=34,anchor='e'),tip.lift()),add='+')
 for event in ('<Leave>','<ButtonPress-1>'):b.bind(event,lambda e:tip.place_forget(),add='+')
def viewer():
 global player,instance,toggle_video
 d,g,k,p,size=selected;h=hud
 def verify(token=gen):
  if token!=gen:return
  if not p.is_file() and not close_editor:return missing()
  root.after(1250,verify)
 root.after(1250,verify)
 h.btn(16,12,48,44,'‹',h.back,22)
 h.textline(82,17,g[:32]+'    /    '+k,20,F,True).place_configure(width=360)
 h.textline(618,21,stamp(d),15,F,True)
 trash_button(h,p)
 h.btn(972,12,44,44,'×',h.hide,21)
 surface=t.Frame(hud.stage,bg='black');surface.place(x=20,y=68,width=992,height=558)
 h.btn(804,656,208,51,'  Показать в папке',lambda:reveal(p),11,F,glyph('folder',25))
 if k=='Снимок':
  try:
   with Image.open(p) as im:surface.pic=ImageTk.PhotoImage(ImageOps.contain(im,(992,558)))
  except (OSError,ValueError,Image.DecompressionBombError):
   h.textline(30,650,'Не удалось открыть снимок',16,A)
   return
  t.Label(surface,image=surface.pic,bg='black').pack(expand=True)
  h.textline(25,670,p.name[:64],16,A);return
 seq=gen
 try:
  import vlc
 except (ImportError,OSError):
  h.btn(365,650,300,52,'Внешний плеер',lambda:(h.hide(),os.startfile(p)),12,F);return
 renderer=videozoom.mount(surface)
 state=vlc.State
 ended=(state.Ended,state.Stopped,state.Error)
 pending=None;paused=False;duration=0;starting=False;dragging=False;failed=False
 def play_from(position):
  nonlocal pending,paused,starting,failed
  if gen!=seq:return
  pending=position;paused=False;starting=True;failed=False
  if player:
   player.stop()
   apply_volume()
   if player.play()<0:failure('VLC play failed')
 def toggle():
  nonlocal paused
  if gen!=seq:return
  if editing:return toggle_video()
  if failed:return h.show('viewer')
  if player and not starting and player.get_state() in ended:
   play_from(0);return
  paused=not paused
  if player and player.get_state() in (state.Playing,state.Paused):
   player.set_pause(int(paused))
  paint_button()
 global region_transport
 def region_audio(play,ms):
  nonlocal paused,pending
  if gen!=seq or not player:return
  paused=not play
  if play and player.get_state() in ended:
   play_from(ms/max(1,duration));return
  if player.is_seekable():player.set_time(int(ms))
  elif play:pending=ms/max(1,duration)
  if player.can_pause():player.set_pause(int(paused))
 region_transport=region_audio
 toggle_video=toggle
 def launch():
  global player,instance
  nonlocal starting
  if gen!=seq:return
  try:
   if not instance:instance=vlc.Instance('--quiet','--ignore-config','--no-video-title-show','--no-osd','--no-metadata-network-access',*(['--aout=dummy'] if hud.test else ['--aout=directsound']))
   player=instance.media_player_new();player.set_hwnd(renderer.winfo_id())
   apply_volume()
   player.set_mrl(p.resolve().as_uri());player.video_set_mouse_input(False);player.video_set_key_input(False)
   starting=True
   if player.play()<0:raise ValueError('VLC play failed')
   tick()
  except Exception as e:failure(e)
 def failure(e):
  nonlocal failed,starting
  starting=False
  if not failed:
   h.log('Player: '+str(e));failed=True
   timer.config(text='Не удалось открыть видео')
   play.config(text='  Попробовать снова',image=playback_icon('replay'),command=lambda:h.show('viewer'))
 apply_volume=volume_widget(h.stage)
 play=h.btn(20,656,162,51,'  Пауза',pause,11)
 play.config(image=playback_icon('pause'))
 play.bind('<Return>',lambda e:(play.invoke(),'break')[1])
 play.bind('<space>',lambda e:(pause(),'break')[1])
 timer=h.textline(194,670,'00:00   /   00:00',14,F,True)
 bar=t.Canvas(hud.stage,bg=K,highlightthickness=0,cursor='hand2');bar.place(x=20,y=627,width=992,height=24)
 pad=7
 track=bar.create_line(pad,11,985,11,fill='#424449',width=4,capstyle='round')
 line=bar.create_line(pad,11,pad,11,fill=G,width=4,capstyle='round')
 bar.dot=slider_art('dot','#ffffff')
 knob=bar.create_image(pad,11,image=bar.dot,tags='seek-thumb')
 def span():return max(1,bar.winfo_width()-2*pad)
 last_span=last_pixel=last_time=None
 def progress(pos,ms):
  nonlocal last_span,last_pixel,last_time
  width=span()
  if width!=last_span:
   bar.coords(track,pad,11,pad+width,11)
   last_span=width
  x=pad+round(width*min(1,max(0,pos)))
  if x!=last_pixel:
   bar.coords(line,pad,11,x,11);bar.coords(knob,x,11)
   last_pixel=x
  stamp=(int(ms/1000),int(duration/1000))
  if stamp!=last_time:
   timer.config(text=clock(stamp[0])+'   /   '+clock(stamp[1]))
   last_time=stamp
 def drag(e):
  nonlocal dragging
  dragging=True
  pos=min(.999,max(0,(e.x-pad)/span()));progress(pos,pos*duration)
 def seek(e):
  nonlocal pending,dragging
  dragging=False
  pos=min(.999,max(0,(e.x-pad)/span()))
  if player and not starting and player.get_state() in ended:play_from(pos)
  elif player and player.is_seekable():player.set_position(pos)
  else:pending=pos
 bar.bind('<Button-1>',drag);bar.bind('<B1-Motion>',drag);bar.bind('<ButtonRelease-1>',seek)
 def external():
  if not p.is_file():return missing()
  vlcpath=Path(os.environ.get('ProgramFiles',r'C:\Program Files'))/'VideoLAN/VLC/vlc.exe'
  if (R/'VLC/vlc.exe').is_file():vlcpath=R/'VLC/vlc.exe'
  try:
   if vlcpath.is_file():
    env=os.environ.copy()
    # python-vlc adds its installation root. The standalone app already scans plugins/.
    env.pop('VLC_PLUGIN_PATH',None)
    subprocess.Popen([str(vlcpath),'--one-instance','--no-playlist-enqueue','--no-video-title-show','--no-metadata-network-access','--no-qt-updates-notif',str(p)],env=env,cwd=vlcpath.parent)
   else:os.startfile(p)
  except OSError as e:h.log(str(e));return h.notify('Не удалось открыть файл')
  h.hide(restore_focus=False)
 def hint(button,title,x):
  tip=t.Label(h.stage,text=title,bg='#201e21',fg=F,font=('Segoe UI',-13,'bold'),padx=10,pady=5)
  button.bind('<Enter>',lambda e:tip.place(x=x,y=615,anchor='center'),add='+')
  for ev in ('<Leave>','<ButtonPress-1>'):button.bind(ev,lambda e:tip.place_forget(),add='+')
 trim=h.btn(540,656,54,51,'',lambda:edit(),12,F,cliptrim.scissors())
 def choose_export():
  if gen!=seq or editing or h.full:return
  if cliptrim.busy:return h.banner('Идёт обработка','Дождись сохранения копии')
  if getattr(h.stage,'confirming',False):return
  panel=t.Frame(h.stage,bg='#0d0d0f',bd=0,highlightthickness=0)
  panel.place(x=0,y=0,width=1032,height=68)
  h.stage.confirming=panel
  def close():
   h.stage.confirming=None;panel.destroy()
  panel.cancel=close
  def choose(mode):
   close()
   if gen==seq:smooth.start(sys.modules[__name__],selected,wand,mode)
  fps=player.get_fps() if player else 0
  local=f'Оригинал · {fps:.0f} FPS' if fps else 'Оригинал'
  labels=[('local',local),('telegram','Telegram · 1080p'),('youtube','YouTube · 4K'),('blur','Blur · 60 FPS')]
  t.Label(panel,text='Экспорт копии',bg='#0d0d0f',fg=F,font=('Segoe UI',-16,'bold')).place(x=18,y=12,width=158,height=44)
  for i,(mode,label) in enumerate(labels+[('','Отмена')]):
   b=h.Action(panel,(lambda m=mode:choose(m)) if mode else close,text=label,font=('Segoe UI',-15,'bold'),bg='#202023',fg=F,cursor='hand2',bd=0)
   b.place(x=178+170*i,y=12,width=164,height=44)
   b.bind('<Enter>',lambda e:e.widget.config(fg=G,bg='#2a292c'))
   b.bind('<Leave>',lambda e:e.widget.config(fg=F,bg='#202023'))
  panel.lift()
 wand=h.btn(601,656,54,51,'',choose_export,11,F,smooth.wand())
 trim_indicator(450,16,trim,wand)
 h.stage.scissors=trim;h.stage.export_btn=wand
 hint(trim,'Обрезать',567);hint(wand,'Экспорт   ·   Оригинал, Telegram, YouTube, Blur',628)
 blur_panel=t.Frame(h.stage,bg='#141416',bd=0,highlightthickness=0)
 blur_title=t.Label(blur_panel,text='Blur 60 FPS',bg='#141416',fg=F,font=('Segoe UI',-14,'bold'),anchor='w')
 blur_title.place(x=12,y=6,width=138,height=22)
 blur_meta=t.Label(blur_panel,text='',bg='#141416',fg=A,font=('Segoe UI',-13),anchor='e')
 blur_meta.place(x=150,y=6,width=188,height=22)
 abort=h.Action(blur_panel,lambda:smooth.cancel(),text='Отменить',font=('Segoe UI',-13,'bold'),bg='#141416',fg=G,cursor='hand2',bd=0)
 abort.bind('<Leave>',lambda e:abort.config(bg='#141416'))
 abort.bind('<Enter>',lambda e:abort.config(bg='#27272b'))
 blur_bar=t.Canvas(blur_panel,bg='#141416',highlightthickness=0,bd=0)
 blur_bar.place(x=12,y=32,width=428,height=12)
 blur_bar.create_rectangle(0,2,428,10,fill='#2a2a2e',width=0,outline='')
 blur_fill=blur_bar.create_rectangle(0,2,0,10,fill=G,width=0,outline='')
 blur_panel.place_forget()
 def blur_ui(pct,label,detail):
  if gen!=seq or h.full or not blur_panel.winfo_exists():return
  if pct<0 or pct>=100:
   abort.place_forget()
   blur_meta.place_configure(x=190,width=245)
   blur_title.place_configure(width=178)
  else:
   abort.place(x=348,y=4,width=94,height=25)
   blur_meta.place_configure(x=150,width=188)
   blur_title.place_configure(width=138)
  if pct<0:
   if not detail:
    blur_panel.place_forget();return
   blur_title.config(text=label,fg='#ff8a8a');blur_meta.config(text=detail)
   blur_bar.coords(blur_fill,0,2,0,10)
   blur_panel.place(x=20,y=568,width=452,height=50)
   return
  blur_title.config(text=label,fg=F)
  blur_meta.config(text=detail if detail else f'{pct}%')
  blur_bar.coords(blur_fill,0,2,max(0,min(428,int(428*pct/100))),10)
  blur_panel.place(x=20,y=568,width=452,height=50)
  if pct>=100:h.stage.after(1200,lambda:blur_panel.place_forget() if blur_panel.winfo_exists() and not smooth.active() else None)
 sys.modules[__name__].blur_ui=blur_ui
 if smooth.job.get('state')=='running':
  blur_ui(smooth.job.get('pct',0),'Сборка копии' if smooth.job.get('phase')=='mux' else smooth.job.get('title','Blur 60 FPS'),f"{smooth.job.get('pct',0)}%")
 h.btn(662,656,135,51,'Внешний плеер',external,10,A)
 full_btn=h.btn(868,12,44,44,'⛶',lambda:toggle_full(),15,F)
 hint(full_btn,'На весь экран   F',890)
 volume=h.stage.children['volume']
 controls=(surface,play,bar,timer,volume,full_btn)
 hidden=[]
 def layout_viewer():
  if gen!=seq:return
  wide,tall=h.sw,h.sh
  if h.full:
   for item in h.stage.winfo_children():
    if item not in controls and item.winfo_manager()=='place':
     hidden.append((item,item.place_info()));item.place_forget()
   surface.place_configure(x=0,y=0,width=wide,height=max(240,tall-110))
   bar.place_configure(x=20,y=tall-96,width=wide-40)
   play.place_configure(x=20,y=tall-68)
   timer.place_configure(x=194,y=tall-54)
   volume.place_configure(x=360,y=tall-68)
   full_btn.config(text='Обычный размер',font=('Segoe UI',11,'bold'))
   full_btn.place_configure(x=wide-228,y=tall-65,width=208,height=44)
  else:
   for item,opts in hidden:
    if item.winfo_exists():item.place(**opts)
   hidden.clear()
   surface.place_configure(x=20,y=68,width=992,height=558)
   bar.place_configure(x=20,y=627,width=992)
   play.place_configure(x=20,y=656)
   timer.place_configure(x=194,y=670)
   volume.place_configure(x=360,y=656)
   full_btn.config(text='⛶',font=('Segoe UI',15,'bold'))
   full_btn.place_configure(x=868,y=12,width=44,height=44)
 def toggle_full():
  if close_editor or getattr(h.stage,'confirming',False):return
  h.set_full(not h.full)
  layout_viewer()
 sys.modules[__name__].layout_viewer=layout_viewer
 layout_viewer()
 editing=False
 def edit():
  global close_editor,toggle_video
  nonlocal editing,paused,pending,starting
  if editing or getattr(h.stage,"confirming",False):return
  if cliptrim.busy:return h.banner('Копия сохраняется','Дождись завершения обработки')
  if not player or duration<200 or failed or not player.is_seekable() and player.get_state() not in ended:
   return h.banner('Видео ещё не готово','Попробуй после начала воспроизведения')
  editing=True
  paused=True
  if player.get_state() not in ended:player.set_pause(1)
  surface.place_configure(x=72,width=888,height=500)
  panel=t.Frame(h.stage,bg='#101012');panel.place(x=20,y=568,width=992,height=153)
  strip=t.Canvas(panel,bg='#101012',bd=0,highlightthickness=0,cursor='hand2',takefocus=True)
  strip.place(x=0,y=0,width=992,height=89)
  limits=[0,duration];active_handle=[0];running=False
  mark=max(0,player.get_time())
  def fmt(v):
   ticks=(v+50)//100
   return clock(ticks//10)+f'.{ticks%10}'
  def button(x,w,title,fn):
   b=t.Button(panel,text=title,font=('Segoe UI',-15,'bold'),relief='flat',bd=0,bg='#211f23',fg=F,activebackground='#37222a',activeforeground=F,cursor='hand2',command=fn)
   b.place(x=x,y=96,width=w,height=44)
   b.bind('<space>',lambda e:(toggle_cut(),'break')[1])
   return b
  def position(v):return 18+956*v/duration
  strip.grips=(slider_art('grip','#77757e'),slider_art('grip',G))
  strip.pointer=slider_art('pointer','#ffffff')
  static_key=cursor_key=None
  def paint():
   nonlocal static_key,cursor_key
   key=(*limits,active_handle[0],duration,cliptrim.busy)
   if static_key!=key:
    static_key=key;cursor_key=None
    for side,b in enumerate(edges):
     b.config(bg='#101012',fg=G if side==active_handle[0] else A)
    strip.delete('all')
    a,b=map(position,limits)
    for x,anchor,label in [(12,'w','Начало   '+fmt(limits[0])),(496,'center','Фрагмент   '+fmt(limits[1]-limits[0])),(980,'e','Конец   '+fmt(limits[1]))]:
     strip.create_text(x,21,anchor=anchor,text=label,font=('Segoe UI',-15,'bold'),fill=G if x==496 else F)
    strip.create_line(18,60,974,60,fill='#39363d',width=6)
    strip.create_rectangle(a,48,b,72,width=0,fill=palette.down)
    strip.create_line(a,48,b,48,fill=G);strip.create_line(a,72,b,72,fill=G)
    for i,x in enumerate((a-6,b+6)):
     strip.create_image(x,60,image=strip.grips[int(active_handle[0]==i)])
    strip.create_line(0,40,0,80,fill='#ffffff',width=2,tags='playhead')
    strip.create_image(0,41,image=strip.pointer,tags='pointer')
    save.config(state='normal' if limits!=[0,duration] and not cliptrim.busy else 'disabled')
   x=round(position(mark))
   label=fmt(mark)
   if cursor_key!=(x,label):
    strip.coords('playhead',x,40,x,80)
    strip.coords('pointer',x,41)
    if not cursor_key or cursor_key[1]!=label:scrub_time.config(text=label)
    cursor_key=(x,label)
  def go(v,start=False):
   nonlocal paused,mark,running,pending
   mark=v;running=start
   if player.get_state() in ended:play_from(min(.999999,v/duration))
   elif player.is_seekable():player.set_time(min(duration-1,v))
   else:pending=v/duration
   paused=not start
   if not starting:player.set_pause(int(paused))
   preview.refresh('pause' if start else 'play')
   paint()
  def move(v):
   i=active_handle[0]
   if i==0:limits[0]=min(limits[1]-100,max(0,v))
   else:limits[1]=max(limits[0]+100,min(duration,v))
   go(limits[i])
  grab_offset=0
  scrubbing=False
  grab_active=False
  resume_after=False
  def cursor_at(e):
   return min(limits[1]-1,max(limits[0],round((e.x-18)*duration/956)))
  def drag_cut(e):
   nonlocal mark
   if cliptrim.busy or not grab_active:return
   if scrubbing:
    mark=cursor_at(e);paint()
   else:move(100*round((e.x-grab_offset-18)*duration/95600))
  def press(e):
   nonlocal grab_offset,scrubbing,resume_after,grab_active
   if cliptrim.busy:return
   strip.focus_set()
   a,b=map(position,limits)
   if e.y<32:return
   grab_active=True
   scrubbing=not (46<=e.y<=75 and (a-16<=e.x<=a+2 or b-2<=e.x<=b+16))
   if scrubbing:
    resume_after=running
    go(cursor_at(e));return
   active_handle[0]=int(e.x>(a+b)/2)
   edge=limits[active_handle[0]]
   grab_offset=e.x-position(edge)
   go(edge)
  def release_cut(e):
   nonlocal scrubbing,grab_active
   grab_active=False
   if scrubbing:
    scrubbing=False
    if not cliptrim.busy:go(cursor_at(e),resume_after)
  def nudge(delta):
   if not cliptrim.busy:move(limits[active_handle[0]]+delta)
   return 'break'
  def watch():
   nonlocal mark,paused,running
   if gen!=seq or not panel.winfo_exists():return
   if running and not starting and pending is None:
    mark=max(limits[0],player.get_time())
    if mark>=limits[1] or player.get_state() in ended:
     running=False;paused=True;mark=limits[1]
     if player.get_state() not in ended:player.set_pause(1)
     preview.refresh('play')
    paint()
   panel.after(40,watch)
  def toggle_cut():
   if not cliptrim.busy:go(mark if limits[0]<=mark<limits[1]-1 else limits[0],not running)
  def leave():
   global close_editor,toggle_video
   nonlocal editing
   editing=False;close_editor=None;toggle_video=toggle
   panel.destroy();surface.place_configure(x=20,width=992,height=558)
   paint_button()
  def update(v):
   if gen!=seq or not panel.winfo_exists():return
   if v==100:leave();return
   if v<0:
    save.config(text='Сохранить копию',state='normal');cancel.config(text='Отмена');return
   save.config(text=f'Сохранение   {v}%',state='disabled');cancel.config(text='Свернуть')
  def submit():
   if cliptrim.busy:return
   if running:toggle_cut()
   if cliptrim.export(sys.modules[__name__],selected,*limits,update):update(0)
  def transport_button(x,mode,cmd):
   b=t.Canvas(panel,bd=0,highlightthickness=0,bg='#101012',cursor='hand2',takefocus=True)
   b.place(x=x,y=94,width=48,height=48)
   b.create_image(24,24,tags='art',image=transport(mode))
   b.hot=False;b.mode=mode
   def refresh(kind=None,hot=None):
    if kind!=None:b.mode=kind
    if hot!=None:b.hot=hot
    b.itemconfig('art',image=transport(b.mode,b.hot))
   b.refresh=refresh
   b.bind('<Enter>',lambda e:refresh(hot=True));b.bind('<Leave>',lambda e:refresh(hot=False))
   b.bind('<Button-1>',lambda e:cmd());b.bind('<Return>',lambda e:cmd())
   return b
  preview=transport_button(10,'play',toggle_cut)
  t.Frame(panel,bg='#373137').place(x=78,y=103,width=1,height=30)
  def select_side(i):
   if cliptrim.busy:return
   active_handle[0]=i;strip.focus_set();go(limits[i])
  edges=[]
  for i,name in enumerate(('Начало','Конец')):
   b=button(99+i*94,94,name,lambda n=i:select_side(n))
   edges.append(b)
  transport_button(212+94,'minus',lambda:nudge(-100))
  t.Label(panel,text='0,1 с',bg='#101012',fg=F,font=('Segoe UI',-15,'bold')).place(x=357,y=105,width=58,height=26)
  transport_button(418,'plus',lambda:nudge(100))
  cancel=button(630,130,'Отмена',leave)
  save=button(772,210,'Сохранить копию',submit)
  def contrast(hexcolor):
   def linear(v):return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
   lum=sum(weight*linear(int(hexcolor[i:i+2],16)/255) for weight,i in zip((.2126,.7152,.0722),(1,3,5)))
   return '#08080a' if lum>.179 else '#ffffff'
  save.config(bg=G,fg=contrast(G),disabledforeground=contrast(G),activeforeground=contrast(palette.hover),activebackground=palette.hover)
  scrub_time=t.Label(panel,font=('Segoe UI',-15,'bold'),fg='#ffffff',bg='#101012')
  scrub_time.place(x=478,y=97,width=136,height=42)
  strip.bind('<ButtonRelease-1>',release_cut)
  strip.bind('<Button-1>',press);strip.bind('<B1-Motion>',drag_cut)
  strip.bind('<Left>',lambda e:nudge(-100));strip.bind('<Right>',lambda e:nudge(100))
  cut_steps=videozoom.WheelSteps()
  def wheel_cut(e):
   n=cut_steps(e.delta)
   if n:nudge(100*n)
   return 'break'
  strip.bind('<MouseWheel>',wheel_cut)
  close_editor=leave;toggle_video=toggle_cut;strip.focus_set();paint();watch()
 def paint_button():
  if failed:return
  if player and not starting and player.get_state() in ended:mode,label='replay','  Повторить'
  elif paused:mode,label='play','  Продолжить'
  else:mode,label='pause','  Пауза'
  if play['text']!=label:play.config(text=label,image=playback_icon(mode))
 def tick():
  nonlocal pending,duration,starting,paused
  if gen!=seq or not player:return
  status=player.get_state()
  if status==state.Error:failure('VLC decode error');return
  duration=max(duration,player.get_length())
  if status in (state.Playing,state.Paused):
   if starting:
    if player.audio_get_track()<0:
     for track,_ in player.audio_get_track_description() or []:
      if track>=0:player.audio_set_track(track);break
    apply_volume()
   if pending!=None and player.is_seekable():
    player.set_position(pending);pending=None
   starting=False
   if paused and status==state.Playing and player.can_pause():player.set_pause(1)
   elif not paused and status==state.Paused:player.set_pause(0)
  elif status==state.Ended:starting=False
  if not dragging:
   if status==state.Ended:progress(1,duration)
   else:progress(player.get_position(),max(0,player.get_time()))
  paint_button()
  root.after(100,tick)
 root.after(35,launch)


