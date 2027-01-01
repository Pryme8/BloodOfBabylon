# Where we stand next to Babylon Lite

Babylon Lite as of `83ecf81c`, 2026-12-24. ✅ whole, ⚡ in part, — not yet, 🚫 left out on purpose. The Lite column is Lite's own word for it, copied from its
[feature page](https://github.com/BabylonJS/Babylon-Lite/blob/master/docs/lite/02-feature-comparison.md); the `bob` column is ours.

`bash parity.sh` fetches Lite's page and fails when Lite has added, changed or dropped something this page does not know of. Whoever answers it adds the line
here, with an honest mark, and moves the commit above.

## How we follow

1. **Speed decides.** A feature comes over when it can be drawn at least as fast as Lite draws it. We take what it does, not how it does it.
2. **Off means free.** What a scene does not ask for adds no shader code, no buffer and no command.
3. **Measured, not felt.** Every feature says in the README what it costs, and the race must not get slower.

## Next, in this order

1. **Small gaps** listed below.

Waiting: Gaussian splatting. Not wanted: VR and AR, the `.babylon` format.

Not coming for now: culling on the graphics card. All of Blood's work on 100,000 boxes that all move, culling included, takes 1.0 ms, and their places have to be sent over anyway, so there is less than that to win.

Ahead of Lite already: weather and sky, bounced light, crowds of figures, shapes cut into chunks, bolts, fire and smoke by the ten thousand. Lite's sound is not on its page; ours is in `bob/sound.blood`.

## Rendering API

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| WebGPU | ✅ | ✅ |  |
| WebGL 2.0 | 🚫 | 🚫 | WebGPU only, as Lite |
| WebGL 1.0 | 🚫 | 🚫 | WebGPU only, as Lite |
| 4× MSAA | ✅ | ✅ |  |
| Depth / Stencil Buffer | ✅ | ⚡ | depth only |
| HDR Rendering | ✅ | ✅ | rg11b10ufloat where the card can draw to it |
| Tone Mapping | ✅ | ✅ |  |
| Exposure / Contrast | ✅ | ✅ | `air.exposure`, `film.contrast` |
| Canvas Resize Handling | ✅ | ✅ |  |
| Draw Call Counting | ✅ | ⚡ | `drawn`, `triangles` and the count of commands |
| EffectRenderer / EffectWrapper | ✅ | ⚡ | `film.own`: one effect, in the last pass, no chain of them |
| Fullscreen Effect Passes | ✅ | ⚡ | `film.own`, as part of the last pass |
| Effect RenderTarget Output | ✅ | — |  |
| Effect Texture Bindings | ✅ | ✅ | pictures and numbers of `film.own` |
| Frame-Graph RTT Material Override | ✅ | — |  |

## Materials

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| PBR Metallic-Roughness | ✅ | ✅ | the same GGX shading; what a surface is made of comes from its own WGSL |
| PBR Specular-Glossiness | ✅ | ✅ |  |
| Standard Material (Blinn-Phong) | ✅ | — |  |
| Mesh Vertex Colors | ✅ | ✅ | `Wrap.tint`, as `s.tint` in a material |
| Background Material | ✅ | ✅ | `bob.fading`, and the sky behind it |
| Normal Mapping | ✅ | ✅ | needs no tangents |
| Emissive Textures | ✅ | ✅ |  |
| Occlusion (AO) Maps | ✅ | ✅ | also from a second set of places |
| Metallic Reflectance Map | ✅ | ✅ | `tone` |
| Specular Anti-Aliasing | ✅ | ✅ | `scene.calm` |
| Alpha Blend / Alpha Test | ✅ | ✅ | `Cover.Glass`, sorted copy by copy; `Cover.Cut`, smooth at the edges |
| Double-Sided Rendering | ✅ | ✅ | `both` in `sheer_material` |
| Opacity Textures | ✅ | ✅ | the alpha of a glTF colour picture, or `cover` |
| Bump / Height Mapping | ✅ | ✅ | `Model.deepen`: heights with depth to them |
| Lightmap Textures | ✅ | ✅ | `Model.bake` |
| Ambient Textures | ✅ | ✅ | occlusion pictures of models, each with its strength |
| Reflection Textures | ✅ | ⚡ | the surroundings only |
| UV Scaling / Offset | ✅ | ✅ | as the glTF file says |
| UV2 Channel | ✅ | ✅ | `s.uv2` |
| Node Material | ✅ | — |  |
| Shader Material | ✅ | ✅ | every material is one |
| Material Plugins | ✅ | ⚡ | a layer (`coat`, `fuzz`, `grain`, `flesh`, …) is put in by naming it; not any code anywhere |
| Material Stencil | ✅ | ⚡ | what it is mostly for, outlines, with `Scene.mark`; no stencil of your own |
| PBR Clear Coat | ✅ | ✅ | with a roughness and a normal of its own |
| PBR Sheen | ✅ | ✅ |  |
| PBR Anisotropy | ✅ | ✅ |  |
| PBR Subsurface / Translucency | ✅ | ✅ | `flesh` in any material, and KHR_materials_diffuse_transmission; how thick a thing is comes from the sun's shadow picture, so none is asked for |
| Material Variants (KHR_materials_variants) | ✅ | ✅ | `Model.wear` for all copies, `Placed.wear` for one, while it runs |
| PBR Iridescence | ✅ | ✅ | `shimmer` |
| Grid Material | ✅ | ⚡ | a few lines of WGSL; none ready-made |

## Lights

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Hemispheric Light | ✅ | ✅ | `air.sky` and `air.ground` |
| Directional Light | ✅ | ✅ | `scene.sun`, and `Light.sun` for more, without shadows |
| Point Light | ✅ | ✅ | `Light.lamp` |
| Spot Light | ✅ | ✅ | `Light.spot` |
| Multi-Light (N lights) | ✅ | ✅ | up to 1024 in view, by tile and slice, so a pixel pays only for those that reach it |
| Per-Mesh Light Inclusion | ✅ | ✅ | `Scene.light_group` and `Light.only`: by material, up to 32 groups |
| Light Intensity / Color | ✅ | ✅ |  |
| Area Lights | ✅ | ✅ | `Light.panel` |

## Cameras

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Arc Rotate Camera | ✅ | ✅ | `Orbit` |
| Auto-Framing (fitToScene) | ✅ | ⚡ | `Orbit.fit` takes a ball |
| Free Camera | ✅ | ✅ | `Drift`; the page hands it keys and pointer |
| Geospatial Camera | ✅ | — |  |
| Orthographic Projection | ✅ | ⚡ | `Camera.flat`: a very long lens, within a degree of flat |
| Follow Camera | — | ⚡ | in `starter/`, a few lines |
| Universal Camera | — | — |  |
| VR / XR Camera | — | 🚫 |  |
| Device Orientation Camera | — | — |  |

## Mesh & Geometry

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Sphere | ✅ | ✅ | `ball` |
| Box | ✅ | ✅ | `block` |
| Torus | ✅ | ✅ | `torus` |
| Ground Plane | ✅ | ✅ | `Land.flat` |
| Ground from Heightmap | ✅ | ✅ | `Land`, with levels; from numbers, not from a picture |
| Thin Instances | ✅ | ✅ | every crowd, culled four planes at a time |
| Observable Transforms | ✅ | ⚡ | `Tree.moved` lists what moved in the last step; nobody is called |
| Transform Hierarchy | ✅ | ✅ | `Tree`: turret on tank, lamp on turret; only what moved is worked out |
| Clone Transform Node | ✅ | ✅ | `Tree.again`, with everything that hangs on it |
| Cylinder | ✅ | ✅ | `tube` |
| Plane | ✅ | ✅ | `plane` |
| Disc / Ring | ✅ | ✅ | `disc`; no part of a circle |
| Polyhedra | ✅ | ✅ | `gem`: 4, 8 or 20 faces; `dodeca`, `prism` |
| Ribbon / Tube / Extrude | ✅ | ✅ | `ribbon`, `pipe`, `extrude`, `sweep`; also `lathe` |
| CSG / CSG2 (Boolean Ops) | ✅ | ✅ | `join`, `cut`, `common` |
| Instanced Meshes | 🚫 | 🚫 | crowds instead, as Lite |

## Skeleton & Animation

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Skeletal Animation | ✅ | ✅ | dual quaternions, 40,000 figures |
| 4-Bone Skinning | ✅ | ✅ |  |
| 8-Bone Skinning | ✅ | ✅ | only shapes that have more than four pay for it |
| Morph Targets | ✅ | ✅ | only corners that move are sent; normals too, no tangents |
| Animation Groups | ✅ | ⚡ | `Scene.act`, `Troupe.act`: start, speed, loop |
| Linear Interpolation | ✅ | ✅ | moves are worked out once, 16 bytes a copy a frame |
| Step Interpolation | ✅ | ✅ |  |
| Cubic Spline | ✅ | ✅ |  |
| Deterministic Seek | ✅ | ✅ | everything follows from the time given |
| Animation Blending | ✅ | ✅ | one move into the next; `Body.added` lays one over another |
| Animation Masking | ✅ | ⚡ | `Scene.over`: one part of the body at a time, from a bone outwards |
| Animation Events | — | — |  |
| Animation Weights | ✅ | ✅ | `Actor.added`: one move laid over another by a share |
| Vertex Animation Textures (VAT) | ✅ | ✅ | all moves are played this way |

## Environment & IBL

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Babylon .env Files | ✅ | ✅ | `Around.read` |
| HDR Panoramas (.hdr) | ✅ | ✅ | `Around.read`; blurred on the graphics card as the page loads |
| Image-Based Lighting | ✅ | ✅ | from a picture, or from the simulated sky |
| BRDF Lookup Table | ✅ | 🚫 | a short formula instead, which saves a look into a picture |
| Spherical Harmonics | ✅ | ✅ | second order from a picture; first from the simulated sky and for bounced light |
| DDS Cube Skybox | ✅ | — |  |
| Cubemap Skybox | ✅ | ✅ | `.env`, `.hdr`, or six pictures by `web/sky.js` |
| HDR Skybox | ✅ | ✅ | the same cube |
| Ground + Skybox Background | ✅ | ✅ | `bob.fading(near, far)` on a disc: shadows fall on it and it has no edge |
| Fog (Linear / Exp / Exp²) | ✅ | ⚡ | exponential, thinner with height |
| Environment Rotation | ✅ | ✅ | `around.turn`, set before start() |
| Environment Skybox Blur | ✅ | ✅ | `around.blur` |
| Reflection Probes | — | — |  |

## Shadows

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| ESM Shadows (Directional) | ✅ | — |  |
| Shadow Map Size Config | ✅ | ✅ | `scene.shade.pixels`; lamps have 512 a side |
| Shadow Bias / Darkness | ✅ | ✅ | `scene.shade.light`; the bias sets itself |
| Frustum Edge Falloff | ✅ | ✅ |  |
| PCF Shadows | ✅ | ✅ | sun, lamps and spotlights |
| Cascaded Shadow Maps | ✅ | ✅ | four, the two widest by turns |
| Point Light Shadows | ✅ | ✅ | six layers a lamp, drawn only when something in them changes |
| Spot Light Shadows | ✅ | ✅ | one layer each |
| Material-Aware Shadow Depth | ✅ | ✅ | bones, holes and faces with two sides |
| Contact Hardening Shadows | — | — |  |

## Loaders

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| glTF 2.0 / GLB | ✅ | ⚡ | `Model`: things that stand; `Actor`: characters with bones, moves and faces; .gltf with .bin too; Draco and meshopt |
| .babylon Format | ✅ | 🚫 |  |
| Environment .env | ✅ | ✅ |  |
| HDR Panorama .hdr | ✅ | ✅ |  |
| Skybox Cube Textures | ✅ | ✅ | the same |
| 2D Texture Loading | ✅ | ✅ | `Picture.image`, whatever the browser reads, smaller copies made on arrival |
| OBJ / MTL | — | — |  |
| STL | — | — |  |
| FBX | — | — |  |
| KTX1 Compressed Textures | ✅ | ⚡ | packed BC files of its own |
| KTX2 Textures | ✅ | ⚡ | the Basis kinds, ETC1S and UASTC |
| Basis Universal (.basis) | ✅ | — |  |

## glTF 2.0 Extensions (Khronos + vendor)

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| KHR_materials_pbrSpecularGlossiness | ✅ | ✅ |  |
| KHR_materials_variants | ✅ | ✅ | `Model.wear`, `Placed.wear` |
| KHR_materials_unlit | ✅ | ✅ |  |
| KHR_materials_clearcoat | ✅ | ✅ |  |
| KHR_materials_sheen | ✅ | ✅ | lamps light it as they do plain cloth |
| KHR_materials_anisotropy | ✅ | ✅ | the sun and the surroundings; lamps shine round |
| KHR_materials_volume | ✅ | ✅ | with `scene.bends` |
| KHR_materials_transmission | ✅ | ✅ | with `scene.bends`; else as plain glass |
| KHR_materials_ior | ✅ | ✅ | as shine, and as bend with `scene.bends` |
| KHR_materials_specular | ✅ | ✅ |  |
| KHR_materials_iridescence | ✅ | ✅ |  |
| KHR_materials_emissive_strength | ✅ | ✅ |  |
| KHR_materials_dispersion | ✅ | ✅ | with `scene.bends` |
| KHR_lights_punctual | ✅ | ✅ | lamps and spotlights; the first directional light is handed over as `sun` |
| KHR_texture_transform | ✅ | ✅ |  |
| KHR_texture_basisu | ✅ | ✅ |  |
| KHR_draco_mesh_compression | ✅ | ✅ | made plain once, on loading |
| KHR_mesh_quantization | ✅ | ✅ |  |
| KHR_animation_pointer | ✅ | ✅ | `Placed.animate`: colour, rough, metal, glow, where pictures lie, visibility |
| KHR_node_visibility | ✅ | ✅ | `Placed.show`, for each copy |
| KHR_audio / KHR_audio_emitter | — | — |  |
| KHR_xmp_json_ld | ✅ | ✅ | `Tags.about` |
| EXT_mesh_gpu_instancing | ✅ | ✅ | each copy is an ordinary one |
| EXT_meshopt_compression | ✅ | ✅ | made plain once, on loading |
| EXT_texture_webp | ✅ | ✅ |  |
| EXT_texture_avif | — | — |  |
| EXT_lights_image_based | ⚡ | — |  |
| MSFT_lod | — | — |  |
| MSFT_minecraftMesh | — | — |  |
| MSFT_audio_emitter | — | — |  |
| ExtrasAsMetadata | ✅ | ✅ | `Tags.read`: names, places and own properties of every node |

## Textures

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| 2D Textures | ✅ | ✅ |  |
| Cube Textures | ✅ | ⚡ | the surroundings only |
| Solid Color Textures | ✅ | ✅ | `Picture.plain` |
| GPU Mipmap Generation | ✅ | ✅ | for every picture that comes as an image |
| sRGB Handling | ✅ | ✅ | colour pictures by their kind, `Picture.image` |
| Sampler Configuration | ✅ | ⚡ | near or smooth, and what happens at the edge, as the glTF file says |
| InvertY Control | ✅ | ⚡ | `Picture.upended`; not for KTX2 |
| Procedural Textures | — | — |  |
| Video Textures | ⚡ | ✅ | `Picture.video` |
| Dynamic Textures | ✅ | ✅ | `Picture.live` and `game.paint` |
| Render Target Textures | ✅ | ⚡ | `Scene.view`: the scene from another camera |
| Multi-Render Targets | — | — |  |

## Math Utilities

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Vec3 / Vec4 | ✅ | ⚡ | `V3` |
| Mat4 (4×4 Matrix) | ✅ | ✅ | `undo` is the inverse |
| Quaternion | ✅ | ✅ | `Turn`; `toward` is slerp |
| Color3 / Color4 | ✅ | ⚡ | `V3` |
| ObservableVec3 | ✅ | — |  |
| LH Column-Major Layout | ✅ | ✅ |  |
| High-Precision / Floating-Origin Matrices | ✅ | — |  |

## Architecture & Developer Experience

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| 100% Tree-Shakable | ✅ | ✅ | what is not called is not compiled; shaders for what is off are not written |
| Minimal Bundle Size | ✅ | ✅ | see the race |
| Zero Side Effects | ✅ | ✅ | no capabilities at all: `caps: []` |
| One-Way Data Ownership | ✅ | ✅ | kept by the compiler |
| Materials Own Shaders | ✅ | ✅ |  |
| TypeScript | ✅ | 🚫 | Blood |
| Vite Native | ✅ | 🚫 | Blood |
| Familiar BJS-like API | ✅ | ⚡ | the ideas, not the names |
| Hot Material Swap | ✅ | ✅ | `scene.dress`, among those a crowd `may_wear`; any other by `scene.renew` |
| Dispose / Cleanup | ✅ | ✅ | `scene.renew`: what is not in the scene is let go of |
| GPU Frame Timer | ✅ | ✅ | by pass, in `run.stats` |
| Multi-Canvas / Multi-Scene | ✅ | — |  |

## Advanced Features

| Feature | Lite | bob | Notes |
| --- | :-: | :-: | --- |
| Physics Engine | ⚡ | ✅ | [Bloodbox](https://github.com/Pryme8/Bloodbox): hulls, meshes, joints, cars, walkers, films; `bob/falls.blood` makes a `Land` solid and lets figures fall |
| Particle System | ⚡ | ✅ | `Spray`: worked out on the graphics card, a million at once |
| Post-Processing Pipeline | ✅ | ⚡ | film, corners, glare |
| GUI (2D / 3D UI) | — | ⚡ | panels, icons, bars, buttons, lists that scroll, groups, pointer and keys |
| Sprites / SpriteManager | ⚡ | ⚡ | icons in panels, on the screen and in the world, that stand or play |
| Gaussian Splatting | ✅ | — |  |
| Octree / Frustum Culling | ⚡ | ✅ | all copies, every frame, in Blood; also for each shadow square |
| Level of Detail (LOD) | ⚡ | ✅ | any count of levels, without a pop; `thin()` makes them by itself |
| Ray Casting / Picking | ✅ | ✅ | `Scene.first`, and `Scene.first_body`, which names the bone |
| WebXR / VR / AR | ⚡ | 🚫 |  |
| Glow / Highlight Layer | ⚡ | ✅ | glare with `effects.on`, outlines with `marks` |
| Screen-Space Reflections | ⚡ | ✅ | `scene.echo` |
| SSAO | ✅ | ✅ | `scene.corners` |
| Lens Flare | — | — |  |
| Volumetric Light Scattering | — | — |  |
| Decals | — | — |  |
| Solid Particle System | — | — |  |
| Fluid Rendering | — | — |  |
| Bones IK | — | — |  |
| Navigation Mesh | ⚡ | ✅ | `Paths`, `Flow`, `Herd`: paths, fields for crowds, walkers that keep apart, gates that shut, jumps and ladders |
| Device Lost Recovery | ✅ | ✅ | `scene.again`; the game keeps its state |
| OffscreenCanvas / Worker Rendering | ✅ | — |  |
| Text Rendering | ✅ | ✅ | `scene.words`: distance fields, any fonts, tags in the text, one draw |
| Gizmos | ✅ | ⚡ | `Gizmo`: moving, turning, sizing, with steps, along the world or the thing; one size for all three ways, as everything here has |
| Geometry Buffer Renderer | ✅ | — |  |
| Large World Rendering (Floating Origin) | ✅ | — |  |
| Scene Optimizer | — | — |  |
| Asset Manager | — | — |  |
| Scene Serialization | — | — |  |
