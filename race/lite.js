// The same scene as race.blood in Babylon Lite, on its fast path: one box, one array of matrices. gpuCull turns on Lite's culling on the graphics card.
import { createEngine, createSceneContext, createFreeCamera, createDirectionalLight, createHemisphericLight, createPcfDirectionalShadowGenerator, setShadowTaskCasterMeshes, registerSceneWithShadowSupport, createBox, createGround, createPbrMaterial, setThinInstances, setThinInstanceColors, flushThinInstances, enableThinInstanceGpuCulling, addToScene, renderFrame, isGpuTimingSupported, setGpuTimingEnabled } from '@babylonjs/lite';
export async function lite(canvas, count, gpuCull) {
  const engine = await createEngine(canvas), scene = createSceneContext(engine); scene.clearColor = { r: .4, g: .36, b: .32, a: 1 };
  const cam = createFreeCamera({ x: 0, y: 60, z: -190 }, { x: 0, y: 26, z: -90 }); cam.fov = .9; cam.nearPlane = .5; cam.farPlane = 2000; scene.camera = cam;
  const l = Math.hypot(.62, .55, .56), sun = createDirectionalLight([.62 / l, -.55 / l, .56 / l], 3.2); sun.position = { x: -.62 / l * 400, y: .55 / l * 400, z: -.56 / l * 400 }; const sky = createHemisphericLight([0, 1, 0], .5);
  sun.shadowGenerator = createPcfDirectionalShadowGenerator(engine, sun, { mapSize: 2048, orthoMinZ: 1, orthoMaxZ: 900, forceRefreshEveryFrame: true });
  const box = createBox(engine, 1); box.material = createPbrMaterial({ baseColorFactor: [1, 1, 1, 1], metallicFactor: 0, roughnessFactor: .7 }); box.receiveShadows = true;
  const M = new Float32Array(count * 16), C = new Float32Array(count * 4); for (let i = 0; i < count; i++) C.set([.10 + i % 3 * .12, .10 + i % 4 * .04, .09, 1], i * 4);
  const HX = new Float32Array(count), HZ = new Float32Array(count), ST = new Float32Array(count), SP = new Float32Array(count); for (let i = 0; i < count; i++) { const home = i * .618034 * 6.283185, out = 200 * Math.sqrt(i / count); HX[i] = Math.cos(home) * out; HZ[i] = Math.sin(home) * out; ST[i] = i % (2 * Math.PI); SP[i] = .25 + i % 7 * .06; }
  const drive = t => { for (let i = 0; i < count; i++) { const a = t * SP[i] + ST[i], ca = Math.cos(a), sa = Math.sin(a), k = .7 + i % 5 * .12, c = ca * k, s = sa * k, o = i * 16;
    M[o] = c * 1.6; M[o + 2] = s * 1.6; M[o + 5] = k * 1.4; M[o + 8] = -s * 2.6; M[o + 10] = c * 2.6; M[o + 12] = HX[i] + ca * 4; M[o + 13] = .7 * k; M[o + 14] = HZ[i] + sa * 4; M[o + 15] = 1; } };
  drive(0); setThinInstances(box, M, count); setThinInstanceColors(box, C); if (gpuCull) enableThinInstanceGpuCulling(box);
  const floor = createGround(engine, { width: 2000, height: 2000 }); floor.material = createPbrMaterial({ baseColorFactor: [.16, .14, .11, 1], metallicFactor: 0, roughnessFactor: .9 }); floor.receiveShadows = true;
  // Lite fits its shadow square to the casters' own boxes, so four specks mark out the same 440 m square the others use
  const specks = [-1, 1].flatMap(x => [-1, 1].map(z => { const b = createBox(engine, .01); b.position.set(x * 155, 0, z * 155); b.material = box.material; return b; }));
  setShadowTaskCasterMeshes(sun.shadowGenerator, [box, ...specks]); [sun, sky, box, floor, ...specks].forEach(o => addToScene(scene, o));
  await registerSceneWithShadowSupport(scene); if (isGpuTimingSupported(engine)) setGpuTimingEnabled(engine, true); const stats = { js: 0, gpu: 0 };
  return { frame: t => { const a = performance.now(); drive(t); stats.move = performance.now() - a; flushThinInstances(box); renderFrame(engine, 16.7); stats.js = performance.now() - a; stats.gpu = engine.gpuFrameTimeMs; return stats; }, stats, engine, scene };
}
