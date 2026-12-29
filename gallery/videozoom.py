import tkinter as tk
import ctypes as ct

class WheelSteps:
    """One detent is 120 on Windows, including high-resolution wheels."""
    def __init__(self):
        self.pending=0

    def __call__(self,delta):
        if delta*self.pending<0:self.pending=0
        self.pending+=delta
        count=int(self.pending/120)
        self.pending-=120*count
        return count

def mount(frame):
    # VLC owns a native child and consumes mouse messages. Keep the viewport
    # fixed and place a nearly transparent input surface above the renderer.
    video = tk.Frame(frame, bg='black', name='render')
    glass = tk.Frame(frame, bg='black', name='zoom')
    video.place(x=0,y=0,relwidth=1,relheight=1)
    user = ct.windll.user32
    hwnd = glass.winfo_id()
    style = user.GetWindowLongW(hwnd,-20)
    user.SetWindowLongW(hwnd,-20,style | 0x80000)
    if user.SetLayeredWindowAttributes(hwnd,0,1,2):
        glass.place(x=0,y=0,relwidth=1,relheight=1)
        glass.lift()
    else:
        glass.destroy()
        glass=frame
    # Keep logical coordinates independent of rounded HWND bounds. Explicit
    # levels also make the last step up to 4x reversible.
    levels=(1,1.25,1.5,1.75,2,2.5,3,3.5,4)
    x=y=0.0
    index=0
    drag=job=None
    applied=None
    def flush():
        nonlocal job,applied
        job=None
        w,h=frame.winfo_width(),frame.winfo_height()
        width,height=round(w*levels[index]),round(h*levels[index])
        bounds=(max(w-width,round(x)),max(h-height,round(y)),width,height)
        if bounds==applied:return
        applied=bounds
        # Resize the VLC child only once per burst, without intermediate
        # Tk relative-size rounding when the offset is negative.
        video.place_configure(x=bounds[0],y=bounds[1],width=width,height=height,
                              relwidth=0,relheight=0)
        glass.configure(cursor='fleur' if index else '')
    def layout(nx,ny):
        nonlocal x,y,job
        x=max(frame.winfo_width()*(1-levels[index]),min(0,nx))
        y=max(frame.winfo_height()*(1-levels[index]),min(0,ny))
        if job is None:job=frame.after(16,flush)
    def zoom(e):
        nonlocal index,drag
        old=index
        index=max(0,min(len(levels)-1,index+steps(e.delta)))
        if index!=old:
            drag=None
            ratio=levels[index]/levels[old]
            layout(e.x-(e.x-x)*ratio,e.y-(e.y-y)*ratio)
        return 'break'
    steps=WheelSteps()
    def release(e):
        nonlocal drag
        drag=None
    def reset(e):
        nonlocal index,job,x,y
        if job is not None:
            frame.after_cancel(job)
            job=None
        release(e)
        steps.pending=0
        index=0
        x=y=0.0
        flush()
    def grab(e):
        nonlocal drag
        if index:drag=(e.x-x,e.y-y)
    def move(e):
        if drag:layout(e.x-drag[0],e.y-drag[1])
    def dispose(e):
        if job is not None:frame.after_cancel(job)
    glass.bind('<MouseWheel>',zoom)
    glass.bind('<ButtonPress-1>',grab)
    glass.bind('<ButtonRelease-1>',release)
    glass.bind('<B1-Motion>',move)
    glass.bind('<Double-Button-1>',reset)
    glass.bind('<Button-2>',reset)
    frame.bind('<Configure>',reset)
    frame.bind('<Destroy>',dispose)
    return video
