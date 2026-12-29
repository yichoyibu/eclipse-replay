import palette
from pathlib import Path
import subprocess,shutil,tempfile,threading,queue,re,datetime
import imageio_ffmpeg as ff
from PIL import Image,ImageDraw
job={'state':'idle','pct':0,'cur':0,'total':0,'phase':'','error':''}
def wand():
 im=Image.new('RGBA',(120,120));d=ImageDraw.Draw(im)
 d.line((19,101,77,43),palette.hover,14)
 d.line((62,58,77,43),palette.accent,15)
 for x,y,n in [(44,26,17),(91,74,14),(93,21,11)]:
  d.polygon([(x,y-n),(x+3,y-3),(x+n,y),(x+3,y+3),(x,y+n),(x-3,y+3),(x-n,y),(x-3,y-3)],fill=palette.accent)
 return im.resize((30,30),Image.Resampling.LANCZOS)
def parse_progress(line):
 m=re.search(r'(\d+(?:\.\d+)?)%\s*complete(?:\s*\((\d+)\s*/\s*(\d+))?',line.strip())
 if not m:return None
 pct=max(0,min(100,int(float(m[1]))))
 cur=int(m[2]) if m[2] else 0
 total=int(m[3]) if m[3] else 0
 return pct,cur,total
def set_job(**kw):
 job.update(kw)
import os
from contextlib import contextmanager

class Stopped(Exception):pass

class Work:
 def __init__(self,path):
  self.path=path
  self.identity=path.stat()
  self.lock=threading.Lock()
  self.reason=''
  self.process=None
  self.done=False
 def missing(self):
  try:
   st=self.path.stat()
   return not os.path.samestat(self.identity,st) or (st.st_size,st.st_mtime_ns)!=(self.identity.st_size,self.identity.st_mtime_ns)
  except OSError:return True
 def cancel(self,reason):
  with self.lock:
   if self.done:return False
   if self.reason:return True
   self.reason=reason
   p=self.process
  if p:
   def terminate():
    if p.poll() is not None:return
    try:
     subprocess.run([str(Path(os.environ['SystemRoot'])/'System32/taskkill.exe'),'/T','/F','/PID',str(p.pid)],timeout=4,capture_output=True,creationflags=0x08000000)
    except (OSError,subprocess.TimeoutExpired):pass
    if p.poll() is None:p.kill()
   threading.Thread(target=terminate,daemon=True).start()
  return True
 def guard(self):
  if self.reason:raise Stopped(self.reason)
  if self.missing():raise Stopped('Исходник удалён')
 @contextmanager
 def launch(self,*args,**kw):
  with self.lock:
   self.guard()
   self.process=p=subprocess.Popen(*args,**kw)
  try:
   with p:yield p
  finally:
   with self.lock:self.process=None
   self.guard()
 def publish(self,partial,out):
  with self.lock:
   self.guard()
   result=partial.rename(out)
   self.done=True
   return result

current=None
def active(path=None):
 return current is not None and (path is None or current.path==path)
def cancel(reason=None):
 if reason is None:reason='Blur отменён' if job.get('title')==MODES['blur'] else 'Экспорт отменён'
 return current is not None and current.cancel(reason)

def render(src,dest,progress,work=None):
 work=work or Work(src)
 work.guard()
 exe=shutil.which('blur-cli.exe') or r'C:\Program Files (x86)\blur\blur-cli.exe'
 from engine import R
 if (R/'Blur/blur-cli.exe').is_file():exe=str(R/'Blur/blur-cli.exe')
 cfg=R/'eclipse-blur.cfg'
 dest.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='eclipse-') as tmp:
  w=Path(tmp);video=w/'smooth.mp4';input=w/('source'+src.suffix)
  try:input.hardlink_to(src)
  except OSError:
   with src.open('rb') as srcfile,input.open('xb') as copy:
    while chunk:=srcfile.read(1024*1024):
     if work.reason:raise Stopped(work.reason)
     copy.write(chunk)
  # Blur 2.42 reads its settings from the output argument. Seed only our disposable output.
  shutil.copyfile(cfg,video)
  cmd=[exe,'-v','-i',str(input),'-o',str(video),'-c',str(cfg)]
  log=[]
  progress(('blur',0,0,0))
  with work.launch(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,stdin=subprocess.DEVNULL,creationflags=0x08004000,text=True,errors='replace') as p:
   for line in p.stdout:
    parsed=parse_progress(line)
    if parsed:progress(('blur',)+parsed)
    else:log=(log+[line])[-18:]
   if p.wait() or video.stat().st_size<4096:raise RuntimeError(''.join(log)[-800:])
  a=next(ff.read_frames(str(input)));b=next(ff.read_frames(str(video)))
  if abs(b['fps']-60)>.1 or abs(a['duration']-b['duration'])>.3 or a['size']!=b['size']:raise RuntimeError('Blur output mismatch')
  with tempfile.NamedTemporaryFile(dir=dest,suffix='.partial',delete=False) as f:partial=Path(f.name)
  try:
   progress(('mux',96,0,0))
   cmd=[ff.get_ffmpeg_exe(),'-nostdin','-hide_banner','-loglevel','error','-y','-progress','pipe:1','-nostats','-i',str(video),'-i',str(input),'-map','0:v:0','-map','1:a?','-c:v','copy',*(['-c:a','copy'] if a.get('audio_codec')=='aac' else ['-c:a','aac','-b:a','256k']),'-map_metadata','-1','-f','mp4',str(partial)]
   duration=max(0.1,float(a.get('duration') or 0.1))
   with work.launch(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,creationflags=0x08004000) as proc:
    err=b''
    for line in proc.stdout:
     err=(err+line)[-512:]
     if line.startswith(b'out_time_us='):
      try:
       us=int(line.split(b'=')[1])
       frac=max(0.,min(1.,(us/1_000_000)/duration))
       progress(('mux',96+int(frac*3),0,0))
      except ValueError:pass
    if proc.wait():raise RuntimeError(err[-350:].decode(errors='replace'))
   if partial.stat().st_size<500:raise RuntimeError('Пустой файл')
   for n in range(1000):
    out=dest/(src.stem[:125]+' • Blur 60'+(f' ({n})' if n else '')+'.mp4')
    try:return work.publish(partial,out)
    except FileExistsError:continue
   raise FileExistsError()
  finally:partial.unlink(missing_ok=True)
MODES={'local':'Оригинал','telegram':'Telegram HD','youtube':'YouTube 4K','blur':'Blur 60 FPS'}
def export_clean(src,dest,progress,work,mode):
 work.guard()
 if mode=='local':
  dest.mkdir(parents=True,exist_ok=True)
  partial=None
  try:
   with src.open('rb') as original,tempfile.NamedTemporaryFile(dir=dest,suffix='.partial',delete=False) as copy:
    partial=Path(copy.name)
    while chunk:=original.read(1024*1024):
     work.guard()
     copy.write(chunk)
     progress(('export',min(99,copy.tell()*100//max(1,work.identity.st_size)),0,0))
    if not copy.tell() or copy.tell()!=work.identity.st_size:raise RuntimeError('Неполная копия')
   for n in range(1000):
    name=src.stem[:125]+' • Оригинал'+(f' ({n})' if n else '')+src.suffix
    try:return work.publish(partial,dest/name)
    except FileExistsError:continue
   raise FileExistsError()
  finally:
   if partial:partial.unlink(missing_ok=True)
 info=next(ff.read_frames(str(src)))
 width,height=info['size']
 fps=info['fps']
 duration=info.get('duration') or 0
 youtube=mode=='youtube'
 w,h=(3840,2160) if youtube else (1920,1080)
 if height>width:w,h=h,w
 ratio=min(w/width,h/height)
 if not youtube:ratio=min(1.,ratio)
 w,h=[max(2,round(value*ratio/2)*2) for value in (width,height)]
 filters=[]
 # Short exposure over adjacent samples keeps stationary HUD pixels unchanged.
 if abs(fps-120)<.2:filters.append("tmix=frames=2:weights='2 1'")
 elif abs(fps-180)<.2:filters.append("tmix=frames=3:weights='1 4 1'")
 if fps>60.01:filters.append('fps=60:round=near')
 if (w,h)!=(width,height):
  filters.append(f'scale={w}:{h}:flags=lanczos+accurate_rnd')
  filters.append('unsharp=5:5:0.20:3:3:0')
 filters.append('format=yuv420p')
 quality='15' if youtube else '17'
 rate='100M' if youtube else '28M'
 buffer='200M' if youtube else '56M'
 audio=['-c:a','copy'] if info.get('audio_codec')=='aac' else ['-c:a','aac','-b:a','256k']
 base=[ff.get_ffmpeg_exe(),'-nostdin','-hide_banner','-loglevel','error','-y','-progress','pipe:1','-nostats','-filter_threads','4','-threads','4','-i',str(src),'-map','0:v:0','-map','0:a?','-map_metadata','-1','-vf',','.join(filters),'-g',str(round(2*min(fps,60))),*audio]
 if 'bt709' in info.get('pix_fmt',''):base+=['-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709']
 codecs=[['-c:v','h264_nvenc','-preset','p4','-tune','hq','-rc','vbr','-cq',quality,'-b:v','0'],['-c:v','libx264','-preset','veryfast','-threads','4','-crf',quality]]
 dest.mkdir(parents=True,exist_ok=True)
 with tempfile.NamedTemporaryFile(dir=dest,suffix='.partial',delete=False) as f:partial=Path(f.name)
 try:
  for index,codec in enumerate(codecs):
   cmd=base+codec+['-maxrate',rate,'-bufsize',buffer,'-movflags','+faststart','-f','mp4',str(partial)]
   log=[]
   with work.launch(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,creationflags=0x08004000) as proc:
    for line in proc.stdout:
     if line.startswith(b'out_time_us=') and duration:
      try:progress(('export',min(99,max(0,int(int(line.split(b'=')[1])/10000/duration))),0,0))
      except ValueError:pass
     elif b'=' not in line:log=(log+[line])[-6:]
    code=proc.wait()
   if code==0:break
   if index or partial.stat().st_size>1048576:raise RuntimeError(b''.join(log).decode(errors='replace')[-480:])
  work.guard()
  out=next(ff.read_frames(str(partial)))
  if out['size']!=(w,h) or abs(out['fps']-min(fps,60))>.15 or (info.get('audio_codec') and not out.get('audio_codec')) or (duration and abs(out['duration']-duration)>.35):
   raise RuntimeError('Export verification failed')
  for n in range(1000):
   name=src.stem[:125]+' • '+MODES[mode]+(f' ({n})' if n else '')+'.mp4'
   try:return work.publish(partial,dest/name)
   except FileExistsError:continue
  raise FileExistsError()
 finally:partial.unlink(missing_ok=True)

def start(g,clip,button,mode='blur'):
 global current
 h=g.hud
 if g.cliptrim.busy:return h.banner('Копия сохраняется','Дождись завершения обработки')
 _,group,kind,path,_=clip
 try:work=Work(path)
 except OSError:return h.banner("Исходник удалён")
 current=work
 title=MODES[mode]
 job['title']=title
 g.cliptrim.busy=True
 set_job(state='running',pct=0,cur=0,total=0,phase='blur',error='')
 q=queue.SimpleQueue()
 def run():
  try:q.put(render(path,g.folder(group),q.put,work) if mode=='blur' else export_clean(path,g.folder(group),q.put,work,mode))
  except Exception as e:q.put(e)
 def paint(pct,cur,total,phase):
  label='Сборка копии' if phase=='mux' else title
  extra=f'{cur}/{total}' if total else ''
  detail='   •   '.join(x for x in (f'{pct}%',extra) if x)
  if button.winfo_exists():button.config(text=str(pct)+'%',image='')
  ui=getattr(g,'blur_ui',None)
  if ui:
   try:ui(pct,label,detail)
   except Exception:pass
  notify=getattr(h,'progress',None)
  if notify:notify(label,detail or f'{pct}%',pct)
  elif hasattr(h,'banner'):h.banner(label,detail or f'{pct}%')
 def check():
  global current
  if not work.done and work.missing():work.cancel('Исходник удалён')
  latest=None
  while not q.empty():
   v=q.get()
   if isinstance(v,tuple) and v and v[0] in ('blur','mux','export'):
    phase,pct,cur,total=v
    overall=pct if phase=='blur' else pct
    if phase=='blur':overall=min(95,pct)
    set_job(state='running',pct=overall,cur=cur,total=total,phase=phase,error='')
    latest=(overall,cur,total,phase)
    continue
   current=None
   g.cliptrim.busy=False
   h.progress_close()
   if isinstance(v,Exception) and (work.reason or work.missing() or isinstance(v,Stopped)):
    reason=work.reason or 'Исходник удалён'
    set_job(state='cancelled',phase='',error=reason)
    if button.winfo_exists():button.config(text='',image=button.pic)
    if getattr(g,'blur_ui',None):g.blur_ui(-1,reason,'')
    if reason!='Удаление':h.banner(reason,'Обработка остановлена' if reason=='Исходник удалён' else '')
    return
   if button.winfo_exists():button.config(text='',image=button.pic)
   ui=getattr(g,'blur_ui',None)
   if isinstance(v,Exception):
    set_job(state='error',pct=job.get('pct',0),phase='',error=str(v))
    if ui:
     try:ui(-1,'Ошибка экспорта','Исходный файл сохранён')
     except Exception:pass
    h.log(title+' '+str(v));h.banner('Ошибка экспорта','Исходный файл сохранён');return
   set_job(state='done',pct=100,phase='',error='')
   if ui:
    try:ui(100,title,'Копия сохранена')
    except Exception:pass
   g.remember(v,group,kind);
   if h.visible and h.page=='gallery':h.show('gallery',True)
   h.banner(title,group+'   •   Копия сохранена')
   return
  if latest and not work.reason:paint(*latest)
  h.root.after(130,check)
 button.config(text='0%',image='')
 if hasattr(h,'progress_close'):
  try:h.progress_close()
  except Exception:pass
 paint(0,0,0,'blur')
 threading.Thread(target=run,daemon=False).start();check()
