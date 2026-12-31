"""python web/pack.py folder: puts a built game and the engine's scripts into build/<folder>.zip, index.html on top."""
import os, sys, shutil, zipfile
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); name = sys.argv[1].strip('/\\'); src = os.path.join(root, name); out = os.path.join(root, 'build', name + '.zip')
if not os.path.exists(os.path.join(src, name + '.wasm')): sys.exit('build it first: ' + name + '.wasm is missing')
files = {}
for d, _, fs in os.walk(src):
    for f in fs:
        if not f.endswith('.blood'): files[os.path.relpath(os.path.join(d, f), src).replace('\\', '/')] = os.path.join(d, f)
for f in ('bob.js', 'game.js', 'sound.js'): files['web/' + f] = os.path.join(root, 'web', f)
os.makedirs(os.path.dirname(out), exist_ok=True)
with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as z:
    for to, f in sorted(files.items()):
        b = open(f, 'rb').read()
        if to.endswith('.html'): b = b.replace(b'../web/', b'./web/')
        z.writestr(to, b)
print(out, round(os.path.getsize(out) / 1024), 'KB,', len(files), 'files')
