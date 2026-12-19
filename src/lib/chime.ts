// Sanfter Glas-Gong, wenn der Timer abläuft – mit der Web-Audio-API selbst erzeugt
// (keine Sounddatei): zwei Sinustöne (C6 + G6) mit langem Ausklang, dreimal.
import { reportError } from "./api";

export function playChime(times = 3) {
  try {
    const ctx = new AudioContext();
    const start = ctx.currentTime + 0.05;
    for (let i = 0; i < times; i++) {
      for (const [freq, level] of [
        [1046.5, 0.16],
        [1568, 0.08],
        [2093, 0.03],
      ] as const) {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        const at = start + i * 0.7;
        osc.type = "sine";
        osc.frequency.value = freq;
        gain.gain.setValueAtTime(0.0001, at);
        gain.gain.exponentialRampToValueAtTime(level, at + 0.012);
        gain.gain.exponentialRampToValueAtTime(0.0001, at + 1.6);
        osc.connect(gain).connect(ctx.destination);
        osc.start(at);
        osc.stop(at + 1.7);
      }
    }
    setTimeout(() => void ctx.close(), (times * 0.7 + 2) * 1000);
  } catch (err) {
    reportError("Timer-Ton", err);
  }
}
