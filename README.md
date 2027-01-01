# Blood of Babylon

`bob` for short. A WebGPU engine for the browser, written in [Blood](https://blood-lang.org). It borrows the ideas that make Babylon.js pleasant to
use (scenes, cameras, meshes, instances, materials, lights, shadows) and is written fresh for Blood. It is not a port, and it is not made or
endorsed by the Babylon.js team.

![A street of 120 gateways, drawn by this engine in the browser](pictures/street.jpg)

> **This is early.** The numbers below come from one computer, one graphics card and one browser. We have not run it on other machines yet, and
> there is a lot of research still to do. Please don't quote them as a general result. So far, though, it looks pretty promising.

What it has today: flat and smooth shapes, one sun with shadows near and far, a thousand lamps and spotlights in view, glass and cut-outs, soft shadows in corners, bounced light, a sky with weather, crowds of instances and of figures on bones, levels of detail that change without a pop, packed textures, characters from files with faces that move, sparks and smoke by the million, text in any font, and your own materials in WGSL. What it lacks:
sprites, some glTF materials, and much else Babylon.js has had for years. [PARITY.md](PARITY.md) holds it against Babylon Lite line by line.

## How it fits together
- `bob/` is the package. It decides everything: what to make, what to draw, in what order. It never calls the browser.
- `web/bob.js` is a small player. It makes what Blood asks for and plays back the list of commands Blood writes each frame.
- `demo/` holds the scenes on this page, and whatever they need that is not drawing: who shoots at whom, what a shot hits, how a wall falls. The engine only draws.
- `parity/` tells when Babylon Lite has moved and [PARITY.md](PARITY.md) has not: `bash parity.sh ../Babylon-Lite`.
- `race/` draws one scene with this engine and the same scene with Babylon.js and Babylon Lite, and times them all.

Blood runs as WebAssembly on one thread in the browser.

## The race
Boxes on a plain, every one moving every frame, one sun with a 2048 shadow map, 1280 x 720, four samples a pixel.

![The same boxes in Blood of Babylon, Babylon Lite and Babylon.js](pictures/race.jpg)

*Left to right: Blood of Babylon, Babylon Lite, Babylon.js. The boxes stand in the same places; each engine shades them its own way.*

Milliseconds a frame, less is better. Each figure is the middle of 200 frames; a range covers all the runs we made (two to six each).

**100,000 boxes**

| | graphics card | processor, all | moving the boxes | the engine's own part |
|---|---|---|---|---|
| Blood of Babylon | **0.46 to 0.52** | **2.5 to 3.0** | **0.8 to 1.0** | 1.7 to 2.0 |
| Babylon Lite 1.27, thin instances | 0.84 to 0.88 | 6.1 to 8.6 | 4.9 to 7.3 | 0.8 to 1.3 |
| Babylon Lite 1.27, culling on the card | 0.76 to 1.30 | 6.6 to 8.9 | 5.9 to 7.4 | 0.7 to 1.5 |
| Babylon.js 9.40, thin instances | 0.79 to 1.70 | 7.2 to 7.8 | 6.8 to 7.1 | **0.4 to 0.7** |

**20,000 boxes**

| | graphics card | processor, all |
|---|---|---|
| Blood of Babylon | **0.13** | **1.1 to 1.3** |
| Babylon Lite 1.27, thin instances | 0.20 to 0.29 | 2.0 to 2.4 |
| Babylon Lite 1.27, culling on the card | 0.20 | 2.1 |
| Babylon.js 9.40, thin instances | 0.20 | 2.1 to 2.9 |
| Babylon.js 9.40, an InstancedMesh for each box | 0.20 | 98 to 111 |

Chrome 156, an NVIDIA Blackwell card, Windows 11, 2026-12-30.

Read it with care:
- It is one scene, chosen by the people who wrote this engine, and we know our own engine better than we know theirs.
- Most of the processor win is the game's own sums, done four at a time in WebAssembly against plain JavaScript loops. In the engine's own part
  Babylon does less and is quicker: it uploads everything, while this engine first throws out what can't be seen.
- Much of the graphics card win comes from flat faces sharing corners, so a box has 8 and not 24. Smooth shapes gain
  less from that, and we have not raced any yet.
- Every engine had slow spells, and two of the Babylon runs came out up to twice as slow as the rest. Other programs share this card, and we have
  not pinned the cause down, so compare the low ends of the ranges.
- Browsers round graphics card times to steps of about 0.07 ms.

To download, compressed: 46 KB for this engine and the scene, 133 KB for the same scene in Babylon Lite, 2 MB for the whole of Babylon.js.

## Flat and smooth
![The same four shapes with flat faces in front and smoothed behind](pictures/shapes.jpg)

A mesh says which it is by its normals: the same on all three corners of every face means flat, anything else means smooth, and corners with different
normals at one place make a hard edge, like the rims of the tubes. `bob.smooth(corners, crease)` works normals out for shapes that come without them.
5,000 balls of 528 triangles take about **0.39 ms** on the graphics card either way.

**More shapes:** `ribbon` through rows of points, `extrude` for an outline carried along a path, with lids or closed to a ring, `sweep` for the same with a size and a turn at each point, `lathe` for a profile turned round an axis, `prism` and `dodeca`. **One shape from others:** `join(a, b)`, `cut(a, b)` for the first without the second, `common(a, b)` for what is in both, of closed shapes; for building at the start, not every frame: two balls of 960 triangles take 37 ms. A sharp bend thins what is carried along it. See `?lights=forms`.

**A camera that flies:** `bob.Drift.new(at, 6.0)`, then `look` with the pointer, `steer` with the keys and `step(dt, scene.camera)` every frame; it starts and stops softly, the same at any frame rate.

## Shadows, near and far
![A city of plain blocks two kilometres deep, with shadows across the whole avenue](pictures/city.jpg)

`scene.shadows = 1600.0` lets shadows reach 1,600 m. Four shadow pictures of 2048 pixels, each covering a wider square than the last by the same factor, blend
into one another, the usual cascades. The two widest are drawn in turn, one a frame, so far shadows of moving things run up to two frames late. In this city of about
3,000 blocks that costs **0.035 ms** more on the graphics card than shadows close by only (0.054 to 0.089 ms a frame, at 1280 x 720). Left at 0, there is one square as before.

## Bounced light
![A yard with a red and a green wall and a covered walk: on the left with one flat light from the sky, on the right with bounced light](pictures/bounce.jpg)

Left: the same light from sky and ground everywhere. Right: `scene.bounce = 0.25`. Light bounces off things in their own colours, covered places go dark,
and anything that glows lights what is near it. It needs nothing baked and no extra data: every frame one of five nested boxes of cells round the camera is
drawn afresh with the scene's own materials, and points in it look about through the cells. The number is the size of the finest cells in metres.

- **Cost:** about **0.18 ms** more a frame in this yard at 1280 x 720 (0.04 to 0.22 ms), and **0.16 ms** in the street below at 1920 x 1080 (0.43 to 0.59 ms).
- **How right it is:** against a brute-force picture of this yard, where the sun does not reach, the light is off by 15% on average and 5% too bright in all;
  the flat light on the left is off by 49% and a third too dark. About 4 points of either figure are noise in the brute-force picture. One scene, one view.
- **Limits:** a change of light takes about a second to settle. Things thinner than a cell can let light through or go missing. Dark rims show at the foot of
  some walls. Past the widest box, 512 cells across, the flat light takes over.

Grids of light probes are an established method (Majercik and others, 2019); so are nested grids round the camera.

## A sky with weather
![Four skies over the block city: ice clouds on a calm day, a tornado under a storm, a dust front rolling in, and lightning from cloud to cloud](pictures/sky.jpg)

`scene.weather.on = true` puts a simulated atmosphere over the scene, in a box 24 km wide and 12 km high that repeats sideways. Air is pushed about by warmth, pressure and wind; the water, dust and rain it carries make the picture. The sky then lights the scene: its colour is the fill light and the haze, and its clouds throw shadows.

- **Clouds.** Cumulus, towers with anvils (cumulonimbus), stratus, stratocumulus and nimbostratus are part of the simulation. The thin ones, altostratus, altocumulus, cirrocumulus, cirrostratus with its ring round the sun, and cirrus, are sheets at their own heights. `Mood` says how much there is of each.
- **Changing weather.** With `volatile` above 0 the sky goes round calm, building, storm, clearing and dust, and every region is at its own point of the round, so fronts roll through.
- **Lightning** inside a cloud, to the ground, or crawling from cloud to cloud. It lights the clouds from within and the scene below. `strike_at` calls it down where you want it.
- **`strange`** adds what Earth does not have: rivers of wind at six heights that sweep lanes clear and roll up cloud along their rims, corkscrew storms, and mother-of-pearl edges near the sun. `pale` sets the colour the air scatters.
- **Tornadoes** are vortices that wind the cloud round themselves and draw it down. One brews under a storm, feels its way to the ground, wanders for a minute or so, thins to a rope and tears. About a quarter never reach the ground. None comes nearer than 4 km.
- **Dust and rain** reach the ground. A dust front rolls down the street, swallows you and passes; rain falls from thick cloud, seen from afar as curtains and close by as mist and drops.

### Flying through it
![A tornado, a rain shaft over a city, the inside of a storm, the view from above the clouds, a dust storm in the street, and rain](pictures/air.jpg)

`scene.weather.flying = true` draws the clouds afresh every frame from where the camera is, at half size and smoothed over time, so they can be flown through. `fly_out` is a ready-made shot from the street past a tornado, through the storm and out above it: see `?sky=flight`.

From the ground the work is spread over 16 frames, and what you see fades from the last whole picture of the sky to the newest. On our one test machine, at 1920 x 1080 the sky takes about 1 ms a frame, dust or rain close by up to 0.4 ms more, and flying about 3 ms (up to 6 ms while other programs were using the graphics card). `weather.close = false` leaves out what is drawn round the camera and saves its memory.

What it does not do yet: rain does not wet the ground or make puddles, wind and tornadoes do not move or break anything, and fine patterns can show in dust near the horizon.

## Bolts, fire, smoke and light by the ten thousand
![A demo: 40,000 blocks firing under a storm, the same from the ground, the same by day, and a beam, a ball of light and rockets reaching a block](pictures/battle.jpg)

```blood
scene.effects.on = true                                       // before start()
let spark = scene.effect(bob.Effect { strength: 7.0, long: 9.0, thick: 0.03, blast: 0.3, sparks: 7.0, light_reach: 3.0, speed: 430.0 })
let seconds = scene.play(spark, from, to, 1.0)
```

An effect is a flash where it begins, a bolt that flies and a burst where it ends; leave out what you don't want, and it is only smoke, only dust or only a flash. One that is played is a record of 48 bytes, written once; `play` returns how long it takes to arrive. From then on the graphics card works out from the time alone what each looks like: flash, bolt, trail, sparks, fire, smoke and light. `demo/weapons.blood` has six to look at.

- **Light.** Every flash, bolt and blast lights the ground, walls and smoke round it. The lights are drawn from above into two maps, a fine one round the camera and a wide one, that also hold where each light is and how high it hangs. A surface reads the maps, not a list, so it does not matter to it how many lights there are.
- **Smoke and fire** are drawn at half size, without sorting, and laid back with edges kept.
- **Glare** round everything bright comes with it, `effects.glare` says how much.
- **When nothing plays** all of it but the glare stops.

**Cost:** 40,000 blocks firing 13,600 shots a second (about 16,600 bolts and sparks, 9,900 puffs of smoke and 12,200 lights in one frame) add about 0.5 ms to a frame at 1920 x 1080, by the clock, on our one test machine. Five times as many add 1.2 to 2 ms. The demo's own part in Blood, choosing who fires at what, is about 0.1 ms.

**Limits:** light goes through walls, since the maps are seen from above. Where lamps hang above each other a surface gets their mean height. Smoke always lies over bolts, also over those in front of it. Effects end where they are told to: finding what stands in the way is up to the program.

See `?battle=plain` and `?battle=storm`.

### Bubbles that glow

```blood
s.effects.bubbles = true                                      // before start()
s.effects.domes.push(bob.Dome.new(at, 20.0, 40.0, bob.v3(0.25, 0.55, 1.0)))
s.effects.domes[0].ripple(place, s.time, 6.0)                 // a flare there, and waves that run out over it
```

Hardly there until something touches it. `colour`, `rim` and `flash` can change every frame, at most 16 show, and each remembers its last eight ripples. All of them are one draw. No demo of their own yet.

## Crowds on bones
![Seven moves of a jointed figure, and 40,000 of them fighting, seen close up, from above and over a shoulder](pictures/people.jpg)

```
let body = s.body(move moves)                 // bones, and every move worked out once
s.tie(mesh, ties)                             // which bones each corner follows
let men = s.figure(levels, body, 40000, true) // like kind(), with levels of detail
s.act(men, 7, RUNS, 1.0, 0.3)                 // number 7 breaks into a run over 0.3 seconds
let hand = s.point_on(men, 7, HAND, tip)      // where a point on a bone is right now
```

Every copy is in the middle of its own move, at its own speed, and fades from one move into the next. The moves lie on the graphics card as rows of frames; a copy only says which frame it is at, 16 bytes. Corners go by dual quaternions, so a bent elbow keeps its thickness. Shadows and the light of effects follow the bent shape, and a material still sees the shape at rest, so paint stays where it was put.

**From a file.** `Gltf.read` takes a glTF file in one piece (`.glb`) and gives the bones, the ties and the moves. Moves may come from other files with the same bone names, and one that loops is kept in place and tells its speed over the ground.

**Cost:** in the demo, 40,000 figures that each decide for themselves, move, shoot and fall, 10,000 of them in view at 1920 x 1080: 3 to 4 ms in Blood, 1.2 to 1.7 ms playing the commands back, and about 1.3 ms on the graphics card by its own timers. With 10,000 figures it is 0.9, 0.5 and 0.5 ms. All on our one test machine, with other programs running.

**Limits:** bones turn and shift but do not stretch, 256 at most. Bounced light reaches the figures but they give none. Feet do not feel for uneven ground.

See `?battle=moves` and `?battle=people`. The figures are made from nothing in `demo/people.blood`.

## Models

```blood
let m = bob.Model.read(file, "house.glb")?                    // the file's bytes, and where the page fetches it
let houses = scene.model(move m, 100, .Still, true)           // room for a hundred, before start()
let first = houses.stand(mut scene, bob.Inst { .. })          // `shift` moves one, for crowds that are .Moving
```

`Model` (`bob/model.blood`) reads glTF 2.0 files in one piece: shapes, nodes, materials with their pictures (PNG, JPEG, WebP), normal maps without tangents, cut-outs and glass, colours on corners, lamps. Every
material becomes a shader of its own with its numbers written into it, and parts that share shape and material are one draw, however many copies stand. Places in pictures travel in a stream of their own that only shapes with pictures have.
A hundred copies of a small house of 141,802 triangles, 12.6 million triangles in view, with four shadow squares: 4.1 ms on the graphics card, 2.3 of them for shadows, and 0.2 ms in Blood. Try `demo/index.html?model=your.glb`.

**Materials that move:** a file's animations of colours, roughness, metal, glow and of where pictures lie (KHR_animation_pointer) play with `placed.animate(scene, "pulse", scene.time)` every frame, `""` for all in `placed.moves`: water that runs, signs that blink. Such a material sends 208 bytes in a frame in which it changes; the others are what they were. All copies move together, and characters (`Actor`) do not have this yet.

`bob.Model.read_all` also reads what the file itself hides (KHR_node_visibility), for `placed.show` to bring out. A model that changes keeps every copy once in the list of each look, seen in one of them, so leave `changes` off where nothing does.

**Limits:** Figures on a skin stand as they rest; `Actor` moves them. `left_out` says how many shapes were not read.

For a wood or a heap of props, `m.thin()` before `scene.model` works out coarser levels, each with a third of the triangles. A `.gltf` with its `.bin` is put into one piece on the way in.

**Squeezed files** load as they are: shapes by Draco or meshopt, and KTX2 pictures (ETC1S and UASTC), which stay squeezed on the graphics card. `web/unpack.js` makes them plain once, before Blood sees them, and a page that has none fetches no decoder. A character of 0.8 MB took 17 ms, once its decoder was there. The decoder for KTX2 is large, 1.5 MB. KTX2 pictures without smaller copies of their own, or with sides that are no multiple of four, take as much room on the card as a PNG.

### Lacquer, velvet, brushed metal
glTF's clearcoat, sheen, anisotropy, iridescence, specular colour and the older specular-glossiness are read. Each is code in the shader only of a material that has it, and a material of your own gets one by declaring its variable, see `bob/layers.blood`. Before `scene.model`:

```blood
m.wear("night")                                              // one of the looks in m.variants, for all copies
m.changes = true                                             // or each copy changes later: placed.wear(scene, copy, "night"), placed.show(scene, copy, "helmet", false)
m.deepen(0, bob.Picture.image("bricks_height.png", 0, 0, false), 0.05)   // paint 0 goes 5 cm down where the picture is black
m.bake(1, bob.Picture.image("light.png", 0, 0, true), true, 1.0, 1.0)    // light worked out beforehand, instead of that from all round
m.screen(2, bob.Picture.video("film.webm"), 1.0)             // a screen; Picture.live is one the page paints: game.paint("map", canvas)
```

### The scene in a picture
```blood
let (monitor, picture) = scene.view("cellar", 512, 512, camera, 2)       // before start(); drawn every second frame
m.screen(0, picture, 1.0)
scene.views[monitor].camera = other
```
A view is drawn at the size of its own picture, so a small one costs little, and one that looks at the ground near the main camera takes the sun's shadows over from there; leave `on` false while nobody sees it. It has no weather in the air, no fire and no text on the glass.

## Characters

```blood
let a = bob.Actor.read(file, "hero.glb")?
a.learn(moves)?                                        // moves of another file, by the names of the bones
a.thin()                                               // coarser levels for those far off
let cast = scene.troupe(move a, 100, true)             // room for a hundred, before start()
let hero = cast.stand(mut scene, bob.Inst { .. })
cast.act(mut scene, hero, RUN, 1.0, 0.2)               // run, over 0.2 seconds
cast.over(mut scene, hero, 0, WAVE, 1.0, 0.2)          // and wave: only the part of the body named before start()
```

`actor.added("limping walk", "walk", "limp", 1.0, .None)`, before the actor goes into the scene, lays one move over another and makes a third of them, which costs no more to play than any other. A corner may follow up to eight bones; a thousand figures of which every corner has more than four take 3.2 ms a frame instead of 2.4, and others pay nothing.

`Actor` (`bob/actor.blood`) takes the whole character: every shape, bones, moves, and the faces it can pull (morph targets). Faces are moves too: a corner costs something only if a face moves it. `Scene.first_body` finds which figure a line hits, and at which bone.

**Cost:** a thousand characters of the kind avatar makers give out, each with its own move, 1280 x 720, with shadows: 2.5 ms on the graphics card and 0.5 ms in Blood. Without `thin()` it is 12.3 ms. Try `demo/index.html?actor=your.glb&moves=moves.glb&n=100`.

**Limits:** 256 bones, four to a corner. One other part of the body at a time. Moves from another file bring their turns, not their shifts, but for the topmost bone.

## Sparks, smoke, snow

```blood
let fire = scene.spray(bob.flames())                                  // or a Spray of your own, before start()
let torch = scene.pour(fire, at, up)                                  // goes on until stop(torch)
let _ = scene.burst(sparks, at, up, 200)                              // once
```

Ready-made: `sparks flames smoke dust glimmer snow drops`. Where a grain is follows from its number and the time, so nothing is stored or moved from frame to frame, and Blood only says where the sources are. A grain can have a picture, or WGSL of its own. They fade where they meet the ground and are lit by nothing.

**Cost:** a million grains 0.39 ms on the graphics card and 0.1 ms in Blood, small ones that cover little; large smoke close to the eye costs by the pixels it covers. See `?lights=grains&n=1000000`.

**Limits:** grains do not hit things, but for one level floor. `sprays.grains` bounds how many are drawn; the farthest sources go without.

## Text
Ask for fonts among the files of the page, `{ font: 'system-ui' }` or `{ font: ['Georgia', { name: 'Orbitron', url: 'orbitron.woff2' }] }`, and hand them over with `scene.fonts(bob.Fonts.read(bytes)?)`. Then:

```blood
let score = scene.words.add(bob.Text { bold: true, edge: 0.1, ..bob.on_screen(0.02, 0.02, 48.0) }, "0")
scene.words.set_text(score, "Got <b>3</b> <color=#ffcc00>gold</color>")
scene.words.set_colour(score, bob.v3(1.0, 0.3, 0.2))

let name = scene.words.add(bob.over(at, 28.0), bob.untagged(player))
scene.words.follow(name, kind, copy, .Some(HEAD))      // goes along with a bone; `off` says how far above
```

A label is made once with what it is like and stays; `scene.words` keeps them all, with a getter and a setter for each property. **Where:** `on_screen`, `over` a place at the same size on the screen, `facing` the camera, `upright`, which only turns round, or a `sign`; `through` says whether things hide it. **Tags** go over what the label says itself, for a few words: `<b> <i> <u> <s> <color=> <size=> <font=> <cover=> <edge=> <icon=> <wave> <shake>`.

Letters are drawn from distances to their edge, so they are sharp at any size. All fonts, bold and slanted ones too, share one picture: all text is one draw for what lies over the picture and one for what is in the world.

**Cost:** what rests costs nothing. 1,000 labels of three styles that all move, every frame: 0.3 ms in Blood, 0.3 ms to send, 0.07 ms on the graphics card; 10,000: 2.4, 1.4 and 0.07. Making a font takes about 0.4 s while the page loads; `styles: 1` makes only the plain one.

**Limits:** no right-to-left or joined scripts, no emoji, and only letters asked for: western Europe, and what `also` names. `words.letters` and `words.tones` bound how much there is; `words.lost` says what found no room. See `?lights=words&n=1000`.

### Bars of health, icons, buttons
Icons come with the fonts, `{ font: 'system-ui', icons: ['skull.png', { name: 'heart', url: 'heart.svg' }] }`, and all share one picture. A **panel** is a label without letters: a backing, a button, an icon, a bar.

```blood
let back = scene.words.add_panel(bob.Text { cover: 0.7, live: true, ..bob.over(at, 1.0) }, bob.Panel { wide: 150.0, tall: 42.0, round: 8.0 })
let skull = scene.words.add_panel(bob.Text { dx: -56.0, dy: -7.0, layer: 1, ..bob.over(at, 1.0) }, bob.Panel { wide: 28.0, tall: 28.0, icon: scene.words.icon("skull") })
let bar = scene.words.add_panel(bob.Text { dx: -36.0, dy: -7.0, side: 0.0, layer: 1, ..bob.over(at, 1.0) }, bob.Panel { wide: 104.0, tall: 10.0, round: 5.0, empty_cover: 1.0 })
scene.words.join(skull, back)                            // they stand where the backing does, are hidden with it and go with it
scene.words.join(bar, back)
scene.words.follow(back, kind, copy, .Some(HEAD))        // so the whole group follows a head
scene.words.set_fill(bar, health)
```

`way: .Round` empties like a clock, for cooldowns; `slice` keeps the rim of a frame its size while the rest stretches. An icon that is a sheet of pictures plays with `strip: .Some(bob.Strip { across: 4, down: 2, rate: 12.0 })`, over and over or `once`; `words.play(panel, scene.time)` begins it anew. The graphics card turns the pages, so it costs no more than one that stands still. Nearer groups lie over farther ones, unless `words.sorted` is off, and a group never gets between the parts of another.

**Pointer and keys:** hand them over with `scene.point(x, y, held, wheel)` and `scene.words.key(what, key)` whenever they change; `web/game.js` does if the game exports `<app>_point` and `<app>_key`. Then `words.events` says what became of labels that are `live`, on the screen or in the world: `In Out Move Down Up Click Wheel Focus Blur KeyDown KeyUp Typed`, and where on the label. A label that was pressed keeps the pointer until it is let go, for sliders and dragging.

**Cost:** panels, icons and letters are one draw together. 100 figures that move, each with a backing, a skull, a name and a bar: 0.1 ms in Blood, 0.1 to send; 1,000: 1.0 and 0.3; under 0.1 on the graphics card. A move of the pointer over 1,000 of them takes 0.07 ms. See `?lights=gui&n=100`.

**Lists that scroll:** a panel with `clip: true` shows what has joined it only inside of itself, and with `long` higher than the panel the wheel or a drag moves that. `words.set_scroll` does it from code. A row that was dragged along is not clicked.

**On top:** what is on the screen lies over labels of the world, and the pointer finds no label that stands behind a thing, unless it is drawn `through`. On a picture taller than wide, points are counted along its width, so text fits a phone held upright.

**Limits:** a clip is a rectangle; what is typed has a caret only if you write one.

## The finished picture, and cameras

`scene.film = bob.Film { contrast: 1.1, colour: 1.1, dim: 0.3 }` grades the picture; what is left alone costs nothing. `Camera.flat` sees without depth, for maps and isometric games. `Camera.ground` says where on the ground a click lands, `Camera.shown` where in the picture a place is.

**An effect of your own over the whole picture:** give `film.own` a material whose WGSL has `fn finish(uv: vec2f) -> vec3f` instead of a surface. `light_at(uv)` is the picture there, `light_round(uv)` the same between pixels. Its numbers and pictures work as for any material, so a flash of red is one number changed. It joins the last pass and adds none; text and buttons stay as they are. See `?model=...&more=131072`.

```
let hurt = scene.material(bob.Material { wgsl: r#"@group(1) @binding(0) var<storage, read> dials: array<f32>;
    fn finish(uv: vec2f) -> vec3f { return mix(light_at(uv), vec3f(0.8, 0.0, 0.0), dials[0] * distance(uv, vec2f(0.5))); }"#, numbers: [[0.0]], pictures: [], sent: false })
scene.film.own = .Some(hurt)                                      // before start()
scene.materials[hurt].numbers[0][0] = 1.0                         // any time
scene.materials[hurt].sent = false
```

`scene.calm = true` before start() keeps the shine of bumpy surfaces and far edges from glittering.

## Light from a picture

```blood
scene.around = bob.Around.read(file, "street.env")?           // or an .hdr panorama; before start()
scene.around.turn = 1.2                                       // also `bright`, and `blur` for the sky alone
```

**Six pictures of a sky box** work too: ask play() for `{ sky: 'sky/dusk' }` among its `files`, for `sky/dusk_px.jpg`, `_nx`, `_py`, `_ny`, `_pz` and `_nz`, and give `Around.read` those bytes and the name `sky/0`. `web/sky.js` has the other ways to ask. Such pictures know nothing brighter than white: `bright` and `glow` help.

`Around` (`bob/around.blood`) lights a scene from a picture of its surroundings: Babylon's `.env` files or `.hdr` panoramas. Surfaces are lit by it from every side and mirror it as sharply as they are smooth, the sky shows it, haze and smoke take
its colour, and bounced light starts from it. Its numbers are written into the shaders. With a carbon wheel across the view the graphics card takes 0.13 ms with it and without it; its timer has steps of 0.07 ms. A panorama is blurred on the graphics card
while the page loads. Try `demo/index.html?model=your.glb&light=your.env`; `&more=1` adds bounced light, 2 the effects, 4 their bubbles.

**Limits:** one picture for the whole scene, fixed at start(). It throws no shadows: set `scene.sun` for those. A simulated sky goes before it.

## Things that hang on things

```blood
let t = bob.Tree.new()
let tank = t.add(.None, bob.Place { at: bob.v3(0.0, 0.5, 0.0) })
let turret = t.add(.Some(tank), bob.Place { at: bob.v3(0.0, 0.3, 0.0) })
t.wear(mut s, turret, domes, 0.2, 0.24, 0.12, 0.5)     // show it as a copy in that crowd; wear_kind for things with levels of detail
t.move_to(tank, place)                                 // the turret goes along
let other = t.again(mut s, tank)                       // another tank with all that hangs on it
t.hang(cup, .Some(hand))                               // picked up: it stays where it is and goes with the hand from now on
t.step(mut s)                                          // once a frame; only what moved is worked out, and `t.moved` says what did
```

What people wrote beside the shapes in a modelling program is read with `Tags`: where the players begin, which door a key opens. In Blender give an empty a custom property and tick
"Custom Properties" under Include when exporting; then `tags.with("spawn")` finds it, `tags.list[i].at` says where it stands, and `number`, `text`, `yes` and `numbers` read what it says.

`demo/?lights=toys` shows two such tanks, the second a copy of the first, and beside them wax, jade and leaves: `bob.flesh(0.35)` lets light 35 cm into a thing. On ground made of
`bob.fading(near, far)` shadows fall as on any other, but it fades into the sky and has no edge.

## Outlines, debug lines, handles

![One of each kind of thing with an outline: figures, wire, glass, a leaf](pictures/outlines.jpg)

```blood
s.marks.room = 16                                        // before start(); how many at once
s.lines.room = 600
...
s.unmark()                                               // every frame: what the pointer is on
if s.first(eye, way, 200.0) is .Some(f) { s.mark(f.crowd, f.copy, bob.v3(1.0, 0.7, 0.1)) }
s.line(a, b, red)                                        // lines last one frame; also arrow, ring, ball_lines, box_lines, axes
if g.touch(s.camera, x, y, wide, held) { tree.move_to(knot, g.at) }
g.draw(mut s)                                            // `let g = bob.Gizmo.new(place, .Move)`, or .Turn, or .Size
```
An outline follows bones, holes and levels of detail, is as wide far off as close by, and shows faintly through what stands before it (`Mark.through`, 0 for not at all). Lines are one draw, over
the finished picture. `demo/?lights=toys`: what the pointer is on lights up, and a click on a tank gives it handles.

**Cost:** two outlines and 28 lines: 0.006 ms on the graphics card at 1280 x 720, 0.05 ms at 3840 x 2160. Without `room` nothing, not even a shader.

## Glass, cut-outs and both sides of a face

```blood
let pane = scene.sheer_material(bob.glass(), .Glass, true)   // seen from both sides
let leaf = scene.sheer_material(my_leaf, .Cut, true)         // my_leaf also has: fn cover(s: Spot) -> f32
```

`cover` says how much is there, from 0 to 1. A **cut-out** is there where it passes one half; its edge is smooth, for the four samples of a pixel are written one by one, and
its shadow has the same holes. **Glass** is drawn after all that is solid, farthest copy first, whatever crowd it is in, and keeps its shine however thin it is. A solid material has
the very shader it had before, so the race runs as fast as ever. A yard of 10,000 panes, balls and glass boxes of three crowds, with leaves and fences between, 14,538 things in view: 0.3 ms on the
graphics card, 0.8 ms in Blood (`demo/index.html?glass=yard&n=10000`).

**Limits:** glass throws no shadow, gives no bounced light and does not bend what is behind it. Copies are sorted by their middles, not triangle by triangle. When crowds lie so mixed that they
would take more than 600 draws, the nearest keep their exact order and the rest are sorted in slices. Under a sky one flies in, glass takes the haze of what is behind it.

### Glass that bends

`scene.bends = true` before start() lets glass from a model show what is behind it as that glass would: bent by how thick it is and by its kind, smeared where it is rough, coloured by how far light goes in it, and split into colours if the file asks for that (transmission, volume, ior and dispersion in glTF). Left off, such glass is plainly see-through and costs no more than any other. See `?model=...&more=4096`.

Glass behind glass shows too: where they overlap the picture is put away once more, `scene.glimpses` times a frame at most, 2 unless you say otherwise; glass side by side costs nothing extra.

Fire, smoke, bolts, bubbles and text behind such glass show through it as well, and what stands before it does not. `bob.lens(1.5, 1.2)` is such a glass ready made, with how strongly it bends and how thick it is; give it to `sheer_material` as `.Glass`.

**Limits:** light that it bends in from outside the picture brings the colour of the open sky and ground, not the things that stand there. `scene.glimpses` is chosen before start().

**Cost**, whole frames by the clock at 1280 x 720 on our one test machine: six balls of such glass side by side 0.37 ms, no more than as plain glass; where they stand behind each other 0.48; three with a fire, lamps' shadows and text behind them 0.57, against 0.45 without the glass.

## Wet streets and polished floors
`scene.echo.smooth = 0.35` before `start()`: surfaces smoother than that mirror what stands on them, as the picture of the frame before showed it. About 0.1 ms on the graphics card at 1280×720 with a floor that fills half the picture; nothing when it is off. See `?model=your.glb&more=2048`.

**Limits:** what the picture does not show cannot be mirrored: the undersides and backs of things, and what is outside its edge. There the sky is shown instead. What moves is a frame behind.

## Lamps and spotlights

```
scene.lights.room = 256                                       // before start(); up to 1024, 0 for none
scene.lights.list.push(bob.Light.lamp(at, colour, 5.0))       // reaches five metres
scene.lights.list.push(bob.Light.spot(at, way, colour, 9.0, 0.5, 0.9))
```

**Only some things:** `scene.light_group(material, 2)` before start() puts what is made of that material into group 2, and a light with `only: 1 << 2` shines on nothing else; without either everything is lit by all. Shadows, fire and `scene.sun` know no groups.

The list may be as long as you like and change every frame. Blood throws out what reaches nothing in view, cuts the picture into 32 by 18 tiles and the way ahead into 64 slices, and a pixel only looks at the lights its tile and slice have in common.

**Cost:** 4,000 lights in the list, the nearest 1,024 of those in view drawn, a third of them spotlights that turn: 0.52 ms for the whole picture on the graphics card and 0.8 ms in Blood, at 1280 x 720 on our one test machine with other programs running. Without `room` nothing is added to any shader.

### Panels, and more than one sun

```blood
scene.lights.shapes = true                                                       // before start(); left off, neither is in any shader
scene.lights.list.push(bob.Light.panel(at, way, 4.0, 1.4, colour, 14.0))         // a window, a screen, a strip along the ceiling
scene.lights.list.push(bob.Light.sun(way, colour))                               // a moon, or light that fills the shade
```

A panel shines to one side, softer the larger it is, and shows as a panel in what is smooth. `roll` turns it round the way it looks. With `shade` it throws the shadows of a lamp in its middle. Suns of this kind throw none: the one that does is `scene.sun`. See `?model=...&more=8192`.

### Their shadows

```blood
scene.lights.shadows = 64                                     // layers, before start(): one a spotlight, six a lamp; 0 for none
scene.lights.list.push(bob.Light { shade: 0.1, ..bob.Light.lamp(at, colour, 8.0) })   // things throw them from 0.1 metres off the light on
```

The nearest lights that want shadows get the layers, 512 pixels wide each. A layer is drawn afresh only when something in it has moved, come or gone, or its light has: bodies count as moved when their clip reaches its next frame. Each layer holds
only the copies it can see, at the coarsest level that is wrong by less than one of its pixels. Holes in cut-outs let the light through.

**Cost**, at 1920 x 1080 with nine lamps and four spotlights over a yard, 58 layers: with 35 figures that move and spotlights that swing 0.46 ms for the whole picture on the graphics card, 0.33 without the lamps' shadows, and 0.1 ms in Blood. While nothing
moves no layer is drawn.

**Limits:** lamps give no bounced light. When more lights are in view than there is room for, the farthest go dark; those that get no layers shine without shadows. All layers drawn in one frame hold 16,384 copies together; what does not fit waits for the next.

See `?lights=night&n=4000`, `?lights=dark`, `?lights=still` and `?lights=bare`.

## Looking round, and what lies under the pointer

`Orbit` (`bob/orbit.blood`) goes round a place: `drag`, `zoom`, `pan`, `fit` to a ball, and `step` puts the camera there, along the same path at any frame rate. `scene.first(eye, camera.through(x, y, wide), far)` gives the first face under a place in the picture: which copy, which triangle, how far. Among the 4,000 things of the scene above that takes 25 microseconds. It does not see moving bodies.

## Shapes cut into chunks
![A demo: a wall bursting, its stones in the air, and what is left of the yard](pictures/walls.jpg)

```blood
let shards = bob.shatter(solids, points)                      // cut a shape once, one chunk round each point
```

`shatter` (`bob/shatter.blood`) cuts a shape made of plain solids into chunks, with an inside where it broke, and says which chunks touch and which stand on the ground. Tied to a body with a bone for each chunk, all broken copies together are one draw and each chunk keeps its paint. Cutting a wall into 180 chunks takes 40 ms, once. At most 256 chunks a shape.

What makes them break and how they fall is not the engine's business. `demo/rubble.blood` shows one way, with stones that let go when nothing holds them and pile up, and `demo/strike.blood` finds what a shot meets first: see `?battle=walls`.

## Loose heavy things

`Block` (`bob/tumble.blood`) is a box that flies, strikes the ground corner first, rolls and comes to rest on a side; at rest it costs nothing. `block.step(dt, spring, grip)`, then draw anything with `block.at` and `block.turn`; `block.knock` says how hard it struck, for dust and noise. Blocks do not feel each other, and the ground is flat at y = 0. `Gltf.apart` reads a file of separate pieces, each a bone of its own, so all of them together are one figure.

## Sound

`Mixer` (`bob/sound.blood`) mixes in Blood, on the browser's sound thread, in a second copy of your program: a slow picture never makes the sound stutter. `Ear` turns places into sound.

```
ear.follow(s.camera.eye, s.camera.ahead)
let _ = ear.say(thunder, place, 1.0, 60.0, 1.0, 0.0, 0.1)   // which, where, how loud, within how many metres at full, speed, seconds ago, echo
ear.stand(1, engine, place, 0.4, 20.0, 1.0, 0.0)            // one that goes on; call it as things move
ear.hush(false, 0.0, 0.3, 0.1, 2.0, 3.0)                    // what stands bows down for two seconds
```

- **Distance** is time as well as loudness: 343 metres a second, softer, and the high notes go first. Each ear gets it at its own moment.
- **96 at once.** When more are asked for, the softest gives way. It looks four thousandths of a second ahead, so the sum never goes past full.
- **`web/sound.js`** loads recordings, or lets the program make its own, and hands the rows over: `ears = await listen(wasm, app, list)`, then `ears.tell(rows)` each frame. Call it from a click, or the browser stays silent.
- **Sounds of a few bytes.** A recording's address may also name a sound in a `.club` file, which holds synthesised sounds as knobs and notes: `"sounds/machines.club#low-braam"`, with `:-5` for semitones, `:v2` for another take, `:left` or `:right` for one ear. `club.wasm` and, for Windows, `club.dll` lie beside the file and make them at the first start; after that they come from a cache. Twelve took 2.9 s the first time and 0.09 s after, on our one test machine.

**Cost:** about 0.15 ms for each 2.7 ms of sound with a full mix, on its own thread, on our one test machine. **Limits:** walls do not block sound, there is one echo for the whole world, and moving things do not change pitch by themselves. No demo of its own yet.

## Ground that is not flat

`Land` (`bob/land.blood`) is ground from heights on a grid, plus platforms (`Deck`) for the steep-sided things a grid cannot show: ramps, quays, bridge decks.

```
let land = bob.Land.new(-1240.0, -1024.0, 4.0, 641, heights)   // first corner, metres apart, heights to a row
let (first, many) = land.lay(mut s, paint, 64, [1, 4])          // tiles of 64 by 64; every height near by, every fourth far away
land.deck(bob.Deck { x0: -95.0, z0: 0.0, x1: 195.0, z1: 60.0, low: 22.0, high: 75.0 })
let y = land.at(x, z)                                           // how high one stands there
let n = land.up(x, z, 6.0)                                      // which way the ground faces, over six metres
let hit = land.meets(from, way, 500.0)                          // how far a line gets before it goes in, and the way the ground faces there
```

- **What you stand on is what you see.** `at` gives the height of the very triangles the finest tiles draw.
- **Each tile knows how wrong its coarse version is** and swaps when that would show, like everything else with levels. Its edges hang down a little, so no gap opens between neighbours.
- A `Block` still lands on height 0: take the ground's height off before `step` and put it back after.

## Finding the way

```blood
let ways = bob.Paths.from_land(land, 0.0, 0.0, 100.0, 100.0, walls, bob.Stride.new())     // or Paths.new(points, order, stride) from any triangles
let found = ways.path(from, to, mut corners)                    // one walker: the corners it goes by
ways.flow(goal, mut flow)                                       // many with one goal: every place knows the way there
let i = herd.add(ways, at, 0.28, 3.0)
herd.follow(i, 0)                                               // or herd.go(mut ways, i, to) for a goal of its own
herd.step(mut ways, flows, dt)                                  // read herd.at, herd.speed, herd.arrived
ways.block(bob.Area.rect(29.0, 12.0, 31.0, 18.0))               // a gate shuts; ways.free opens it. Then flow again
```

It finds the ground a walker can stand on by height, step and slope, floors above each other included, and searches its cells in clusters first. Walkers keep out of each other's way and out of walls. See `?lights=walk&n=1000`; a click sends all of them.

`path` is within two in a hundred of the shortest way on average, now and then a sixth longer, and takes about 0.24 ms on 100 by 100 metres full of walls; `best_path` is never more than three in a hundred longer and takes about 0.8 ms. A thousand walkers that keep apart and follow one flow take 0.4 ms a frame in Blood, with drawing them. One that a gate shuts on is pushed out along the ground, never through a wall.

**Jumps and ladders** join places that nobody can walk between: `paths.hop(bob.Hop.jump(from, to))` over a gap or off a ledge, one way unless `both` is set, and `paths.hop(bob.Hop.ladder(foot, top, 2.0))` up and down at two metres a second. From then on paths, flows and walkers use them wherever that is less trouble than walking; `cost` says how much trouble. A crowd goes one after the other. `herd.hopping(paths, i)` tells which kind walker i is on and how far along, for its animation; on a path of your own, `paths.hop_between(corner, next)` does. `unhop` takes one away. See `?lights=walk`.

**Limits:** no walker wider than the `Stride` it was built with: build a second one for giants; places to jump and ladders are not found by themselves, and a crowd going up a ladder does not wait for one coming down.

## Levels of detail
A kind is a list of shapes, finest first, each with how far it strays from the finest in metres. You put copies down once; every frame each copy uses the
coarsest shape whose error looks smaller than a pixel from where the camera is. A copy that changes is drawn in both shapes for a third of a second, and
each pixel belongs to exactly one of them, so there is no hole and no jump.
```
let tower = s.kind([bob.Level { mesh: fine, material: stone, error: 0.0 }, bob.Level { mesh: rough, material: stone, error: 0.02 }], 500, true)
let _ = s.place(tower, bob.Inst { x: 0.0, y: 0.0, z: 40.0, scale: 1.0, turn: bob.NO_TURN, a: 0.0, b: 0.0, c: 0.0, d: 0.0 })
```
5,000 balls, all at their finest (about 9,000 triangles each, 38 million in view): **4.26 ms** on the graphics card. With four levels: half a million
triangles and **0.20 ms**. The two pictures differ along outlines, by about a pixel. A change between two copies of the same shape does not alter a single
pixel, whichever moment it is stopped at. Shadows change with the shape at the start of the change and do not blend. Both at 1280 x 720.

## A scene with real materials
![One gateway in three finishes](pictures/gateway.jpg)

One plain test gateway in three finishes, all from one material of under a hundred lines of WGSL: plates, chipped paint that wears from the edges in,
rust that runs down from the bolts, and soot. The street at the top is 120 of them. At 1920 x 1080 it takes **0.26 ms** on the graphics card and
about **0.1 ms** on the processor, on the same machine as above, with 50 MB of textures. The soft shadows in corners, on in these pictures, add
about **0.13 ms** to that; they are off in the race, since the other engines do not draw them there. There is no Babylon version of this scene to compare with.
The scene and its textures are not in this repository.

## Begin a game
`starter/` is a small whole game: run, jump, gather, dodge, begin again. Copy the folder, or change it where it is. `starter/game.blood` is the game, `web/game.js` brings keys, mouse, touch, gamepad, sound and a picture as large as the window.
```
blood build starter --release --target wasm32-unknown-unknown --emit cdylib -o starter/starter.wasm
python web/serve.py                # http://localhost:8791/starter/index.html, ?stats for what a frame costs
python web/pack.py starter         # build/starter.zip with index.html on top, ready for a games site
```
`bash npm/stage.sh` lays out an npm package, `blood-of-babylon`, whose one command makes a new folder with the engine and this game in it, and node in place of Python.

`?hero=your.glb&moves=moves.glb` plays a character of yours. Players need a browser with WebGPU.

## Run it
You need Blood 0.0.27, an LLVM `wasm-ld`, and Python for the little file server.
```
export BLOOD_WASM_LD=/path/to/wasm-ld
bash build.sh
python web/serve.py
```
Then open `http://localhost:8791/demo/index.html` for the shapes (`?balls=levels` for the levels of detail, `?yard=bounce` and `?yard=even` for the two yards, `?city=all` for the city, `?sky=strange`, `?sky=earth` and `?sky=flight` for the weather, `?battle=plain` and `?battle=storm` for weapon fire, `?battle=people` for a crowd on bones, `?battle=walls` for walls that break, `?lights=night` for lamps, `?lights=grains` for sparks and smoke, `?lights=words` for text), or `http://localhost:8791/race/index.html?who=blood&n=100000` for the race. In the console, `hold = true; await measure()` gives the numbers above.

To race the others, put them in `build/`:
```
npm install babylonjs @babylonjs/lite esbuild
cp node_modules/babylonjs/babylon.js build/
npx esbuild race/lite.js --bundle --minify --format=esm --splitting --outdir=build --entry-names=lite --chunk-names=lite-[hash]
```
and use `who=thin`, `who=meshes`, `who=lite` or `who=litecull`.

## Physics

[Bloodbox](https://github.com/Pryme8/Bloodbox) does the falling and knocking: a package of its own, learnt from Erin Catto's [Box3D](https://github.com/erincatto/box3d) (MIT). `bob/falls.blood` is where the two meet. `land.solid(mut w, 0.7)` makes the ground hard, `body_place(w, b)` is where to draw a body, and `Doll.new` lets go of a figure in whatever pose it is in:

```blood
let w = bloodbox.World.new()
let _ = land.solid(mut w, 0.7)
let doll = Doll.new(mut w, mut scene, kinds, copy, clip, limbs, speed)
// each frame
step_world(mut w, 1.0 / 60.0)
doll.show(w, mut scene)
```

`doll.park(mut w)` when it stands up again, `doll.fall(mut w, mut scene, speed)` the next time. See `demo/hanging.blood` and `?lights=hanging`: a ball on a chain, a door, a wheel, a bridge, and soldiers who fall on each other.

A game that uses bob names the scheduler in its `package.blood`, as Bloodbox can share a step out among threads: `caps: [.Scheduler]`, and the same in its `Dep { name: "bob", .. }`. `step_world` takes one thread while little moves and up to eight when much does, and comes to the same numbers either way; in a browser it is always one. The function a game exports brings the threads, `provide { std.tasks.PoolTasks } { .. }`, and each function between that and `step_world` says `needs { std.tasks.Tasks }`.

## License
Copyright 2026 Pryme8. [Apache 2.0](LICENSE), the same as Babylon.js.

## When the graphics card is lost

A new driver or a laptop going to sleep can take the card away. Export `<app>_again(h)`, which calls `scene.again()`, as the starter does, and `web/bob.js` makes everything anew on the next card, in about a tenth of a second, while the game keeps its state. Bolts and bursts under way are gone and clouds begin anew. Without that export the page loads again. Pictures the page paints itself it must paint once more: set `game.again`.

## Another level, another material, while the game runs

`scene.may_wear(crowd, material)` before start(), then `scene.dress(crowd, material)` any time puts a crowd in another material, at no cost; `kind_may_wear` and `dress_kind` do it for things with levels. For anything larger, a new level, new shapes, another shader, more room, change the scene or put a new one in its place and call `scene.renew()`: the page makes everything anew, half a second for a small scene and as long as new files take, and lets go of the old. It needs the `<app>_again` export. `scene.shade = bob.Shade { pixels: 4096, light: 0.2 }` before start() sets how fine the sun's shadows are and how much light reaches into them.

## On Windows, without a browser

The same game, built as a library, plays in a window of its own by way of Vulkan. Build the player once, with Rust:

```
cd native && cargo build --release && cd ..
```

Then a game is one file, `game.json`, which says what its page says to `run()`: the files it is begun with, its sounds, its name. `starter/game.json` is one to copy; all it can say is at the top of `native/src/game.rs`. Blood's compiler must be on PATH, or BLOOD say where it is.

```
native/target/release/bob starter/game.json --build
native/target/release/bob pack starter/game.json build/MyGame
```

The first builds and plays it. The second makes a folder to give away: an .exe with the game's name and icon that opens without a console, the game, and every file it asked for in its first second; name others under `"also"`. All of them must lie beside or below `game.json`. Nothing needs to be installed where it is played but a driver for the graphics card.

What the page can do is here too: text and buttons, sound, light from `.env` and `.hdr` pictures and sky boxes, pictures from other cameras, films (whatever Windows itself can play), gamepads that speak XInput, `scene.renew()`, and a graphics card that is lost and comes back. Draco, meshopt and KTX2 make downloads small but cost time at every start, so they are opened once, by the page's own decoders by way of node, into `prepared/` beside the game; a packed game takes that along and needs no node. Fonts are those of Windows or your own ttf and otf, not woff2. M turns the sound off and on, F11 fills the screen, and `"lock": true` lets a click catch the mouse and Escape let go of it.

A game can be begun by hand as well: `bob build/demo.dll demo --number 12 --number 0`, with `--begin`, `--file`, `--text`, `--font`, `--sky`, `--number` and `--sound` in order. `--free` does not wait for the screen, `--bench 600` measures without a window, `--shot out.png` keeps a picture, `--quiet` begins without sound. `BOB_TELL=1` says which program or pass is slow or stuck.

`native/` does what `web/bob.js` does and decides nothing either. DirectX 12 (`--dx12`, or by itself where there is no Vulkan) goes through Microsoft's old compiler, which took 16 seconds over bounced light and was not done with the simulated sky after 50, where Vulkan has either ready in a tenth of one.

| 1280×720, RTX 5080, ms a frame | page | Windows |
| --- | --- | --- |
| 100,000 moving things | 6.5 | 1.05 |
| nine lamps with shadows | 0.89 | 0.45 |
| 300 lights | 0.35 | 0.22 |
| simulated sky over a city | 1.5 | 1.1 |

The game writes its numbers straight into memory the graphics card copies from, and a frame with hundreds of draws is written down by several threads at once, a pass or more to each. Of the
1.05 ms for 100,000 things, Blood takes 0.9 and the player 0.11. Blood's share is not spread over threads: tried with 4 to 24, it got slower, for each copy takes 6 nanoseconds and most of that
is waiting for memory.

**Not there:** gamepads that do not speak XInput, letting the page paint a `Picture.live` (there is no page), AVIF pictures, and `web/sky.js` and fonts from addresses on the net.
