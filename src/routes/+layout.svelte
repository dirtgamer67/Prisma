<script lang="ts">
  import "$lib/styles/glass.css";
  import "$lib/styles/liquid.css";
  import "$lib/styles/material.css";
  import { getTheme, onThemeChanged, reportError } from "$lib/api";
  import { themeVars, type Theme } from "$lib/theme";

  let { children } = $props();

  // Theme gilt in jedem Fenster (Dock, Suche, Startmenü, Einstellungen …) und ändert sich live.
  function applyTheme(theme: Theme) {
    for (const [name, value] of Object.entries(themeVars(theme))) document.documentElement.style.setProperty(name, value);
    document.documentElement.classList.toggle("liquid", theme.light);
    document.documentElement.classList.toggle("reduce-transparency", theme.reduceTransparency);
    document.documentElement.classList.toggle("no-bubbles", !theme.bubbles);
  }
  $effect(() => {
    getTheme().then(applyTheme).catch((err) => reportError("Theme laden", err));
    const off = onThemeChanged(applyTheme);
    return () => void off.then((unlisten) => unlisten()).catch((err) => reportError("Theme abmelden", err));
  });

  // Unerwartete Fehler der Oberfläche landen ebenfalls in der Log-Datei.
  $effect(() => {
    const onError = (event: ErrorEvent) => reportError("Unerwarteter Fehler", event.error ?? event.message);
    const onRejection = (event: PromiseRejectionEvent) => reportError("Unbehandeltes Promise", event.reason);
    const noMenu = (event: MouseEvent) => event.preventDefault(); // kein Browser-Kontextmenü
    window.addEventListener("error", onError);
    window.addEventListener("unhandledrejection", onRejection);
    window.addEventListener("contextmenu", noMenu);
    return () => {
      window.removeEventListener("error", onError);
      window.removeEventListener("unhandledrejection", onRejection);
      window.removeEventListener("contextmenu", noMenu);
    };
  });
</script>

{@render children()}
