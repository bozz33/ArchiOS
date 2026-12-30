import ctypes as c
x=c.CDLL("libX11.so.6")
x.XOpenDisplay.restype=c.c_void_p
d=c.c_void_p(x.XOpenDisplay(None))
if not d:raise RuntimeError("missing display")
print(x.XGetSelectionOwner(d,x.XInternAtom(d,b"XdndSelection",0)))
