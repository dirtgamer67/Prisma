import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { throttle } from "./throttle";

describe("throttle", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("sendet den ersten Wert sofort, danach höchstens alle ms – und den letzten immer", () => {
    const sent: number[] = [];
    const t = throttle((v: number) => sent.push(v), 40);
    t(1);
    t(2);
    t(3);
    expect(sent).toEqual([1]);
    vi.advanceTimersByTime(40);
    expect(sent).toEqual([1, 3]);
    vi.advanceTimersByTime(100);
    expect(sent).toEqual([1, 3]);
  });

  it("flush schickt den wartenden Wert sofort", () => {
    const sent: number[] = [];
    const t = throttle((v: number) => sent.push(v), 40);
    t(1);
    t(5);
    t.flush();
    expect(sent).toEqual([1, 5]);
    vi.advanceTimersByTime(100);
    expect(sent).toEqual([1, 5]);
  });
});
