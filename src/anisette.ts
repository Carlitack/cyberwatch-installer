import { useStore } from "./StoreContext";

// Le programme essaie d'abord le serveur choisi ici, puis les autres s'il ne répond pas (src-tauri/src/cyber.rs).
export const anisetteServers = [
  { value: "ani3.stikstore.app", label: "StikStore" },
  { value: "ani.iloader.app", label: "iLoader" },
  { value: "mac-ani.jkcoxson.com", label: "Jkcoxson (Mac)" },
  { value: "new.ani.sidestore.io", label: "SideStore (.io)" },
].map(({ value, label }) => ({ value, label: `${label} (${value})` }));

export function useAnisetteServer() {
  return useStore<string>("anisetteServer", anisetteServers[0].value);
}
