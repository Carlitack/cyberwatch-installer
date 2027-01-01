<div align="center">

<img src="docs/images/logo.png" width="112" alt="CYBER WATCH logo" />

# CYBER WATCH Installateur

**Install your apps (IPA files) on iPhone, iPad, iPod touch and Apple Watch from Windows, without a Mac or Xcode.**

[Français](README.md) · **English**

<img src="docs/images/ecran.png" width="820" alt="CYBER WATCH Installateur window" />

</div>

> [!IMPORTANT]
> Independent project based on [WatchBridge](https://github.com/AdminZachary/WatchBridge) and
> [iLoader](https://github.com/nab138/iloader). It is not an official release of Apple or of those projects.
> Report problems [here](https://github.com/Carlitack/cyberwatch-installer/issues), not to them.

## Install an app

1. Install [Apple Devices](https://apps.microsoft.com/detail/9np83lwlpz9k) (Microsoft Store) or iTunes.
2. Download and extract the ZIP from the [latest release](https://github.com/Carlitack/cyberwatch-installer/releases/latest).
   Close iLoader, Sidelight, WatchBridge and similar tools.
3. Connect the iPhone or iPad over USB, unlock it and tap **Trust**.
4. Open `CYBER-WATCH-Installateur.exe`. It is unsigned: if Windows shows a blue screen, click **More info**, then **Run anyway**.
5. Select the device, sign in to your Apple account, choose your IPA, then **Sign and install**.
6. On the device, turn on **Settings → Privacy & Security → Developer Mode** if needed, then trust your account in
   **Settings → General → VPN & Device Management**.

**Apple Watch, once per Watch, before installing:** keep it unlocked next to the USB-connected iPhone. Click **Pair Watch**,
then **Show developer mode switch**. Turn it on and restart the Watch yourself, then click **Check again**.

No app is included: you provide your own IPA file.

## Your data

- Your password is used to sign in to Apple. It is saved only if you tick **Save Credentials**, in Windows Credential Manager.
- Sign-in also uses a public third-party "anisette" server, which supplies the device identification data Apple requires.
  You can choose your own in the settings.
- A signing key already created on this PC by iLoader or WatchBridge for the same account is reused; their data is not changed.
- Read logs before sharing them. A secondary Apple account is recommended.

## Limits

- Free accounts: apps last 7 days, with at most 3 installed per device.
- On an iPad, or with no paired Watch, the Watch part of an app is left out. Watch-only packages are not supported.
- IPAs still protected by the App Store cannot work. The app itself decides which iOS version it needs.
- Preparation stops if several Watches are paired. Windows only.
- **Tested:** iPhone 17 Pro Max (iOS 27.0) with an Apple Watch over USB, using version 1.2.1 (1 January 2027).
  iPad, iPod touch, iPhone without a Watch and other iOS versions have **not been tried on a real device yet**.

## Credits

Built on [WatchBridge](https://github.com/AdminZachary/WatchBridge) by AdminZachary,
[iLoader](https://github.com/nab138/iloader) and [isideload](https://github.com/nab138/isideload) by nab138,
[AndreySemjonov's fork](https://github.com/AndreySemjonov/iloader),
[Data_C0re_ (Rzbck)'s Watch work](https://github.com/Rzbck/iloader-watch-companion),
[xtool](https://github.com/oacevedo/xtool/tree/feat/experimental-watchos) by oacevedo and Kabir Oberai,
[idevice](https://github.com/jkcoxson/idevice) by jkcoxson, and
[apple-codesign-quick](https://crates.io/crates/apple-codesign-quick) by Dadoum and nab138. Their commit history is kept here.
Adapted by [Carlitack](https://github.com/Carlitack), with coding help from Claude (Anthropic).

[MIT license](LICENSE), [branding notice](LICENSE-BRANDING), [third-party notices](THIRD_PARTY_NOTICES.md).
The signing library `apple-codesign-quick` is used unmodified under MPL-2.0:
see [docs/LICENSE_REVIEW.md](docs/LICENSE_REVIEW.md).

Apple, iPhone, iPad and Apple Watch are trademarks of Apple Inc. Only install apps you have the right to use. No warranty.
