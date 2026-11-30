# Nori, Microsoft Store edition (Tauri, MSIX)

This is Nori 3.2 prepared for the Microsoft Store. It's the same cat as `nori-tauri`, with these Windows changes:

| Change | Why |
|---|---|
| The window and desktop-icon sensor is now built into the app (`src-tauri/src/winsensor.rs`), replacing the PowerShell script | Nothing suspicious-looking runs in the background, and it's easier to get through Store review |
| In the Store version, "Start Nori when I log in" is a Windows *startup task* inside the package (on by default), and the menu item opens **Settings › Apps › Startup** | Packaged apps can't use the old registry method |
| MSIX version is `3.2.0.0` | MSIX needs four numbers, and the Store wants the last one to be 0 |
| Store icons in `store/Assets`, and the package description in `store/AppxManifest.template.xml` | Needed for the MSIX package |

On a Mac, and in the normal Windows installer, Nori behaves exactly as before.

## Build the Store package

**On GitHub (recommended).** Put this folder in your repository as `nori-tauri-ms/`. Then copy `store/github-workflow-tauri-ms.yml` to `.github/workflows/tauri-ms.yml` and push. The run builds:
- `Nori_3.2.0.0.msixbundle` (x64 + Arm64, unsigned): **upload this to Partner Center**.
- `test/Nori_3.2.0.0_x64_test.msix` and `test/NoriTest.cer`: a self-signed copy for trying Nori on a Windows PC.

It also installs the test copy on GitHub's Windows machine and checks that Nori starts.

**On a Windows PC.** You need Rust, Node.js and the Windows SDK.

```
npm install
npx tauri build --no-bundle --target x86_64-pc-windows-msvc
npx tauri build --no-bundle --target aarch64-pc-windows-msvc
powershell -ExecutionPolicy Bypass -File store\make-msix.ps1
```

## Before the real upload

Fill in `store/identity.json` with the values from **Partner Center › your app › Product management › Product identity**:

- `name` = *Package/Identity/Name*
- `publisher` = *Package/Identity/Publisher* (starts with `CN=`)
- `publisherDisplayName` = *Package/Properties/PublisherDisplayName*

Then rebuild. Partner Center rejects a package whose identity doesn't match.

## Try the test package on a Windows PC

1. Double-click `NoriTest.cer` › Install Certificate › Local Machine › put it in **Trusted People**.
2. Double-click `Nori_3.2.0.0_x64_test.msix` › Install.
3. Uninstall it (Start › right-click Nori › Uninstall) before installing the Store version.
