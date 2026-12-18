// Der offizielle YouTube-Player im iframe, gesteuert per postMessage.
// Bewusst OHNE das YouTube-Skript in unserer Seite: fremder Code läuft nur im
// abgeschotteten iframe und kommt nicht an die Befehle des Docks heran.

export const EMBED_ORIGIN = "https://www.youtube-nocookie.com";

/** Zustände des Players (wie in der YouTube-API). */
export const ENDED = 0;
export const PLAYING = 1;
export const PAUSED = 2;
export const BUFFERING = 3;

/** Was der Player zuletzt gemeldet hat. */
export interface PlayerReport {
  videoId: string | null;
  timeS: number;
  /** Unix-ms, zu denen `timeS` gemessen wurde. */
  atMs: number;
  rate: number;
  state: number | null;
}

export const EMPTY_REPORT: PlayerReport = { videoId: null, timeS: 0, atMs: 0, rate: 1, state: null };

/** Adresse des Players: stumm, ohne Bedienelemente, startet sofort. */
export function embedUrl(videoId: string, startS: number, origin: string): string {
  const params = new URLSearchParams({
    enablejsapi: "1",
    autoplay: "1",
    mute: "1",
    controls: "0",
    disablekb: "1",
    fs: "0",
    playsinline: "1",
    rel: "0",
    iv_load_policy: "3",
    cc_load_policy: "0", // keine Untertitel
    start: String(Math.max(0, Math.floor(startS))),
    origin,
    widget_referrer: origin,
  });
  return `${EMBED_ORIGIN}/embed/${encodeURIComponent(videoId)}?${params}`;
}

export type EmbedMessage =
  | { kind: "report"; report: PlayerReport }
  | { kind: "error"; code: number }
  | { kind: "ready" }
  | { kind: "other" };

/** Eine Nachricht des Players lesen und in den bisherigen Stand einrechnen. */
export function readMessage(previous: PlayerReport, data: unknown, nowMs: number): EmbedMessage {
  let message: { event?: string; info?: unknown };
  try {
    message = typeof data === "string" ? JSON.parse(data) : (data as typeof message);
  } catch {
    return { kind: "other" };
  }
  if (!message || typeof message !== "object") return { kind: "other" };
  if (message.event === "onReady") return { kind: "ready" };
  if (message.event === "onError") return { kind: "error", code: Number(message.info) };
  if (message.event === "onStateChange" && typeof message.info === "number") {
    return { kind: "report", report: { ...previous, state: message.info } };
  }
  if (message.event !== "infoDelivery" && message.event !== "initialDelivery") return { kind: "other" };

  const info = (message.info ?? {}) as Record<string, unknown>;
  const report = { ...previous };
  if (typeof info.currentTime === "number") {
    report.timeS = info.currentTime;
    const measured = info.currentTimeLastUpdated_;
    report.atMs = typeof measured === "number" ? measured * 1000 : nowMs;
  }
  if (typeof info.playbackRate === "number") report.rate = info.playbackRate;
  if (typeof info.playerState === "number") report.state = info.playerState;
  const videoData = info.videoData as { video_id?: unknown } | undefined;
  if (typeof videoData?.video_id === "string") report.videoId = videoData.video_id;
  return { kind: "report", report };
}

/** Wo steht das Video jetzt? Zwischen zwei Meldungen mit Uhr und Tempo weiterrechnen. */
export function videoTimeAt(report: PlayerReport, nowMs: number): number {
  if (report.state !== PLAYING) return report.timeS;
  return report.timeS + (Math.max(0, nowMs - report.atMs) / 1000) * report.rate;
}

/** Befehl an den Player schicken, z. B. ("seekTo", [12.5, true]). */
export function sendCommand(frame: HTMLIFrameElement | undefined, func: string, args: unknown[] = []): void {
  frame?.contentWindow?.postMessage(JSON.stringify({ event: "command", func, args, id: 1, channel: "widget" }), EMBED_ORIGIN);
}

/** Beim Player anmelden, damit er seinen Stand meldet (wiederholen, bis er antwortet). */
export function startListening(frame: HTMLIFrameElement): void {
  frame.contentWindow?.postMessage(JSON.stringify({ event: "listening", id: 1, channel: "widget" }), EMBED_ORIGIN);
}
