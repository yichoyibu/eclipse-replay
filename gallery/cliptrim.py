import palette
"""Local clip export. All GUI work stays on the Tk thread."""
import os,subprocess,tempfile,threading,queue,datetime as dt
from pathlib import Path
import imageio_ffmpeg
from PIL import Image,ImageDraw

busy=False
source=None
percent=0
def scissors():
 im=Image.new('RGBA',(100,100));d=ImageDraw.Draw(im);c=palette.accent
 for y in (28,72):
  d.ellipse((6,y-15,36,y+15),outline=c,width=8)
  d.line((31,y+(-1 if y>50 else 1)*10,92,100-y+(-7 if y>50 else 7)),fill=c,width=8)
 d.ellipse((46,45,56,55),fill='#fff0ef')
 return im.resize((24,24),Image.Resampling.LANCZOS)

def render(path,folder,stem,start,end,progress):
 if start<0 or end<=start:raise ValueError('Неверные границы')
 folder.mkdir(exist_ok=True,parents=True)
 fd,tmp=tempfile.mkstemp(prefix='.eclipse-',suffix='.partial',dir=folder)
 os.close(fd)
 try:
  for codec in (['hevc_nvenc','-preset','p4','-rc','constqp','-qp','16','-tag:v','hvc1'],['libx264','-preset','veryfast','-crf','16','-threads','4']):
   args=[imageio_ffmpeg.get_ffmpeg_exe(),'-hide_banner','-loglevel','error','-nostdin','-y','-progress','pipe:1','-nostats','-ss',str(start/1000),'-i',str(path),'-t',str((end-start)/1000),'-map','0:v:0','-map','0:a?','-c:v',*codec,'-pix_fmt','yuv420p','-fps_mode','passthrough','-c:a','aac','-b:a','256k','-movflags','+faststart','-f','mp4',tmp]
   with tempfile.TemporaryFile() as err:
    with subprocess.Popen(args,stdout=subprocess.PIPE,stderr=err,creationflags=0x08004000) as proc:
     for line in proc.stdout:
      if line.startswith(b'out_time_us='):
       try:progress(max(0,min(99,int(line.split(b'=')[1])//(10*(end-start)))))
       except ValueError:pass
     code=proc.wait()
    if not code and os.path.getsize(tmp)>500:break
    err.seek(0);msg=err.read(600).decode(errors='replace')
    if 'No space left' in msg:raise OSError('Недостаточно места')
  else:raise OSError(msg or 'Пустой файл')
  # On Windows rename never replaces an existing destination.
  for i in range(1000):
   out=folder/(stem+('' if not i else f' ({i+1})')+'.mp4')
   if out.exists():continue
   try:os.rename(tmp,out);return out
   except FileExistsError:continue
  raise FileExistsError(stem)
 finally:
  Path(tmp).unlink(missing_ok=True)

def export(g,clip,start,end,update):
 global busy,source,percent
 if busy:return False
 _,group,kind,path,_=clip
 stem=path.stem[:125]+' • Обрезка '+dt.datetime.now().strftime('%H-%M-%S')
 events=queue.SimpleQueue()
 def run():
  try:events.put(render(path,g.folder(group),stem,start,end,events.put))
  except Exception as e:events.put(e)
 def poll():
  global busy,source,percent
  while not events.empty():
   v=events.get()
   if isinstance(v,int):
    percent=v
    try:
     g.trim_status()
     update(v)
    except Exception as exc:g.hud.log('Trim progress: '+str(exc))
    continue
   busy=False
   source=None
   g.trim_status()
   if isinstance(v,Exception):
    g.hud.log('Trim: '+str(v));update(-1)
    g.hud.banner('Не удалось обрезать','Проверьте файл и место на диске')
   else:
    g.remember(v,group,kind)
    
    update(100)
    # The gallery watcher picks up new files without resetting the scroll position.
    g.hud.banner('Копия сохранена',group+'   •   '+g.clock((end-start)//1000)+f'.{(end-start)%1000//100}')
   return
  g.root.after(150,poll)
 try:threading.Thread(target=run,daemon=True).start()
 except RuntimeError as exc:
  g.hud.log('Trim: '+str(exc))
  g.hud.banner('Не удалось начать обрезку','Повтори попытку')
  return False
 busy=True;source=path;percent=0
 g.root.after(150,poll)
 g.trim_status()
 return True

