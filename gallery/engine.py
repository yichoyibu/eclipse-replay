import os,sys,json,time,subprocess
from pathlib import Path
import display46
R=Path(sys.executable if getattr(sys,'frozen',False) else __file__).resolve().parent
base=R.parent
cfg=json.loads((base/'settings.json').read_text(encoding='utf-8-sig')) if (base/'settings.json').exists() else {}
D=Path(cfg.get('dir',str(base/'Clips')))
