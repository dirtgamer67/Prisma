// Einheiten umrechnen: „5 km in mi“, „30 °C in F“, „2 GB to MB“.

interface Unit {
  group: string;
  /** Faktor zur Grundeinheit der Gruppe */
  factor: number;
  label: string;
}

const UNITS: Record<string, Unit> = {};
function add(group: string, label: string, factor: number, ...names: string[]) {
  for (const name of [label, ...names]) UNITS[name.toLowerCase()] = { group, factor, label };
}
add("length", "mm", 0.001);
add("length", "cm", 0.01);
add("length", "m", 1, "meter");
add("length", "km", 1000);
add("length", "in", 0.0254, "zoll", "inch");
add("length", "ft", 0.3048, "fuß", "feet");
add("length", "yd", 0.9144);
add("length", "mi", 1609.344, "meile", "meilen", "miles");
add("mass", "mg", 0.001);
add("mass", "g", 1);
add("mass", "kg", 1000);
add("mass", "t", 1_000_000);
add("mass", "oz", 28.349523125);
add("mass", "lb", 453.59237, "lbs");
add("volume", "ml", 0.001);
add("volume", "cl", 0.01);
add("volume", "l", 1, "liter");
add("volume", "gal", 3.785411784);
add("speed", "km/h", 1, "kmh");
add("speed", "m/s", 3.6);
add("speed", "mph", 1.609344);
add("speed", "kn", 1.852);
add("data", "B", 1, "byte");
add("data", "KB", 1e3);
add("data", "MB", 1e6);
add("data", "GB", 1e9);
add("data", "TB", 1e12);
add("data", "KiB", 1024);
add("data", "MiB", 1024 ** 2);
add("data", "GiB", 1024 ** 3);
add("time", "s", 1, "sek");
add("time", "min", 60);
add("time", "h", 3600, "std");
add("time", "d", 86400, "tag", "tage");
// Temperatur: Faktor unbenutzt, Umrechnung über Celsius.
add("temp", "°C", 1, "c", "celsius");
add("temp", "°F", 1, "f", "fahrenheit");
add("temp", "K", 1, "kelvin");

function toCelsius(value: number, label: string): number {
  return label === "°F" ? ((value - 32) * 5) / 9 : label === "K" ? value - 273.15 : value;
}
function fromCelsius(value: number, label: string): number {
  return label === "°F" ? (value * 9) / 5 + 32 : label === "K" ? value + 273.15 : value;
}

const PATTERN = /^(-?\d+(?:[.,]\d+)?)\s*([^\s\d]+)\s+(?:in|to|nach|zu|=|→)\s+(\S+)$/i;

export interface Conversion {
  value: number;
  unit: string;
}

export function convert(text: string): Conversion | null {
  const match = PATTERN.exec(text.trim());
  if (!match) return null;
  const from = UNITS[match[2].replace(/^°/, "°").toLowerCase()] ?? UNITS[`°${match[2].toLowerCase()}`];
  const to = UNITS[match[3].toLowerCase()] ?? UNITS[`°${match[3].toLowerCase()}`];
  if (!from || !to || from.group !== to.group) return null;
  const value = Number(match[1].replace(",", "."));
  if (from.group === "temp") return { value: fromCelsius(toCelsius(value, from.label), to.label), unit: to.label };
  return { value: (value * from.factor) / to.factor, unit: to.label };
}
