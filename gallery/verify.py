from pathlib import Path
import tempfile,shutil,time
from PIL import Image
def check(h):
 g=h.ga;h.root.attributes('-alpha',0.0);h.root.deiconify()
 def wait(n):
  flag=h.t.BooleanVar()
  h.root.after(n,lambda:flag.set(True))
  h.root.wait_variable(flag)
 with tempfile.TemporaryDirectory() as tmp:
  d=Path(tmp);g.D=d/'Replay';g.volume_file=d/'vol.json';g.db=d/'meta.json';g.meta={}
  other=g.D/'Game';other.mkdir(parents=True)
  game=g.D/'Dota 2';game.mkdir(parents=True)
  for n in range(18):Image.new('RGB',(42,28),(n,55,130)).save(other/f'{n}.png')
  v=game/'Dota 2 • Повтор • 10.11.2026 20-05-04.123.mp4'
  import imageio_ffmpeg,subprocess
  subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(),'-v','error','-f','lavfi','-i','testsrc2=size=480x270:rate=30','-f','lavfi','-i','anullsrc=r=48000:cl=stereo','-t','4','-c:v','libx264','-preset','ultrafast',str(v)],check=True,creationflags=0x8000000)
  staging=g.D/'Eclipse Replay 2000-01-01 10-10-10.mp4'
  with staging.open('wb') as writer:
   writer.write(b'pending');writer.flush()
   assert g.still_writing(staging)
  assert not g.still_writing(staging)
  staging.unlink()
  g.open_gallery()
  g.replay_ready();g.replay_ready()
  for _ in range(50):
   if g.loaded:break
   wait(50)
  assert len(g.allclips)==19,len(g.allclips)
  oldgroups=g.groups
  g.groups={str(i):1 for i in range(24)};g.sidebar()
  g.rail_scroll(110);wait(350);assert g.side==110 and g.rail.rows[0].winfo_y()==0
  g.rail_scroll(300);g.rail_scroll(-55);wait(350);assert g.side<200
  g.rail_scroll(27.5);wait(350);assert g.rail.job is None
  g.rail_scroll(9999,True);assert g.side==880
  g.rail_scroll(0,True);g.groups=oldgroups;g.sidebar()
  assert not g.rail.limit
  g.toggle_sort();assert g.sort_popup;h.escape();assert g.sort_popup is None
  for i in [1,2,3,0]:
   g.toggle_sort();g.choose_sort(i)
   values=[a[0 if i<2 else 4] for a in g.filtered]
   assert values==sorted(values,reverse=i in (0,2))
  g.grid.go(g.grid.limit);wait(600)
  assert g.offset==g.grid.limit and g.grid.limit>0
  original=g.grid
  g.grid.go(0)
  for n in range(50):
   g.change(g=['Все','Game','Dota 2'][n%3],k=['Запись','Повтор','Все'][n%3])
   assert g.grid is original
   if n%5==0:wait(20)
  g.change(g='Все',k='Повтор');wait(180)
  assert g.offset==0 and set(g.grid.cards)=={0}
  assert len(g.filtered)==1 and g.filtered[0][0].day==10
  g.view(g.filtered[0]);wait(250)
  for _ in range(50):
   if g.player and g.player.get_state().value==3 and g.player.get_time()>50:break
   wait(100)
  assert g.player and g.player.get_length()>3200
  frame=next(w for w in h.stage.winfo_children() if 'zoom' in w.children)
  bar=next(w for w in h.stage.winfo_children() if isinstance(w,h.t.Canvas) and w.find_withtag('seek-thumb'))
  assert bar.type('seek-thumb')=='image' and bar.dot.width()==14
  glass=frame.children['zoom'];render=frame.children['render']
  glass.event_generate('<MouseWheel>',delta=120,x=400,y=200);wait(90)
  assert (render.winfo_width(),render.winfo_x(),render.winfo_y())==(1240,-100,-50)
  glass.event_generate('<ButtonPress-1>',x=400,y=200)
  glass.event_generate('<B1-Motion>',x=200,y=400);wait(70)
  assert (render.winfo_x(),render.winfo_y())==(-248,0)
  glass.event_generate('<ButtonRelease-1>',x=200,y=400)
  glass.event_generate('<Button-2>',x=200,y=400);wait(90)
  assert render.winfo_width()==992 and render.winfo_x()==0
  def zoom_by(delta):
   glass.event_generate('<MouseWheel>',delta=delta,x=496,y=279)
  for _ in range(12):zoom_by(120)
  wait(80);assert render.winfo_width()==3968
  for _ in range(8):zoom_by(-120)
  wait(80);assert render.winfo_width()==992 and render.winfo_x()==render.winfo_y()==0
  for _ in range(50):zoom_by(-120)
  for _ in range(3):zoom_by(30)
  wait(50);assert render.winfo_width()==992
  zoom_by(30);wait(60);assert render.winfo_width()==1240
  for _ in range(25):zoom_by(120);zoom_by(-120)
  wait(60);assert render.winfo_x()==-124 and render.winfo_width()==1240
  zoom_by(-120);wait(50);assert render.winfo_width()==992
  h.stage.export_btn.invoke()
  assert len(h.stage.confirming.winfo_children())==6
  h.back();assert not h.stage.confirming and h.page=='viewer'
  vol=h.stage.children['volume']
  def click(x):
   vol.event_generate('<ButtonPress-1>',x=x,y=25);vol.event_generate('<ButtonRelease-1>',x=x,y=25)
  assert vol.level==100
  vol.event_generate('<MouseWheel>',delta=30,x=82,y=25);assert vol.level==100
  click(82);assert vol.level==100
  click(15);assert vol.level==0
  click(15);assert vol.level==100
  vol.event_generate('<MouseWheel>',delta=120,x=82,y=25);assert vol.level==105 and g.read_volume()==(105,105)
  click(41);assert vol.level==0
  click(123);assert vol.level==200 and g.read_volume()==(200,200)
  click(15);assert g.read_volume()==(0,200)
  click(15);assert vol.level==200
  click(82);assert vol.level==100
  zoom_by(120);wait(60);assert render.winfo_width()==1240
  h.fullscreen_key(None);wait(180)
  assert h.full and vol.winfo_y()==h.sh-68
  assert render.winfo_width()==frame.winfo_width() and render.winfo_x()==0
  zoom_by(120);zoom_by(-120);wait(80);assert render.winfo_width()==frame.winfo_width()
  h.escape();wait(150)
  assert not h.full and vol.winfo_y()==656
  g.pause();wait(300);assert g.player.get_state().value==4,g.player.get_state()
  g.pause();wait(250)
  assert g.player.get_state().value==3
  h.stage.scissors.invoke()
  assert g.close_editor
  wait(80)
  strip=next(c for pane in h.stage.winfo_children() for c in pane.winfo_children() if isinstance(c,h.t.Canvas) and c.find_withtag('playhead'))
  def scrub(x):
   strip.event_generate('<ButtonPress-1>',x=x,y=60);strip.event_generate('<ButtonRelease-1>',x=x,y=60);wait(90)
   assert abs(strip.coords(strip.find_withtag('playhead')[0])[0]-x)<3
  scrub(360);items=strip.find_all();scrub(650)
  assert strip.find_all()==items and strip.type('pointer')=='image' 
  assert not any(b.cget('state')=='normal' and b.cget('text')=='Сохранить копию' for b in strip.master.winfo_children() if isinstance(b,h.t.Button))
  scrub(390);g.toggle_video();wait(150)
  assert strip.coords(strip.find_withtag('playhead')[0])[0]>320
  g.toggle_video()
  h.back();assert not g.close_editor and h.page=='viewer'
  h.progress('Blur 60 FPS','30%',30)
  assert h.progress_toast and h.progress_toast.window
  assert h.u.SendMessageW(h.progress_toast.window,0x84,0,0)==1
  h.u.SendMessageW(h.progress_toast.window,514,0,(18<<16)|340)
  wait(100)
  assert h.progress_hidden and not h.progress_toast
  h.progress('Blur 60 FPS','40%',40)
  assert not h.progress_toast
  h.progress_close()
  original_cancel=g.smooth.cancel
  triggered=[]
  g.smooth.cancel=lambda:triggered.append(True)
  h.progress('Blur 60 FPS','50%',50)
  h.u.SendMessageW(h.progress_toast.window,514,0,(41<<16)|299)
  wait(110);h.progress_close()
  g.smooth.cancel=original_cancel
  assert triggered

  click(123)
  h.back();wait(160);assert h.page=='gallery'
  g.view(g.filtered[0]);wait(350)
  assert h.stage.children['volume'].level==200
  h.back();wait(160)
  g.change(g='Dota 2',k='Все');wait(200);shutil.rmtree(game);wait(1900)
  assert len(g.allclips)==18 and g.group=='Все'
  g.view(g.filtered[0]);wait(60);g.selected[3].unlink()
  for _ in range(60):
   if h.page=='gallery' and len(g.allclips)==17:break
   wait(75)
  assert h.page=='gallery' and len(g.allclips)==17
  g.view(g.filtered[0]);wait(80)
  def ask():
   h.stage.trash.invoke()
   return h.stage.confirming
  box=ask();assert ask()==box
  h.back();assert not h.stage.confirming and h.page=='viewer'
  ask().reject.invoke()
  assert g.selected[3].is_file()
  old=g.recycle
  target=g.selected[3]
  def simulate(path):
   assert path==target and path.is_relative_to(d)
   path.rename(d/'removed.png')
  g.recycle=simulate
  import time as clock
  original_render=g.smooth.render
  def simulate_blur(src,dest,progress,work):
   for j in range(100):
    work.guard()
    clock.sleep(.025)
   raise AssertionError('cancel timeout')
  g.smooth.render=simulate_blur
  g.smooth.start(g,g.selected,h.stage.trash)
  box=ask();wait(30)
  assert box.winfo_ismapped() and box.winfo_width()==1032
  box.accept.invoke();wait(550)
  g.smooth.render=original_render
  assert g.smooth.job['state']=='cancelled' and not g.cliptrim.busy

  assert len(g.allclips)==16 and h.page=='gallery'
  one=g.D/'Solo';one.mkdir(parents=True)
  target=one/'last.png';Image.new('RGB',(22,22)).save(target)
  g.allclips,g.versions=g.snapshot();h.show('gallery',True);g.change(g='Solo',k='Все')
  assert len(g.filtered)==1
  g.view(g.filtered[0]);wait(70)
  (d/'removed.png').unlink()
  ask().accept.invoke();wait(200)
  assert g.group=='Все' and len(g.filtered)==16 and g.offset==0 and h.page=='gallery'
  assert h.stage.winfo_width()==1190 and h.stage.winfo_height()==700
  g.recycle=old
  h.hide()
  dest=d/'Диск 2'/'Мои клипы'
  g.set_destination(dest)
  assert not g.loaded and not g.allclips and not g.versions
  out=g.folder('Game')/'new.mp4'
  out.write_bytes(b'clip')
  scanned,_=g.snapshot()
  assert len(scanned)==1 and scanned[0][3]==out and target.parent.parent!=dest
  assert (other/'1.png').exists() or len(list(other.glob('*.png')))>0
  (h.R/'check.txt').write_text('PASS: directory change, wheel zoom, 4x clamp, 1x return, direction reversals, fullscreen, volume persistence, last item, geometry, Esc, cancel, delete, volume, mute, restore, wheel, grid, 19 entries, scroll, filter, timestamps, VLC, pause, resume, trim seek, Blur hide/cancel/delete, back, removal, stale viewer',encoding='utf8')




