// Svelte-Aktion: Der Lichtfleck im Glas (styles/material.css) folgt der Maus.
// Setzt --lx/--ly direkt am Element – kein Svelte-Zustand, kein Timer.

export function liquidLight(node: HTMLElement) {
  const move = (event: PointerEvent) => {
    const rect = node.getBoundingClientRect();
    node.style.setProperty("--lx", `${Math.round(event.clientX - rect.left)}px`);
    node.style.setProperty("--ly", `${Math.round(event.clientY - rect.top)}px`);
  };
  node.addEventListener("pointermove", move);
  return { destroy: () => node.removeEventListener("pointermove", move) };
}
