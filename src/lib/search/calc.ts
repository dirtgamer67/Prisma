// Rechner der Schnellsuche: + − × ÷ ^ und Klammern, Komma oder Punkt als Dezimalzeichen.
// Eigener kleiner Formel-Leser statt eval() – eval würde beliebigen Code ausführen.

type Token = { kind: "num"; value: number } | { kind: "op"; value: string };

const OPERATORS: Record<string, string> = { "+": "+", "-": "-", "−": "-", "*": "*", "×": "*", x: "*", "/": "/", "÷": "/", ":": "/", "^": "^", "(": "(", ")": ")" };

function tokenize(text: string): Token[] | null {
  const tokens: Token[] = [];
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (ch === " ") {
      i++;
    } else if (/[0-9.,]/.test(ch)) {
      const match = /^[0-9]*[.,]?[0-9]+|^[0-9]+/.exec(text.slice(i));
      if (!match) return null;
      tokens.push({ kind: "num", value: Number(match[0].replace(",", ".")) });
      i += match[0].length;
    } else if (OPERATORS[ch.toLowerCase()]) {
      tokens.push({ kind: "op", value: OPERATORS[ch.toLowerCase()] });
      i++;
    } else {
      return null;
    }
  }
  return tokens;
}

/** Ausdruck ausrechnen; null, wenn es keine Rechnung ist (oder sie nicht aufgeht). */
export function calculate(text: string): number | null {
  const tokens = tokenize(text.trim());
  // Eine Rechnung braucht mindestens eine Zahl und einen Rechen-Operator.
  if (!tokens || !tokens.some((t) => t.kind === "num") || !tokens.some((t) => t.kind === "op" && t.value !== "(" && t.value !== ")")) {
    return null;
  }
  let pos = 0;
  const peek = () => tokens[pos];
  const take = (op: string) => {
    const t = peek();
    if (t?.kind === "op" && t.value === op) {
      pos++;
      return true;
    }
    return false;
  };

  function primary(): number {
    const t = peek();
    if (t?.kind === "num") {
      pos++;
      return t.value;
    }
    if (take("(")) {
      const value = sum();
      if (!take(")")) throw new Error("Klammer fehlt");
      return value;
    }
    throw new Error("Zahl erwartet");
  }
  function unary(): number {
    if (take("-")) return -unary();
    if (take("+")) return unary();
    return primary();
  }
  function power(): number {
    const base = unary();
    return take("^") ? base ** power() : base; // rechtsassoziativ: 2^3^2 = 2^9
  }
  function product(): number {
    let value = power();
    for (;;) {
      if (take("*")) value *= power();
      else if (take("/")) value /= power();
      else return value;
    }
  }
  function sum(): number {
    let value = product();
    for (;;) {
      if (take("+")) value += product();
      else if (take("-")) value -= product();
      else return value;
    }
  }

  try {
    const value = sum();
    return pos === tokens.length && Number.isFinite(value) ? value : null;
  } catch {
    return null; // keine gültige Rechnung – kein Fehler, nur kein Ergebnis
  }
}

/** Deutsch formatiert, höchstens 10 gültige Stellen (0,1 + 0,2 = 0,3). */
export function formatNumber(value: number): string {
  return Number(value.toPrecision(10)).toLocaleString("de-DE", { maximumFractionDigits: 10 });
}
