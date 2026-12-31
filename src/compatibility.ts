import type { DeviceInfo } from "./Device";

export type IpaInfo = {
  name: string;
  version: string;
  minimumOs: string | null;
  families: number[];
  hasWatch: boolean;
  encrypted: boolean;
};

/// -1, 0 or 1, comparing "17.4" and "17.4.1" number by number.
export const compareVersions = (a: string, b: string): number => {
  const [x, y] = [a, b].map((v) => v.split(".").map((n) => Number.parseInt(n, 10) || 0));
  for (let i = 0; i < Math.max(x.length, y.length); i += 1) {
    const difference = (x[i] ?? 0) - (y[i] ?? 0);
    if (difference !== 0) return Math.sign(difference);
  }
  return 0;
};

/// Only an iPhone can carry a Watch. An unknown device is given the benefit of the doubt.
export const canHaveWatch = (device: Pick<DeviceInfo, "deviceClass"> | null): boolean =>
  !device?.deviceClass || device.deviceClass === "iPhone";

/// Why this app can never run on this device, as a translation key, or null.
export const blocker = (
  ipa: IpaInfo | null,
  device: Pick<DeviceInfo, "deviceClass" | "version"> | null,
): "wb.block_encrypted" | "wb.block_version" | "wb.block_ipad_only" | null => {
  if (!ipa) return null;
  if (ipa.encrypted) return "wb.block_encrypted";
  if (!device) return null;
  if (ipa.minimumOs && compareVersions(ipa.minimumOs, device.version) > 0) return "wb.block_version";
  if (device.deviceClass === "iPhone" && ipa.families.length > 0 && !ipa.families.includes(1)) return "wb.block_ipad_only";
  return null;
};
