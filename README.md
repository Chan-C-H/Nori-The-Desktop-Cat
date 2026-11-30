<p align="center"><img src="docs/readme-icon.png" width="128" alt="Nori app icon"></p>

<h1 align="center">Nori The Desktop Cat</h1>

<p align="center">A tiny pixel-art black cat who lives on your desktop wallpaper.<br>
Nori wanders, naps on your folders, chases your cursor, and gently reminds you to stretch and drink water.</p>

<p align="center"><img src="docs/poses.png" width="640" alt="Nori's poses"></p>

## What Nori does

- **Lives on your wallpaper**, behind your open windows, so she never gets in the way.
- **Uses your real desktop icons:** she jumps onto them, naps on a folder, or hides behind one.
- **Plays with you:** she often follows your mouse and runs to where you click. Sometimes she just shakes her head, because she's a cat.
- **Stretch breaks** every 30–180 minutes (you choose), with a simple stretch tip.
- **Water tracker:** click a glass in her little box each time you drink. At 10 glasses she celebrates with a swim in a big glass, then the count starts again.
- Three sizes, optional meows and purrs, and "hide for 1 hour". Everything is in the menu-bar / tray icon, or press **Ctrl+Option+N** (Mac) or **Ctrl+Alt+N** (Windows).
- **Tiny and private:** about 2 MB to download. No internet connection, no account, no tracking.

<p align="center"><img src="docs/nori-on-glasses.png" width="420" alt="Nori sitting on her water glasses"> &nbsp; <img src="docs/celebration.png" width="300" alt="Nori swimming after 10 glasses"></p>

## Download

Get the latest version from the **[Releases page](https://github.com/Chan-C-H/Nori-The-Desktop-Cat/releases/latest)**:

| Your computer | File |
|---|---|
| Mac with Apple silicon (M1–M4 and newer) | `Nori_<version>_aarch64.dmg` |
| Mac with an Intel processor | `Nori_<version>_x64.dmg` |
| Windows 10/11 PC | `Nori_<version>_x64-setup.exe` |
| Windows on Arm (e.g. Snapdragon laptops) | `Nori_<version>_arm64-setup.exe` |

Not sure which Mac you have? Apple menu › **About This Mac**: "Chip: Apple M…" means Apple silicon, and "Processor: Intel" means Intel.

Nori is also coming to the **Microsoft Store** as *Nori The Desktop Cat*.

## Install on a Mac

1. Open the `.dmg` and drag **Nori** into **Applications**.
2. Open Nori from Applications. Because Nori isn't signed with a paid Apple certificate, macOS first says it can't check her. Click **Done**, go to **System Settings › Privacy & Security**, scroll down and click **Open Anyway** next to Nori, then confirm. You only need to do this once.
3. To let Nori sit on your desktop icons, macOS asks for **Accessibility** access. Click **Open System Settings** and switch **Nori** on. She finds your icons within a few seconds.

The black cat icon in the menu bar has all the options. Nori starts by herself when you log in, and you can switch that off in her menu.

## Install on Windows

1. Run `Nori_<version>_x64-setup.exe`.
2. If Windows shows "Windows protected your PC", click **More info › Run anyway**. This happens because the installer isn't signed with a paid certificate. The Microsoft Store version won't show it.
3. Nori appears on your desktop, and her menu is in the tray: click the **^** arrow next to the clock.

## Uninstall

- **Mac:** quit Nori from her menu, then drag **Nori** from Applications to the Bin.
- **Windows:** Settings › Apps › Installed apps › **Nori** › Uninstall.

## What's in this repository

| Folder | What it is |
|---|---|
| [`nori-tauri-ms/`](nori-tauri-ms) | **The current app (3.2)**, built with [Tauri](https://tauri.app). The Mac and Windows downloads are built from here. It also contains the Microsoft Store (MSIX) packaging in `store/`. |
| [`nori-tauri/`](nori-tauri) | The first Tauri version (3.1, tested on Mac), kept for reference. |
| [`nori-desktop/`](nori-desktop) | The original Electron version (2.0, about 120 MB), kept for reference. |

The cat herself, with her drawing, behaviour and reminders, is `src/overlay.js`. The Rust side (`src-tauri/src/lib.rs`, plus `winsensor.rs` on Windows) places the transparent window, runs the tray menu, and tells Nori where your windows and desktop icons are.

### Build it yourself

You need [Rust](https://rustup.rs) and [Node.js](https://nodejs.org).

```
cd nori-tauri-ms
npm install
npx tauri build
```

The installers land in `src-tauri/target/release/bundle/`. On GitHub, the **Release** action builds all of them, and the **Microsoft Store package** action builds the Store's `.msixbundle` (see `nori-tauri-ms/README.md`).

## License

MIT, see [LICENSE](LICENSE).
