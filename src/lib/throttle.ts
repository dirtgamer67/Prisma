// Höchstens alle `ms` einmal ausführen – der letzte Wert kommt aber immer an.
// Für Schieberegler (Lautstärke): beim Ziehen nicht hunderte Aufrufe an Windows schicken.

export interface Throttled<T> {
  (value: T): void;
  /** Wartenden Wert sofort senden (z. B. beim Loslassen). */
  flush(): void;
}

export function throttle<T>(send: (value: T) => void, ms: number, now: () => number = Date.now): Throttled<T> {
  let lastSent = -Infinity;
  let pending: { value: T } | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const fire = () => {
    clearTimeout(timer);
    timer = undefined;
    if (!pending) return;
    const { value } = pending;
    pending = null;
    lastSent = now();
    send(value);
  };

  const throttled = ((value: T) => {
    pending = { value };
    const wait = lastSent + ms - now();
    if (wait <= 0) fire();
    else if (!timer) timer = setTimeout(fire, wait);
  }) as Throttled<T>;
  throttled.flush = fire;
  return throttled;
}
