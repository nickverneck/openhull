#!/bin/bash
# Use an isolated X server so synthetic input cannot reach the desktop.
set -eu
cargo build --release --locked --manifest-path integrations/Cargo.toml --bins
mkdir -p output
binary="$PWD/integrations/target/release/vessel-designer"
cd output
xvfb-run -a -s "-screen 0 1280x800x24" bash -eu -c '
"$1" &
pid=$!
trap "kill $pid" EXIT
sleep 5
import -window root designer.png
python - <<PY
import ctypes as c,time
x=c.CDLL("libX11.so.6")
xt=c.CDLL("libXtst.so.6")
x.XOpenDisplay.restype=c.c_void_p
d=c.c_void_p(x.XOpenDisplay(None))
root=x.XDefaultRootWindow(d)
children=c.POINTER(c.c_ulong)()
count=c.c_uint()
a,b=c.c_ulong(),c.c_ulong()
x.XQueryTree(d,root,c.byref(a),c.byref(b),c.byref(children),c.byref(count))
for i in range(count.value):
    name=c.c_char_p()
    if x.XFetchName(d,children[i],c.byref(name)) and name.value and b"kg" in name.value:
        x.XSetInputFocus(d,children[i],2,0)
        x.XFlush(d)
        break
else: raise RuntimeError("Designer window unavailable")
for key in "cbslw":
    code=x.XKeysymToKeycode(d,ord(key))
    for down in (1,0):
        xt.XTestFakeKeyEvent(d,code,down,0)
        x.XFlush(d)
        time.sleep(0.25)
PY
sleep 1
import -window root sections.png
test -s output/design.json
test -s output/design.obj
' _ "$binary"
