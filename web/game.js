// game.js: what nearly every game needs round web/bob.js: a picture as large as the window, keys, mouse, touch and gamepad, one loop, and words on the screen.
// Beside what bob.js asks for, the program exports <app>_input(h, x, y, aimX, aimY, lookX, lookY, held, pressed), called before each frame's <app>_move(h, t):
//   x, y: which way to go, -1 to 1, from WASD, the arrows, the left stick or a finger's drag. aimX, aimY: the pointer, -1 to 1, right and up.
//   lookX, lookY: how far the mouse (once caught, see `lock`), the right stick or a second finger has gone since the last frame, in thousandths of the window's height.
//   held, pressed: buttons that are down, and those that went down since the last frame, see BUTTONS. Add them up.
// and, if it has words to show, <app>_words(h, text) -> how many bytes: whatever it writes there is handed to `words` when it changes.
// and, for sound, what web/sound.js asks for and <app>_heard(h, rows) -> how many numbers of Ear.rows it wrote.
import { play } from './bob.js';
import { listen } from './sound.js';
export const BUTTONS = { main: 1, other: 2, jump: 4, use: 8, run: 16, pause: 32 };
const KEYS = { Space: 4, KeyE: 8, Enter: 8, ShiftLeft: 16, ShiftRight: 16, Escape: 32, KeyP: 32 }, WAYS = { KeyW: [0, 1], ArrowUp: [0, 1], KeyS: [0, -1], ArrowDown: [0, -1], KeyA: [-1, 0], ArrowLeft: [-1, 0], KeyD: [1, 0], ArrowRight: [1, 0] };

/// sharp: most pixels of the picture for each of the page's; 1 is quicker on large screens. lock: a click catches the mouse, for looking about. words: gets what <app>_words wrote.
/// sounds: an address for each recording, or null for one the program makes itself. A browser is silent until the first key or click; what was to be heard before is let go. M turns sound off and on.
export async function run(canvas, wasm, app, args = [], { sharp = 2, lock = false, words, sounds, ...more } = {}) {
  const fit = () => { const k = Math.min(devicePixelRatio || 1, sharp); canvas.width = Math.max(1, Math.round(canvas.clientWidth * k)); canvas.height = Math.max(1, Math.round(canvas.clientHeight * k)); };
  fit(); new ResizeObserver(fit).observe(canvas);
  const game = await play(canvas, wasm, app, args, more), { x, h } = game, down = new Set(), fingers = new Map(); let mouse = 0, aim = [0, 0], look = [0, 0], tapped = 0, was = 0;
  // the graphics card can be taken away, by a new driver or a laptop going to sleep: begin again
  game.dev.lost.then(e => { if (e.reason !== 'destroyed') location.reload(); });
  addEventListener('keydown', e => { if (e.target.closest?.('input,textarea')) return; if (KEYS[e.code] || WAYS[e.code]) e.preventDefault(); if (!e.repeat) { down.add(e.code); tapped |= KEYS[e.code] ?? 0; } });
  addEventListener('keyup', e => down.delete(e.code)); addEventListener('blur', () => { down.clear(); mouse = 0; fingers.clear(); });
  const at = e => { const r = canvas.getBoundingClientRect(); return [(e.clientX - r.left) / r.width * 2 - 1, 1 - (e.clientY - r.top) / r.height * 2]; };
  canvas.style.touchAction = 'none'; canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('pointerdown', e => { aim = at(e); if (e.pointerType === 'touch') { fingers.set(e.pointerId, { x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, left: e.clientX < innerWidth / 2 }); if (e.clientX >= innerWidth / 2) tapped |= 1; } else { const b = e.button === 2 ? 2 : 1; mouse |= b; tapped |= b; if (lock && !document.pointerLockElement) canvas.requestPointerLock(); } });
  addEventListener('pointermove', e => { const f = fingers.get(e.pointerId); if (f) { if (!f.left) { look[0] += (e.clientX - f.x) / innerHeight * 1000; look[1] -= (e.clientY - f.y) / innerHeight * 1000; aim = at(e); } f.x = e.clientX; f.y = e.clientY; } else { aim = at(e); if (document.pointerLockElement) { look[0] += e.movementX / innerHeight * 1000; look[1] -= e.movementY / innerHeight * 1000; } } });
  const up = e => { if (!fingers.delete(e.pointerId)) mouse &= ~(e.button === 2 ? 2 : 1); }; addEventListener('pointerup', up); addEventListener('pointercancel', up);
  const room = words && x[app + '_words'] ? x.blood_alloc(4096, 16) >>> 0 : 0; let shown = null, start = null;
  const input = () => {
    let gx = 0, gy = 0, held = mouse; for (const k of down) { held |= KEYS[k] ?? 0; const w = WAYS[k]; if (w) { gx += w[0]; gy += w[1]; } }
    for (const f of fingers.values()) if (f.left) { gx += (f.x - f.x0) / 60; gy -= (f.y - f.y0) / 60; } else held |= 1;
    const pad = navigator.getGamepads?.().find(p => p?.connected); if (pad) { const free = v => Math.abs(v) < 0.15 ? 0 : v, b = i => pad.buttons[i]?.pressed; gx += free(pad.axes[0]); gy -= free(pad.axes[1]); look[0] += free(pad.axes[2]) * 16; look[1] -= free(pad.axes[3]) * 16; held |= (b(7) || b(5) ? 1 : 0) | (b(6) ? 2 : 0) | (b(0) ? 4 : 0) | (b(2) || b(3) ? 8 : 0) | (b(1) || b(4) ? 16 : 0) | (b(9) ? 32 : 0); }
    const long = Math.max(1, Math.hypot(gx, gy)), pressed = tapped | held & ~was; x[app + '_input'](h, gx / long, gy / long, ...(document.pointerLockElement ? [0, 0] : aim), ...look, held, pressed); was = held; tapped = 0; look = [0, 0];
  };
  const long = 640, heard = sounds ? x.blood_alloc(long * 4, 16) >>> 0 : 0; let ears = null;
  if (sounds) { const begin = () => { removeEventListener('keydown', begin); removeEventListener('pointerup', begin); listen(wasm, app, sounds).then(e => { game.sound = ears = e; }, e => console.warn('no sound: ' + e.message)); }; addEventListener('keydown', begin); addEventListener('pointerup', begin); addEventListener('keydown', e => { if (e.code === 'KeyM' && !e.repeat && ears) ears.volume.value = ears.volume.value ? 0 : 1; }); }
  const hear = () => { const n = x[app + '_heard'](h, heard, long); if (n && ears) ears.tell(new Float32Array(x.memory.buffer, heard, n).slice()); };
  const loop = t => {
    start ??= t; input(); const stats = game.frame((t - start) / 1000 + 1);
    if (heard) hear();
    if (room) { const n = Math.min(4096, x[app + '_words'](h, room, 4096)), text = new TextDecoder().decode(new Uint8Array(x.memory.buffer, room, n)); if (text !== shown) words(shown = text, stats); }
    game.after?.(stats); requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop); return game;
}
