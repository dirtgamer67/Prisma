// Panel, Hals und Dock-Balken als EINE Glasform (wie Apples GlassEffectContainer): Jede Teilform
// hat ein Abstandsfeld (negativ = innen), und „weiches Minimum“ (smooth min) verschmilzt sie mit
// runden Übergängen. Der Hals besteht aus zwei Tropfen – einer hängt am Panel, einer sitzt auf
// dem Balken. Rücken sie auseinander, schnürt sich die Verbindung von selbst ein und reißt ohne
// Sprung; ziehen sie sich zurück, verschwinden die Nasen weich. Dieselbe Rechnung steckt in Rust
// (hyperglass/merge.rs), damit das echte Glas genau diese Form hat. Reine Rechnung (getestet).

/** Abgerundetes Rechteck in Bildschirm-Pixeln. */
export interface RoundBox {
  x: number;
  y: number;
  width: number;
  height: number;
  radius: number;
}

/** Kreis (ein Tropfen des Halses). */
export interface Blob {
  x: number;
  y: number;
  r: number;
}

/** Alles, was die gemeinsame Form ausmacht. */
export interface MergeScene {
  /** Panel (sichtbare Form der Blase). */
  panel: RoundBox;
  /** Dock-Balken. */
  bar: RoundBox;
  /** Tropfen am Panel bzw. auf dem Balken (r = 0 → keiner). */
  upper: Blob;
  lower: Blob;
  /** Rundung, mit der die Tropfen in Panel bzw. Balken übergehen. */
  fillet: number;
  /** Rundung der Verbindung oben ↔ unten (0 = keine). Verbunden, solange der Abstand < bridge/2. */
  bridge: number;
}

/** Abstand zu einem abgerundeten Rechteck (negativ = innen). */
export function boxDistance(b: RoundBox, x: number, y: number): number {
  const hw = b.width / 2;
  const hh = b.height / 2;
  const r = Math.max(0, Math.min(b.radius, hw, hh));
  const qx = Math.abs(x - (b.x + hw)) - (hw - r);
  const qy = Math.abs(y - (b.y + hh)) - (hh - r);
  const ox = Math.max(qx, 0);
  const oy = Math.max(qy, 0);
  return Math.sqrt(ox * ox + oy * oy) + Math.min(Math.max(qx, qy), 0) - r;
}

export function blobDistance(c: Blob, x: number, y: number): number {
  if (c.r <= 0) return Number.POSITIVE_INFINITY;
  return Math.hypot(x - c.x, y - c.y) - c.r;
}

/** Weiches Minimum (polynomiell): k = 0 → hartes Minimum; bei a = b liegt es k/4 darunter. */
export function smin(a: number, b: number, k: number): number {
  if (k <= 0 || !Number.isFinite(a) || !Number.isFinite(b)) return Math.min(a, b);
  const h = Math.min(1, Math.max(0, 0.5 + (0.5 * (b - a)) / k));
  return b + (a - b) * h - k * h * (1 - h);
}

/** Abstand zur gemeinsamen Form. */
export function mergeDistance(s: MergeScene, x: number, y: number): number {
  const top = smin(boxDistance(s.panel, x, y), blobDistance(s.upper, x, y), s.fillet);
  const bottom = smin(boxDistance(s.bar, x, y), blobDistance(s.lower, x, y), s.fillet);
  return smin(top, bottom, s.bridge);
}

export interface NeckOutline {
  /** Fläche des Halses zwischen Panel und Balken (SVG-Pfad, "" = nichts). */
  fill: string;
  /** Nur die Außenkanten dieser Fläche – dort sitzt die Lichtkante. */
  rim: string;
  /** Wo der Hals Panel bzw. Balken berührt (x von–bis), für die Lücke in deren Lichtkante. */
  panelFoot: [number, number] | null;
  barFoot: [number, number] | null;
  /** Wie weit (px) der Hals aus Panel bzw. Balken herausragt – kleine Nasen öffnen die
   *  Lichtkante nur ein wenig. */
  panelReach: number;
  barReach: number;
}

const EMPTY: NeckOutline = { fill: "", rim: "", panelFoot: null, barFoot: null, panelReach: 0, barReach: 0 };
/** So weit reicht die Hals-Fläche in Panel und Balken hinein – sonst bliebe eine feine Naht. */
const OVERLAP = 1;
/** Erst ab dieser Änderung (px) gilt eine Stelle als Hals – winzige Ausläufer sieht niemand. */
const MIN_CHANGE = 0.6;

/**
 * Umriss des Halses: der Teil der gemeinsamen Form, der weder Panel noch Balken ist
 * (Marching Squares im Raster `step`). Panel und Balken zeichnen sich selbst.
 */
export function neckOutline(s: MergeScene, step = 1): NeckOutline {
  const reach = Math.max(s.upper.r, s.lower.r) * 2 + s.fillet + s.bridge + 4;
  const cx = (s.upper.x + s.lower.x) / 2;
  const x0 = Math.max(Math.min(s.panel.x, s.bar.x), cx - reach);
  const x1 = Math.min(Math.max(s.panel.x + s.panel.width, s.bar.x + s.bar.width), cx + reach);
  const y0 = s.panel.y + s.panel.height - Math.max(s.upper.r, s.fillet) - 2;
  const y1 = s.bar.y + Math.max(s.lower.r, s.fillet) + 2;
  if (x1 - x0 < 1 || y1 - y0 < 1) return EMPTY;
  const cols = Math.ceil((x1 - x0) / step) + 1;
  const rows = Math.ceil((y1 - y0) / step) + 1;
  // Wert < 0 = Hals: in der gemeinsamen Form, nicht tiefer als OVERLAP in Panel oder Balken und
  // nur dort, wo das Verschmelzen die Form wirklich ändert (sonst entstünde am ganzen Rand von
  // Panel und Balken ein 1-px-Streifen).
  const merged = new Float32Array(cols * rows);
  const value = new Float32Array(cols * rows);
  let any = false;
  for (let j = 0; j < rows; j++) {
    const y = y0 + j * step;
    for (let i = 0; i < cols; i++) {
      const x = x0 + i * step;
      const m = mergeDistance(s, x, y);
      const dp = boxDistance(s.panel, x, y);
      const db = boxDistance(s.bar, x, y);
      const v = Math.max(m, -(dp + OVERLAP), -(db + OVERLAP), m - Math.min(dp, db) + MIN_CHANGE);
      merged[j * cols + i] = m;
      value[j * cols + i] = v;
      if (v < 0) any = true;
    }
  }
  if (!any) return EMPTY;
  const segments = march(value, cols, rows);
  const px = (i: number) => x0 + i * step;
  const py = (j: number) => y0 + j * step;
  const fillParts: string[] = [];
  const rimParts: string[] = [];
  const panelEdge = s.panel.y + s.panel.height;
  let pf: [number, number] | null = null;
  let bf: [number, number] | null = null;
  let panelReach = 0;
  let barReach = 0;
  const widen = (f: [number, number] | null, x: number): [number, number] => (f ? [Math.min(f[0], x), Math.max(f[1], x)] : [x, x]);
  for (const line of join(segments)) {
    fillParts.push(pathOf(line, px, py, true));
    // Außenkante = dort, wo die gemeinsame Form selbst die Grenze ist (nicht Panel/Balken).
    let run: [number, number][] = [];
    const flush = () => {
      if (run.length > 1) rimParts.push(pathOf(run, px, py, false));
      run = [];
    };
    for (const p of line) {
      const x = px(p[0]);
      const y = py(p[1]);
      // Außenkante: Grenze der gemeinsamen Form, die nicht schon Rand von Panel/Balken ist.
      const outer = sample(merged, cols, rows, p[0], p[1]) > -0.35 && Math.min(boxDistance(s.panel, x, y), boxDistance(s.bar, x, y)) > 0.3;
      if (outer) run.push(p);
      else flush();
      if (Math.abs(y - panelEdge) < 2.5) pf = widen(pf, x);
      if (Math.abs(y - s.bar.y) < 2.5) bf = widen(bf, x);
      const dp = boxDistance(s.panel, x, y);
      const db = boxDistance(s.bar, x, y);
      if (dp < db) panelReach = Math.max(panelReach, dp);
      else barReach = Math.max(barReach, db);
    }
    flush();
  }
  return { fill: fillParts.join(" "), rim: rimParts.join(" "), panelFoot: pf, barFoot: bf, panelReach, barReach };
}

type Point = [number, number];

/** Marching Squares: Kantenstücke der Fläche value < 0 (Rasterkoordinaten). */
function march(v: Float32Array, cols: number, rows: number): [Point, Point][] {
  const out: [Point, Point][] = [];
  const at = (i: number, j: number) => v[j * cols + i];
  const cut = (a: number, b: number) => (Math.abs(a - b) < 1e-9 ? 0.5 : a / (a - b));
  for (let j = 0; j < rows - 1; j++) {
    for (let i = 0; i < cols - 1; i++) {
      const a = at(i, j), b = at(i + 1, j), c = at(i + 1, j + 1), d = at(i, j + 1);
      const code = (a < 0 ? 1 : 0) | (b < 0 ? 2 : 0) | (c < 0 ? 4 : 0) | (d < 0 ? 8 : 0);
      if (code === 0 || code === 15) continue;
      const top: Point = [i + cut(a, b), j];
      const right: Point = [i + 1, j + cut(b, c)];
      const bottom: Point = [i + cut(d, c), j + 1];
      const left: Point = [i, j + cut(a, d)];
      const center = (a + b + c + d) / 4;
      switch (code) {
        case 1: case 14: out.push([left, top]); break;
        case 2: case 13: out.push([top, right]); break;
        case 3: case 12: out.push([left, right]); break;
        case 4: case 11: out.push([right, bottom]); break;
        case 6: case 9: out.push([top, bottom]); break;
        case 7: case 8: out.push([left, bottom]); break;
        case 5: // Sattel: Mitte entscheidet, ob die Ecken verbunden sind
          if (center < 0) out.push([left, bottom], [top, right]);
          else out.push([left, top], [right, bottom]);
          break;
        case 10:
          if (center < 0) out.push([left, top], [right, bottom]);
          else out.push([top, right], [left, bottom]);
          break;
      }
    }
  }
  return out;
}

/** Kantenstücke zu Linienzügen verketten. */
function join(segments: [Point, Point][]): Point[][] {
  const key = (p: Point) => `${Math.round(p[0] * 1000)},${Math.round(p[1] * 1000)}`;
  const ends = new Map<string, number[]>();
  segments.forEach(([a, b], n) => {
    for (const p of [a, b]) {
      const k = key(p);
      const list = ends.get(k);
      if (list) list.push(n);
      else ends.set(k, [n]);
    }
  });
  const used = new Uint8Array(segments.length);
  const lines: Point[][] = [];
  const next = (p: Point): number | undefined => ends.get(key(p))?.find((n) => !used[n]);
  for (let n = 0; n < segments.length; n++) {
    if (used[n]) continue;
    used[n] = 1;
    const line: Point[] = [segments[n][0], segments[n][1]];
    for (const forward of [true, false]) {
      for (;;) {
        const tip = forward ? line[line.length - 1] : line[0];
        const m = next(tip);
        if (m === undefined) break;
        used[m] = 1;
        const [a, b] = segments[m];
        const other = key(a) === key(tip) ? b : a;
        if (forward) line.push(other);
        else line.unshift(other);
      }
    }
    lines.push(line);
  }
  return lines;
}

/** Wert im Raster an einer Zwischenstelle (bilinear). */
function sample(v: Float32Array, cols: number, rows: number, fi: number, fj: number): number {
  const i = Math.min(cols - 2, Math.max(0, Math.floor(fi)));
  const j = Math.min(rows - 2, Math.max(0, Math.floor(fj)));
  const u = fi - i;
  const w = fj - j;
  const at = (a: number, b: number) => v[b * cols + a];
  return (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - w) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * w;
}

function pathOf(line: Point[], px: (i: number) => number, py: (j: number) => number, close: boolean): string {
  const r = (v: number) => Math.round(v * 10) / 10;
  let d = `M${r(px(line[0][0]))} ${r(py(line[0][1]))}`;
  for (let n = 1; n < line.length; n++) d += `L${r(px(line[n][0]))} ${r(py(line[n][1]))}`;
  return close ? `${d}Z` : d;
}
