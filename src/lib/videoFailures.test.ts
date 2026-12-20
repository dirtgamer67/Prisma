import { describe, expect, it } from "vitest";
import { firstWorking, markVideoFailed, videoFailed } from "./videoFailures.svelte";

describe("gescheiterte Musikvideos", () => {
  it("überspringt Videos, die YouTube nicht einbetten lässt", () => {
    expect(firstWorking(["a", "b"])).toBe("a");
    markVideoFailed("a");
    expect(videoFailed("a")).toBe(true);
    expect(videoFailed(null)).toBe(false);
    expect(firstWorking(["a", "b"])).toBe("b");
    markVideoFailed("b");
    expect(firstWorking(["a", "b"])).toBeNull();
  });
});
