import { expect, test } from "bun:test";
import { blocker, canHaveWatch, compareVersions, type IpaInfo } from "../src/compatibility";

const ipa = (over: Partial<IpaInfo> = {}): IpaInfo => ({ name: "Demo", version: "1", minimumOs: "16.0", families: [1, 2], hasWatch: false, encrypted: false, ...over });
const iphone = { deviceClass: "iPhone", version: "17.4.1" };
const ipad = { deviceClass: "iPad", version: "15.8" };

test("versions are compared as numbers", () => {
  expect(compareVersions("9.3", "12.0")).toBe(-1);
  expect(compareVersions("17.4", "17.4.0")).toBe(0);
  expect(compareVersions("17.10", "17.9")).toBe(1);
});

test("an app is stopped only when it can never run", () => {
  expect(blocker(ipa(), iphone)).toBeNull();
  expect(blocker(ipa(), ipad)).toBe("wb.block_version");
  expect(blocker(ipa({ families: [2] }), iphone)).toBe("wb.block_ipad_only");
  expect(blocker(ipa({ families: [1] }), { ...ipad, version: "18.0" })).toBeNull();
  expect(blocker(ipa({ encrypted: true }), null)).toBe("wb.block_encrypted");
  expect(blocker(ipa({ minimumOs: null, families: [] }), ipad)).toBeNull();
  expect(blocker(null, iphone)).toBeNull();
});

test("only an iPhone can have a Watch", () => {
  expect(canHaveWatch(iphone)).toBe(true);
  expect(canHaveWatch(ipad)).toBe(false);
  expect(canHaveWatch(null)).toBe(true);
  expect(canHaveWatch({ deviceClass: null })).toBe(true);
});
