// Gemeinsamer Stand fürs Kontrollzentrum: Gesamtlautstärke und Netz/Funk.
// Beides meldet Rust von selbst (Ereignisse master-volume / network-changed) – kein Polling.
// Die Lautstärke pro App lädt das Panel erst beim Öffnen (ControlCenter.svelte).
import { onMount } from "svelte";
import * as api from "./api";
import type { MasterVolume, NetworkState } from "./types";

export interface ControlState {
  readonly master: MasterVolume | null;
  readonly network: NetworkState | null;
  /** Optimistisch anzeigen, dann an Windows schicken (Ereignis bestätigt). */
  setMaster(change: { volume?: number; muted?: boolean }): void;
  setRadio(kind: "wifi" | "bluetooth", on: boolean): Promise<void>;
}

export function createControlState(): ControlState {
  let master = $state<MasterVolume | null>(null);
  let network = $state<NetworkState | null>(null);

  onMount(() => {
    const subscriptions = [api.onMasterVolume((m) => (master = m)), api.onNetworkChanged((n) => (network = n))];
    api
      .getMasterVolume()
      .then((m) => (master ??= m))
      .catch((err) => api.reportError("Lautstärke lesen", err));
    api
      .getNetworkState()
      .then((n) => (network ??= n))
      .catch((err) => api.reportError("Netz-Status lesen", err));
    return () => {
      for (const subscription of subscriptions) {
        subscription.then((stop) => stop()).catch((err) => api.reportError("Abmelden", err));
      }
    };
  });

  return {
    get master() {
      return master;
    },
    get network() {
      return network;
    },
    setMaster(change) {
      if (master) master = { ...master, ...change };
      api.setMasterVolume(change).catch((err) => api.reportError("Lautstärke setzen", err));
    },
    async setRadio(kind, on) {
      try {
        network = await api.setRadio(kind, on);
      } catch (err) {
        api.reportError(kind === "wifi" ? "WLAN schalten" : "Bluetooth schalten", err);
      }
    },
  };
}
