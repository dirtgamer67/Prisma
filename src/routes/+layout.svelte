<script lang="ts">
  import "$lib/styles/glass.css";
  import { reportError } from "$lib/api";

  let { children } = $props();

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
