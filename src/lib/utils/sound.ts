import { DROP, KNOCK } from "./sound-data";

/** The sounds of the screen edge: a soft knock as a note hides, and a drop as it opens or comes away. */

type Side = "left" | "right" | null;
type Clip = { data: string; gain: number; rate: number };

const HIDE: Clip = { data: KNOCK, gain: 0.55, rate: 0.86 };
const OPEN: Clip = { data: DROP, gain: 0.5, rate: 0.92 };

/** Let go of the speakers after this, so headphones and laptops can sleep. */
const IDLE_MS = 8000;

let enabled = false;
let ctx: AudioContext | null = null;
let idleTimer: ReturnType<typeof setTimeout> | undefined;
const decoded = new Map<Clip, Promise<AudioBuffer>>();

export function setSound(on: boolean) {
  enabled = on;
}

/** Wakes the speakers early, so the sounds aren't late when they're needed. */
export async function readySound(): Promise<void> {
  if (!enabled) return;
  try {
    ctx ??= new AudioContext({ latencyHint: "interactive" });
    clearTimeout(idleTimer);
    idleTimer = setTimeout(() => ctx?.suspend().catch(() => {}), IDLE_MS);
    const ready = [HIDE, OPEN].map((clip) => load(ctx!, clip));
    if (ctx.state !== "running") await ctx.resume();
    await Promise.all(ready);
  } catch {
    // No speakers is fine.
  }
}

/** The note becomes its sticker. */
export const playHide = (side: Side = null) => play(HIDE, side);

/** The note opens from its sticker, or comes away from the edge. */
export const playOpen = (side: Side = null) => play(OPEN, side);

function load(c: AudioContext, clip: Clip): Promise<AudioBuffer> {
  let buffer = decoded.get(clip);
  if (!buffer) {
    buffer = c.decodeAudioData(Uint8Array.from(atob(clip.data), (ch) => ch.charCodeAt(0)).buffer);
    decoded.set(clip, buffer);
  }
  return buffer;
}

async function play(clip: Clip, side: Side) {
  if (!enabled) return;
  try {
    const asked = performance.now();
    const asleep = ctx?.state !== "running";
    await readySound();
    if (!ctx) return;
    const buffer = await load(ctx, clip);
    // Late is worse than silent.
    if (ctx.state !== "running" || performance.now() - asked > 250) return;

    const source = ctx.createBufferSource();
    const volume = ctx.createGain();
    const pan = ctx.createStereoPanner();
    source.buffer = buffer;
    // A little different each time, like the real thing.
    source.playbackRate.value = clip.rate * (0.97 + Math.random() * 0.06);
    volume.gain.value = clip.gain;
    // Leans slightly toward the edge it happens on.
    pan.pan.value = side === "left" ? -0.3 : side === "right" ? 0.3 : 0;
    source.connect(volume).connect(pan).connect(ctx.destination);
    source.onended = () => pan.disconnect();
    // Speakers that were asleep swallow the first moment.
    source.start(ctx.currentTime + (asleep ? 0.08 : 0));
  } catch {
    // No speakers is fine.
  }
}
