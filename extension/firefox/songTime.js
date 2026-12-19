// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
// Position und Länge des LAUFENDEN Lieds. YT Music spielt Lieder inzwischen lückenlos im selben
// <video> hintereinander: dessen currentTime/duration zählen dann über alle Lieder weiter
// (zweites Lied „11 Minuten lang“, beginnt bei 8:00) – Songtext und Musikvideo fanden ihre
// Stelle nicht mehr. Der Player der Seite (movie_player) kennt die Werte pro Lied.
// Reine Logik, getestet in src/lib/songTime.test.ts; content.js liest die Werte aus.
(() => {
  const valid = (value) => typeof value === "number" && Number.isFinite(value) && value >= 0;

  /** Sekunden → { positionMs, durationMs }: zuerst der Player, sonst das <video>. */
  function pick({ playerPosition, playerDuration, videoPosition, videoDuration } = {}) {
    if (valid(playerPosition) && valid(playerDuration) && playerDuration > 0) {
      return { positionMs: Math.min(playerPosition, playerDuration) * 1000, durationMs: playerDuration * 1000 };
    }
    return {
      positionMs: valid(videoPosition) ? videoPosition * 1000 : 0,
      durationMs: valid(videoDuration) && videoDuration > 0 ? videoDuration * 1000 : null,
    };
  }

  globalThis.PrismaSongTime = { pick };
})();
