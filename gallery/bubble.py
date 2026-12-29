import palette
import ctypes as c
from ctypes import wintypes as w
from PIL import Image,ImageDraw,ImageFont
import time,os
W,H=327,72
def render(title,detail,icon):
 W,H=(327,72) if detail else (236,56)
 scale=8
 im=Image.new('RGBA',(W*scale,H*scale))
 d=ImageDraw.Draw(im)
 d.rounded_rectangle((0,0,W*scale-1,H*scale-1),16*scale,fill='#090a0b',outline='#303235',width=scale)
 im=im.resize((W,H),Image.Resampling.BOX)
 im.alpha_composite(icon.resize((40,40),Image.Resampling.LANCZOS),(14,(H-40)//2))
 d=ImageDraw.Draw(im)
 font=ImageFont.truetype('segoeuib.ttf',16)
 small=ImageFont.truetype('segoeuib.ttf' if detail.startswith('Alt + Shift +') else 'segoeui.ttf',13)
 n=len(detail)//2
 if small.getlength(detail)>241:
  while n>1 and small.getlength(detail[:n]+'…'+detail[-n:])>241:n-=1
  detail=detail[:n]+'…'+detail[-n:]
 d.text((68,22 if detail else H//2-1),title,font=font,fill='#fafafa',anchor='lm')
 d.text((68,46),detail,font=small,fill='#c0c3c6',anchor='lm')

 return im
def _close_mark(d,cx,cy,color='#9a9da1'):
 s=5
 d.line((cx-s,cy-s,cx+s,cy+s),fill=color,width=2)
 d.line((cx+s,cy-s,cx-s,cy+s),fill=color,width=2)
def render_progress(title,detail,pct,icon):
 W,H=360,78
 scale=8
 im=Image.new('RGBA',(W*scale,H*scale))
 d=ImageDraw.Draw(im)
 d.rounded_rectangle((0,0,W*scale-1,H*scale-1),16*scale,fill='#090a0b',outline='#303235',width=scale)
 im=im.resize((W,H),Image.Resampling.BOX)
 # Optical center with title + detail + bar (was y=12 and sat too high).
 icon_y=21
 im.alpha_composite(icon.resize((40,40),Image.Resampling.LANCZOS),(14,icon_y))
 d=ImageDraw.Draw(im)
 font=ImageFont.truetype('segoeuib.ttf',16)
 small=ImageFont.truetype('segoeui.ttf',13)
 d.text((68,22),title,font=font,fill='#fafafa',anchor='lm')
 d.text((68,42),detail,font=small,fill='#c0c3c6',anchor='lm')
 x0,y0,x1,y1=68,58,W-40,68
 d.rounded_rectangle((x0,y0,x1,y1),5,fill='#2a2a2e')
 fill=x0+max(0,min(x1-x0,int((x1-x0)*max(0,min(100,pct))/100)))
 if fill>x0:d.rounded_rectangle((x0,y0,fill,y1),5,fill=palette.accent)
 _close_mark(d,W-20,18,'#c0c3c6')
 # Client area reserved for the two controls.
 d.text((W-60,41),'Отменить',font=small,fill=palette.accent,anchor='mm')
 hit=(W-110,0,W,56)
 return im,hit
P=c.c_void_p;I=c.c_int;U=c.c_uint
user=c.WinDLL('user32',use_last_error=True)
gdi=c.WinDLL('gdi32',use_last_error=True)
def fn(d,name,r,*args):
 f=getattr(d,name);f.restype=r;f.argtypes=args;return f
create=fn(user,'CreateWindowExW',P,U,c.c_wchar_p,c.c_wchar_p,U,I,I,I,I,P,P,P,P)
layer=fn(user,'UpdateLayeredWindow',I,P,P,P,P,P,P,U,P,U)
dcnew=fn(gdi,'CreateCompatibleDC',P,P)
bitmap=fn(gdi,'CreateDIBSection',P,P,P,U,P,P,U)
choose=fn(gdi,'SelectObject',P,P,P)
delete=fn(gdi,'DeleteObject',I,P)
dcdel=fn(gdi,'DeleteDC',I,P)
destroy=fn(user,'DestroyWindow',I,P)
show=fn(user,'ShowWindow',I,P,I)
affinity=fn(user,'SetWindowDisplayAffinity',I,P,U)
# Only Eclipse-owned windows use these callbacks.
SubclassProc=c.WINFUNCTYPE(c.c_ssize_t,P,U,c.c_size_t,c.c_ssize_t,c.c_size_t,c.c_size_t)
controls=c.WinDLL('comctl32',use_last_error=True)
subclass=fn(controls,'SetWindowSubclass',I,P,SubclassProc,c.c_size_t,c.c_size_t)
default_proc=fn(controls,'DefSubclassProc',c.c_ssize_t,P,U,c.c_size_t,c.c_ssize_t)
class Toast:
 def __init__(self,img,x,share,y=24,left=False):
  self.y=y;self.left=left
  W,H=img.size
  self.x=x;self.window=self.dc=self.bmp=self.old=None
  try:
   self.window=create(0x080800A8,'STATIC','',0x80000000,x,y,W,H,None,None,None,None)
   self.dc=dcnew(None)
   bi=(I*11)(40,W,-H,0x200001)
   self.ptr=P()
   self.bmp=bitmap(self.dc,c.byref(bi),0,c.byref(self.ptr),None,0)
   if not all((self.window,self.dc,self.bmp,self.ptr)):raise c.WinError(c.get_last_error())
   self.old=choose(self.dc,self.bmp)
   if not self.old:raise c.WinError(c.get_last_error())
   raw=img.convert('RGBa').tobytes('raw','BGRa')
   c.memmove(self.ptr,raw,len(raw))
   self.img=img
   self.flat=Image.new('RGBA',(W,H),'#090a0b')
   self.flat.putalpha(img.getchannel('A'))
   self.ready=False
   if not share and not affinity(self.window,17):raise c.WinError(c.get_last_error())
   self.frame(0,0)
   show(self.window,4)
  except Exception:
   self.close();raise
 def frame(self,opacity,progress):
  W,H=self.img.size
  age=progress*3.3
  if not self.ready:
   def ease(x):
    x=max(0,min(1,x));return x*x*(3-2*x)
   im=Image.blend(self.flat,self.img,ease((age-.26)/.37))
   edge=round((W-5)*(1-ease((age-.16)/.25)))+5
   im.paste(palette.accent,(0,0,edge,H))
   im.putalpha(self.img.getchannel('A'))
   if age<.17:im.paste((0,0,0,0),(0,0,round(W*(1-ease(age/.17))),H))
   raw=im.convert('RGBa').tobytes('raw','BGRa')
   c.memmove(self.ptr,raw,len(raw))
   self.ready=age>=.64
  elif age<2.95:return
  dst=w.POINT(self.x+round((-34 if self.left else 34)*(1-opacity)) if age>2.95 else self.x,self.y)
  if age<1:opacity=1
  src=w.POINT(0,0);size=w.SIZE(W,H)
  blend=(c.c_ubyte*4)(0,0,round(opacity*255),1)
  if not layer(self.window,None,c.byref(dst),c.byref(size),self.dc,c.byref(src),0,c.byref(blend),2):raise c.WinError(c.get_last_error())
 def close(self):
  if self.window:destroy(self.window);self.window=None
  if self.old:choose(self.dc,self.old);self.old=None
  if self.bmp:delete(self.bmp);self.bmp=None
  if self.dc:dcdel(self.dc);self.dc=None
class ProgressToast:
 def __init__(self,img,x,share,hit=None,on_click=None,y=24):
  W,H=img.size
  self.x=x;self.y=y;self.window=self.dc=self.bmp=self.old=None
  self.share=share;self.hit=hit;self.on_click=on_click
  self.clicked=None
  self.callback=SubclassProc(self.message)
  try:
   self.window=create(0x08080088,'STATIC','',0x80000000,x,y,W,H,None,None,None,None)
   self.dc=dcnew(None)
   bi=(I*11)(40,W,-H,0x200001)
   self.ptr=P()
   self.bmp=bitmap(self.dc,c.byref(bi),0,c.byref(self.ptr),None,0)
   if not all((self.window,self.dc,self.bmp,self.ptr)):raise c.WinError(c.get_last_error())
   self.old=choose(self.dc,self.bmp)
   if not self.old:raise c.WinError(c.get_last_error())
   self.size=(W,H)
   if not share and not affinity(self.window,17):raise c.WinError(c.get_last_error())
   if not subclass(self.window,self.callback,1,0):raise c.WinError(c.get_last_error())
   self.paint(img,hit)
   show(self.window,4)
  except Exception:
   self.close();raise
 def paint(self,img,hit=None):
  if hit is not None:self.hit=hit
  W,H=img.size
  if not self.window or not c.windll.user32.IsWindow(self.window) or (W,H)!=self.size:
   x,share,callback=self.x,self.share,self.on_click
   self.close();self.__init__(img,x,share,self.hit,callback,self.y);return
  self.size=(W,H)
  raw=img.convert('RGBa').tobytes('raw','BGRa')
  c.memmove(self.ptr,raw,len(raw))
  dst=w.POINT(self.x,self.y);src=w.POINT(0,0);size=w.SIZE(W,H)
  blend=(c.c_ubyte*4)(0,0,255,1)
  if not layer(self.window,None,c.byref(dst),c.byref(size),self.dc,c.byref(src),0,c.byref(blend),2):raise c.WinError(c.get_last_error())
 def message(self,hwnd,msg,wp,lp,ident,ref):
  # STATIC defaults to HTTRANSPARENT, so real clicks used to hit the
  # window below the toast even though direct WM_LBUTTONUP tests worked.
  if msg==0x84:return 1  # WM_NCHITTEST -> HTCLIENT
  if msg==0x21:return 3
  if msg==0x201:return 0
  if msg==0x202:
   x,y=lp&65535,(lp>>16)&65535
   x=x*360/self.size[0];y=y*78/self.size[1]
   w=360
   if w-42<=x<w and y<32:self.clicked='hide'
   elif w-108<=x<w-12 and 32<=y<56:self.clicked='cancel'
   return 0
  return default_proc(hwnd,msg,wp,lp)
 def poll_click(self):
  action,self.clicked=self.clicked,None
  if action=='hide':self.on_click()
  elif action=='cancel':
   import smooth
   smooth.cancel()
 def close(self):
  if self.window:destroy(self.window);self.window=None
  if self.old:choose(self.dc,self.old);self.old=None
  if self.bmp:delete(self.bmp);self.bmp=None
  if self.dc:dcdel(self.dc);self.dc=None
