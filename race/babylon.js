// The same scene as race.blood in Babylon.js, two ways: 'thin' (one array of matrices, Babylon's fast path) and 'meshes' (an InstancedMesh for each box, the usual way).
export async function babylon(canvas, count, how) {
  const B = window.BABYLON, engine = new B.WebGPUEngine(canvas, { antialias: true, enableAllFeatures: true }); await engine.initAsync();
  const scene = new B.Scene(engine); scene.skipPointerMovePicking = true; scene.clearColor = new B.Color4(.4, .36, .32, 1);
  const cam = new B.FreeCamera('c', new B.Vector3(0, 60, -190), scene); cam.setTarget(new B.Vector3(0, 60 - .34 * 100, -190 + 100)); cam.fov = .9; cam.minZ = .5; cam.maxZ = 2000;
  const from = new B.Vector3(-.62, .55, -.56).normalize(), sun = new B.DirectionalLight('s', from.scale(-1), scene); sun.position = from.scale(400); sun.intensity = 3.2; sun.autoUpdateExtends = false; sun.autoCalcShadowZBounds = false;
  sun.orthoLeft = sun.orthoBottom = -220; sun.orthoRight = sun.orthoTop = 220; sun.shadowMinZ = 1; sun.shadowMaxZ = 900; const sky = new B.HemisphericLight('h', new B.Vector3(0, 1, 0), scene); sky.intensity = .5;
  const shadow = new B.ShadowGenerator(2048, sun); shadow.usePercentageCloserFiltering = true;
  const mat = new B.PBRMaterial('m', scene); mat.metallic = 0; mat.roughness = .7; mat.albedoColor = B.Color3.White();
  const box = B.MeshBuilder.CreateBox('b', { width: 1.6, height: 1.4, depth: 2.6 }, scene); box.bakeTransformIntoVertices(B.Matrix.Translation(0, .7, 0)); box.material = mat; shadow.addShadowCaster(box);
  const floor = B.MeshBuilder.CreateGround('f', { width: 2000, height: 2000 }, scene); const fm = new B.PBRMaterial('fm', scene); fm.metallic = 0; fm.roughness = .9; fm.albedoColor = new B.Color3(.16, .14, .11); floor.material = fm; floor.receiveShadows = true; box.receiveShadows = true;
  const col = i => [.10 + i % 3 * .12, .10 + i % 4 * .04, .09, 1]; let M, all;
  if (how === 'thin') { M = new Float32Array(count * 16); const C = new Float32Array(count * 4); for (let i = 0; i < count; i++) C.set(col(i), i * 4); box.thinInstanceSetBuffer('matrix', M, 16, false); box.thinInstanceSetBuffer('color', C, 4, true); box.alwaysSelectAsActiveMesh = true; }
  else { box.registerInstancedBuffer('color', 4); all = Array.from({ length: count }, (_, i) => { const m = i ? box.createInstance('i' + i) : box; m.instancedBuffers.color = new B.Color4(...col(i)); m.rotationQuaternion = new B.Quaternion(); if (i) shadow.addShadowCaster(m); return m; }); }
  const HX = new Float32Array(count), HZ = new Float32Array(count), ST = new Float32Array(count), SP = new Float32Array(count); for (let i = 0; i < count; i++) { const home = i * .618034 * 6.283185, out = 200 * Math.sqrt(i / count); HX[i] = Math.cos(home) * out; HZ[i] = Math.sin(home) * out; ST[i] = i % (2 * Math.PI); SP[i] = .25 + i % 7 * .06; }
  const drive = t => {
    for (let i = 0; i < count; i++) {
      const a = t * SP[i] + ST[i], ca = Math.cos(a), sa = Math.sin(a), x = HX[i] + ca * 4, z = HZ[i] + sa * 4, k = .7 + i % 5 * .12;
      if (M) { const c = ca * k, s = sa * k, o = i * 16; M[o] = c; M[o + 2] = s; M[o + 5] = k; M[o + 8] = -s; M[o + 10] = c; M[o + 12] = x; M[o + 14] = z; M[o + 15] = 1; }
      else { const m = all[i]; m.position.set(x, 0, z); m.scaling.setAll(k); m.rotationQuaternion.set(0, Math.sin(-a / 2), 0, Math.cos(a / 2)); }
    }
    if (M) box.thinInstanceBufferUpdated('matrix');
  };
  drive(0); await scene.whenReadyAsync(); const gpu = new B.EngineInstrumentation(engine); gpu.captureGPUFrameTime = true; const stats = { js: 0, gpu: 0 };
  return { frame: t => { const a = performance.now(); drive(t); stats.move = performance.now() - a; engine.beginFrame(); scene.render(); engine.endFrame(); stats.js = performance.now() - a; stats.gpu = gpu.gpuFrameTimeCounter.current / 1e6; return stats; }, stats, engine, scene };
}
