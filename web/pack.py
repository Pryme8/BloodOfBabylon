"""python web/pack.py folder: puts a built game and the engine's scripts into build/<folder>.zip, index.html on top."""
import os, sys, shutil, zipfile
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); name = sys.argv[1].strip('/\\'); src = os.path.join(root, name); out = os.path.join(root, 'build', name + '.zip')
if not os.path.exists(os.path.join(src, name + '.wasm')): sys.exit('build it first: ' + name + '.wasm is missing')
files = {}
for d, _, fs in os.walk(src):
    for f in fs:
        if not f.endswith('.blood'): files[os.path.relpath(os.path.join(d, f), src).replace('\\', '/')] = os.path.join(d, f)
for f in ('bob.js', 'game.js', 'sound.js', 'club.js', 'unpack.js', 'font.js'): files['web/' + f] = os.path.join(root, 'web', f)
# the decoders are large: only those that some file here needs
seen = [open(f, 'rb').read() for to, f in files.items() if to.lower().endswith(('.glb', '.gltf', '.ktx2'))]
for mark, names in ((b'KHR_draco_mesh_compression', ('draco_decoder.js', 'draco_decoder.wasm')), (b'_meshopt_compression', ('meshopt_decoder.js',)), (b'\xabKTX 20\xbb', ('basis.js', 'basis.wasm')), (b'KHR_texture_basisu', ('basis.js', 'basis.wasm'))):
    if any(mark in b for b in seen):
        for n in names + ('README.md',): files['web/decoders/' + n] = os.path.join(root, 'web', 'decoders', n)
os.makedirs(os.path.dirname(out), exist_ok=True)
with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as z:
    for to, f in sorted(files.items()):
        b = open(f, 'rb').read()
        if to.endswith('.html'): b = b.replace(b'../web/', b'./web/')
        z.writestr(to, b)
print(out, round(os.path.getsize(out) / 1024), 'KB,', len(files), 'files')
