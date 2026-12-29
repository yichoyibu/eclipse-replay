from engine import R
from PIL import Image,ImageChops,ImageColor
path=R/'accent.txt'
colors={
 'eclipse':('#ff7589','Eclipse','Eclipse'),
 'green':('#76b900','Зелёный NVIDIA','NVIDIA green'),
 'blue':('#56a8ff','Синий','Blue'),
 'white':('#fafafa','Белый','White'),
 'violet':('#bb91ff','Фиолетовый','Violet'),
 'amber':('#ffb842','Янтарный','Amber')}
def mix(base,f):
 return '#%02x%02x%02x'%tuple(round(a+(b-a)*f) for a,b in zip(base,rgb))
def select(key,save=True):
 global current,accent,rgb,soft,hover,down
 if key not in colors:key='eclipse'
 if save:
  tmp=path.with_suffix('.tmp')
  tmp.write_text(key,encoding='ascii')
  tmp.replace(path)
 current=key
 accent=colors[key][0]
 rgb=ImageColor.getrgb(accent)
 soft=mix((14,14,14),.09)
 hover=mix((255,255,255),.76)
 down=mix((0,0,0),.84)
try:key=path.read_text(encoding='ascii').strip()
except (OSError,UnicodeError):key='eclipse'
select(key,False)
def tint(im):
 if current=='eclipse':return im
 r,g,b,a=im.convert('RGBA').split()
 delta=ImageChops.subtract(r,g)
 factors=[.77]*3 if current=='white' else [(v-min(rgb))/(max(rgb)-min(rgb)) for v in rgb]
 return Image.merge('RGBA',tuple(ImageChops.add(g,delta.point(lambda x:round(x*f))) for f in factors)+(a,))
