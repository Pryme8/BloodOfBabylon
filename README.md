# Blood of Babylon

`bob` for short. A WebGPU engine for the browser, written in [Blood](https://blood-lang.org). It borrows the ideas that make Babylon.js pleasant to
use (scenes, cameras, meshes, instances, materials, lights, shadows) and is written fresh for Blood. It is not a port, and it is not made or
endorsed by the Babylon.js team.

Early days: one scene, one sun with a shadow, crowds of instances, your own materials in WGSL.

## How it fits together
- `bob/` is the package. It decides everything: what to make, what to draw, in what order. It never calls the browser.
- `web/bob.js` is a small player. It makes what Blood asks for and plays back the list of commands Blood writes each frame.
- `race/` draws one scene with this engine and the same scene with Babylon.js and Babylon Lite, and times them all.

Blood runs as WebAssembly on one thread in the browser.

## The race
100,000 boxes, every one moving every frame, one sun with a 2048 shadow map, 1280 x 720, four samples a pixel. Middle of 200 frames, in milliseconds.
Chrome 156, an NVIDIA Blackwell card, 2026-12-30.

| | graphics card | processor, all | moving the boxes | the engine's own part |
|---|---|---|---|---|
| Blood of Babylon | **0.46** | **2.5 to 3.0** | 0.8 to 1.0 | 1.7 to 2.0 |
| Babylon Lite 1.27, thin instances | 0.85 | 7.3 | 6.5 | **0.8** |
| Babylon Lite 1.27, culling on the card | 0.80 | 7.1 to 8.2 | 6.2 to 6.9 | 0.9 to 1.3 |
| Babylon.js 9.40, thin instances | 0.79 | 7.8 | 7.1 | **0.7** |

Read it with care:
- It is one scene on one machine, chosen by the people who wrote this engine. The looks are close, not the same: each engine uses its own shader.
- Most of the processor win is the game's own sums, done four at a time in WebAssembly against plain JavaScript loops. In the engine's own part
  Babylon does less and is quicker: it uploads everything, while this engine first throws out what can't be seen.
- Much of the graphics card win comes from flat faces sharing corners, so a box has 8 and not 24. Smooth shapes gain less, and this engine
  does not do smooth shapes yet.
- Browsers round graphics card times to steps of about 0.07 ms.

To download, compressed: 46 KB for this engine and the scene, 133 KB for the same scene in Babylon Lite, 2 MB for the whole of Babylon.js.

## Run it
You need Blood 0.0.27, an LLVM `wasm-ld`, and Python for the little file server.
```
export BLOOD_WASM_LD=/path/to/wasm-ld
bash build.sh
python web/serve.py
```
Then open `http://localhost:8791/race/index.html?who=blood&n=100000`. In the console, `hold = true; await measure()` gives the numbers above.

To race the others, put them in `build/`:
```
npm install babylonjs @babylonjs/lite esbuild
cp node_modules/babylonjs/babylon.js build/
npx esbuild race/lite.js --bundle --minify --format=esm --splitting --outdir=build --entry-names=lite --chunk-names=lite-[hash]
```
and use `who=thin`, `who=meshes`, `who=lite` or `who=litecull`.

## License
Copyright 2026 Pryme8. [Apache 2.0](LICENSE), the same as Babylon.js.
