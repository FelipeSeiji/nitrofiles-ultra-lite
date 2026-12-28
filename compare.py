import ctypes as c,subprocess as sp,time,struct,statistics as st,tempfile
from pathlib import Path
x=c.CDLL('libX11.so.6')
x.XOpenDisplay.restype=c.c_void_p
d=c.c_void_p(x.XOpenDisplay(None))
def windows():
 return {int(l.split()[0],16) for l in sp.check_output(['xwininfo','-root','-tree']).decode().splitlines() if '"NitroFiles' in l}
def cpu():return int((proc/'schedstat').read_text().split()[0])
def mem():
 m={l.split(':')[0]:int(l.split()[1]) for l in (proc/'smaps_rollup').read_text().splitlines()[1:]}
 return [m['Private_Clean']+m['Private_Dirty'],m['Pss'],m['Rss']]
def key(sym):
 ev=c.create_string_buffer(192)
 struct.pack_into('@iL i P LLLL iiii IIi',ev,0,2,0,1,d.value,w,0,0,0,0,0,0,0,0,x.XKeysymToKeycode(d,sym),1)
 assert x.XSendEvent(d,w,0,1,ev)
 x.XFlush(d)
def screen():return sp.check_output(['import','-window',hex(w),'rgb:-'])
tmp=tempfile.TemporaryDirectory()
folder=Path(tmp.name)
data={}
for count in [0,1000]:
 for i in range(count):(folder/f'{i}.txt').touch()
 for j in range(3):
  for v in ([0,1] if j%2==0 else [1,0]):
   old=windows()
   p=sp.Popen(['./nitrofiles',folder],cwd=Path(__file__).resolve().parent) if v else sp.Popen(['./baseline/nitrofiles',folder],cwd=Path(__file__).resolve().parent)
   try:
    proc=Path('/proc')/str(p.pid)
    time.sleep(.35)
    w,=windows()-old
    a=mem()
    t=cpu();time.sleep(.5);a.append(round((cpu()-t)/1e6,4))
    if count:
     if j==0:
      start=screen();key(0xff54);time.sleep(.1);end=screen();assert start!=end
      key(0xff50);time.sleep(.1)
     t=cpu();now=time.monotonic()
     for i in range(240):
      key(0xff54 if i<120 else 0xff52)
      time.sleep(max(0,now+(i+1)/120-time.monotonic()))
     time.sleep(.05)
     a.append(round((cpu()-t)/1e6,4))
    a.extend(mem())
    print(count,v,a,flush=True);data.setdefault((count,v),[]).append(a)
   finally:p.terminate();p.wait()
for k,rows in data.items():print(k,list(map(st.median,zip(*rows))))
