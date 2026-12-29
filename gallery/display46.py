import re,ctypes
from pathlib import Path
import configparser
def videos(home,config):
 for key in ('ReplayHUD_A','ReplayHUD_B'):
  f=config/'basic/profiles'/key/'basic.ini'
  if f.is_file():
   cfg=configparser.RawConfigParser(strict=False)
   cfg.read(f,encoding='utf-8-sig')
   name=cfg.get('AdvOut','RecFilePath',fallback='')
   if name and Path(name).is_absolute() and Path(name).parent.exists():return Path(name)
 return home/'Videos'/'Eclipse'
def select(api):
 items=[x for x in api('GetInputPropertiesListPropertyItems',inputName='Monitor',propertyName='monitor_id')['propertyItems'] if x['itemEnabled'] and x.get('itemValue')]
 if not items:raise RuntimeError('No display available')
 current=api('GetInputSettings',inputName='Monitor')['inputSettings'].get('monitor_id')
 primary=next((x for x in items if re.search(r'@\s*0,\s*0\b',x['itemName'])),items[0])
 target=next((x for x in items if x['itemValue']==current),primary)
 m=re.search(r'(\d{3,5})\s*[x×]\s*(\d{3,5})\s*@',target['itemName'])
 if m:size=tuple(map(int,m.groups()))
 else:
  v=api('GetVideoSettings');size=v['baseWidth'],v['baseHeight']
 return target['itemValue'],current,size
def dimensions(size,mode):
 x,y=size
 if min(size)<2:raise ValueError(size)
 scale=1 if mode=='Auto' else min(1,int(mode.rstrip('p'))/min(size))
 return tuple(max(2,2*round(v*scale/2)) for v in size)
def modes(size):
 return ['Auto']+[str(n)+'p' for n in (720,1080,1440,2160) if n<=min(size)]
def viewport(sw,sh,width=1190,height=729):
 return max(0,(sw-width)//2),max(0,min(sh-height,sh//6-135))
def dpi():
 u=ctypes.windll.user32
 u.SetProcessDPIAware()
 try:
  factor=u.GetDpiForSystem()/96
  if factor>1 and u.GetSystemMetrics(0)/factor>=1200 and u.GetSystemMetrics(1)/factor>=740:
   u.SetThreadDpiAwarenessContext(ctypes.c_void_p(-5))
 except AttributeError:pass
def sync(api,mode):
 target,current,size=select(api)
 if current!=target:api('SetInputSettings',inputName='Monitor',inputSettings={'monitor_id':target,'method':0})
 v=api('GetVideoSettings')
 out=dimensions(size,mode)
 opts=dict(baseWidth=size[0],baseHeight=size[1],outputWidth=out[0],outputHeight=out[1])
 if all(v[k]==val for k,val in opts.items()):return True
 if any(api(cmd)['outputActive'] for cmd in ('GetRecordStatus','GetStreamStatus','GetVirtualCamStatus','GetReplayBufferStatus')):return False
 api('SetVideoSettings',**opts)
 actual=api('GetVideoSettings')
 if any(actual[k]!=val for k,val in opts.items()):raise RuntimeError('OBS resolution mismatch')
 return True
