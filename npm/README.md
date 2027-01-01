# Blood of Babylon

A WebGPU engine for browsers and Windows, written in [Blood](https://blood-lang.org).

```
npx blood-of-babylon my-game
cd my-game
npm start
```
This makes a folder with the engine and a small whole game in it: run, jump, gather, dodge. The game is built already, so it plays at once in a browser with WebGPU.

**This is not a JavaScript library.** There is nothing to `import`: a game is written in Blood, in `starter/game.blood`. To build your changes you need Blood 0.0.27 and an LLVM `wasm-ld`, with `BLOOD_WASM_LD` set to its path.

```
npm run build      build the game again
npm test           its tests
npm run pack       a zip for a games site, index.html on top
```

How it all works, the measurements, and the player for Windows: [github.com/Pryme8/BloodOfBabylon](https://github.com/Pryme8/BloodOfBabylon). This is early, and has been run on few machines.

It takes after Babylon.js, but is not a port of it, and is not made or endorsed by the Babylon.js team. Apache 2.0; the decoders in `web/decoders` are other people's work, under the licenses named there.
