# OpenIDM

> An open-source download manager built with Rust + Tauri v2 + Vue 3, providing an IDM-style desktop experience.

![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Vue 3](https://img.shields.io/badge/Vue-3-42B883?logo=vue.js&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.77%2B-DEA584?logo=rust&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)

<p align="center"><img src="src-tauri/icons/icon.png" alt="OpenIDM icon" width="96"></p>

**Documentation languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

## Table of Contents

- [Introduction](#introduction)
- [Screenshots](#screenshots)
- [Features](#features)
- [Tech Stack](#tech-stack)
- [Requirements](#requirements)
- [Quick Start](#quick-start)
- [Project Structure](#project-structure)
- [Usage](#usage)
- [Build & Environment Notes](#build--environment-notes)
- [Native Builds on Each Platform](#native-builds-on-each-platform)
- [Cross-Compilation & Platform Packaging](#cross-compilation--platform-packaging)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)

## Introduction

OpenIDM is a lightweight, cross-platform desktop download manager. The download engine is written in Rust, the interface uses Vue 3, and Tauri v2 packages everything as a native application. The project skeleton comes from the official `cargo create-tauri-app` (Vue + JavaScript + npm) template and follows the standard Tauri project layout.

It uses multi-connection segmented downloads (8 connections by default), supports resuming and pause/continue, and provides a live speed chart, task categories and search, as well as on-disk state persistence. The frontend never makes network requests — all downloading happens in the Rust backend.

The interface language defaults to **English** and can be switched at any time between English, Simplified Chinese, Traditional Chinese and Auto (follow system language).

## Screenshots

![OpenIDM main window](docs/screenshots/main-window.png)

*Main window: category sidebar, task list, progress bars, live speed and a collapsible speed chart.*

![New Download Task](docs/screenshots/new-task.png)

*New download: choose the filename and the number of connections (1–16).*

![Delete Task confirmation](docs/screenshots/delete-task.png)

*Deleting a task asks for confirmation, with an optional, unchecked "Also delete the file on disk" checkbox.*

![Dark mode](docs/screenshots/dark-mode.png)

*Dark mode: theme colors, chart and dialogs switch together; light / dark / follow system are available.*

![Language switcher](docs/screenshots/language-switch.png)

*The compact language menu in the title bar: English, 简体中文, 繁體中文 and Auto (System), with centered labels.*

## Features

| Category | Description |
| --- | --- |
| Download engine | HTTP/HTTPS multi-connection segmented downloads (8 connections by default, configurable 1–16) |
| Browser-like requests | Chrome-style User-Agent, `Accept` / `Accept-Language` / `Sec-Fetch-*` headers and a same-origin `Referer` on every HEAD, GET and Range request, so CDNs do not flag the downloader as a bot or throttle it; override the UA with `OPENIDM_USER_AGENT` |
| Resume | Pause/continue, retry failed tasks, already-downloaded segments are never fetched again |
| Size probing | HEAD without `Content-Length` falls back to a Range GET probe; unknown sizes get an animated progress bar |
| Speed statistics | Per-connection sampling aggregated into totals; stalled connections decay to zero; total, per-task speed and ETA are shown |
| Speed chart | Last 36 seconds of total speed plus the selected task's speed, collapsible with remembered state |
| Task management | Category filters, filename/URL search, context menu, bulk start/pause, clear completed |
| Safe deletion | Confirmation dialog with an unchecked "Also delete the file on disk" checkbox; the `.part` temp file is always removed |
| Internationalization | English (default), 简体中文, 繁體中文 and Auto (system); switch instantly from the title bar or the View menu; window title and tray menu follow the language |
| Themes | Light / dark / follow system, remembered across launches; `Ctrl+D` or the title bar button toggles quickly |
| System tray | Closing the window hides it to the tray while downloads continue; left-click the tray icon to restore the window, right-click for the menu (hide, theme, quit) |
| System integration | Open the download folder or a finished file; task state is persisted to disk |

## Tech Stack

| Layer | Technology |
| --- | --- |
| Desktop framework | Tauri v2 (official `cargo create-tauri-app` template) |
| Backend | Rust, `reqwest`, `tokio`, `serde` |
| Frontend | Vue 3, Vite 8, `@tauri-apps/api` |
| IPC | Tauri commands (`invoke`) + `capabilities/default.json` permission list |

## Requirements

| Dependency | Version / notes |
| --- | --- |
| Node.js | **22 or newer** (Vite 8 needs Node 22's `util.styleText`) |
| npm | 10 or newer |
| Rust | 1.77.2 or newer (verified with 1.97) |
| Linux system libraries | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` and the other official Tauri v2 prerequisites |
| Linux tray runtime | `libayatana-appindicator3.so.1` (or a compatible `libappindicator3.so.1`) plus a system tray / StatusNotifier host provided by the desktop environment |

> This repository carries extra local compatibility configuration for its development machine (UOS, GLib 2.58 / WebKitGTK 4.0); see [Build & Environment Notes](#build--environment-notes). On a standard distribution with WebKitGTK 4.1 those files can be removed.

## Quick Start

### Development

```bash
npm install
npm run tauri dev
```

`tauri dev` starts the Vite dev server (port 1420), compiles the desktop app and hot-reloads frontend changes.

### Build the executable

```bash
npm run tauri build -- --no-bundle
```

`--no-bundle` builds only the executable without an installer; output is `src-tauri/target/release/openidm` on Linux.

Equivalent manual steps:

```bash
npm run build
cd src-tauri
cargo build --release --features tauri/custom-protocol
```

> **Key point:** whether `frontendDist` (`dist/`) is embedded is controlled by the `tauri/custom-protocol` feature, not by debug/release. A plain `cargo build` still points at `devUrl` (port 1420) and shows `Could not connect: Connection refused` without a frontend server. `npm run tauri build` enables the feature automatically.

### Prebuilt Windows binary

`dist-windows/` is a ready-to-run release folder containing a cross-compiled x86_64 build:

- `OpenIDM.exe` — PE32+ GUI executable (`x86_64-pc-windows-gnu`) with the frontend embedded.
- `WebView2Loader.dll` — **must stay in the same folder as the .exe** (the GNU target links to it dynamically).
- `README.txt` — short runtime notes; `OpenIDM-windows-x86_64.zip` archives the whole folder.

**Copy or ship the entire folder (or its .zip), never just `OpenIDM.exe`** — otherwise Windows reports "WebView2Loader.dll was not found". Windows 10/11 normally ships Microsoft's **WebView2 Runtime**; if the app still fails to start, install it from the [download page below](#webview2-runtime-downloads). See [Cross-Compilation & Platform Packaging](#cross-compilation--platform-packaging) for the build commands, required dependencies, macOS instructions and the full packaging checklist.

### WebView2 Runtime downloads

Microsoft's official download page is available in three languages (the `#download` section lists the installers):

- [English](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download)
- [简体中文](https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download)
- [繁體中文](https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download)
- Direct [Evergreen Bootstrapper](https://go.microsoft.com/fwlink/p/?LinkId=2124703) (`MicrosoftEdgeWebview2Setup.exe`)

Three choices are offered: **Evergreen Bootstrapper** (small online installer, recommended), **Evergreen Standalone Installer** (offline, x86/x64/ARM64) and **Fixed Version** (a pinned runtime bundled with the app). For OpenIDM the Evergreen Bootstrapper or Standalone Installer is sufficient.

## Project Structure

```
.
├── package.json / package-lock.json     # frontend dependencies and scripts
├── index.html / vite.config.js
├── public/                             # static assets
├── src/                                # Vue 3 frontend
│   ├── main.js / App.vue / style.css
│   ├── i18n.js                         # en / zh-CN / zh-TW dictionaries and locale state
│   ├── assets/                         # application icon and other assets
│   ├── store/downloader.js             # state and invoke wrapper
│   └── components/                     # menu bar, tool bar, task table, chart, dialogs...
├── src-tauri/                          # Rust backend
│   ├── Cargo.toml / Cargo.lock
│   ├── build.rs / tauri.conf.json
│   ├── capabilities/default.json       # Tauri v2 permission list
│   ├── icons/                          # full set of application icons
│   └── src/{lib.rs,main.rs,engine.rs}  # command registry / entry point / download engine
├── scripts/generate-icons.py           # regenerate the icon set
├── docs/screenshots/                   # README screenshots
├── dist-windows/                       # Windows release folder (exe + DLL + zip)
├── README.md / README.zh-CN.md / README.zh-TW.md
├── .cargo/config.toml                  # local system library config (no-root dev machine; not versioned)
└── .deps/                              # unpacked local development libraries (not versioned)
```

Configuration uses Tauri v2's `devUrl` / `frontendDist` / `app.windows` / `bundle`; the Rust entry point follows the official template split into `lib.rs` (`pub fn run`) and `main.rs`; the frontend imports `invoke` from `@tauri-apps/api/core`.

The application icon is a custom blue gradient download arrow. Regenerate the full set with `scripts/generate-icons.py` (requires Pillow):

```bash
python3 scripts/generate-icons.py
```

## Usage

| Item | Default / action |
| --- | --- |
| Download folder | `$HOME/Downloads` (`%USERPROFILE%\Downloads` on Windows) |
| Task state file | `$HOME/.local/share/openidm/tasks.json` (same layout under `%USERPROFILE%` on Windows) |
| New task | `Ctrl+N` or the toolbar's "New Download" button |
| Connections | Set when creating a task, 1–16, default 8 |
| Task actions | Double-click a row to start/open the file; right-click for pause, retry, delete, open folder, etc. |
| Delete task | Confirm in the dialog; check "Also delete the file on disk" only if the finished file should be removed too |
| Speed chart | "Collapse / Expand" in the chart header; state saved in localStorage |
| Interface language | Dropdown in the title bar, or View → Language; English by default, Auto follows the system |
| Theme | View menu, the title bar theme button, or `Ctrl+D` |
| Close window | Hides to the system tray; downloads continue in the background. **Left-click the tray icon** to restore |
| Quit completely | **Right-click the tray icon → "Quit"**, or File → Quit OpenIDM |
| Custom User-Agent | Set `OPENIDM_USER_AGENT` before launching to override the built-in Chrome UA for special sites |

If `HTTP_PROXY` / `HTTPS_PROXY` are set in the environment, clear them before running or WebKit cannot load the page:

```bash
env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy ./target/release/openidm
```

## Build & Environment Notes

The following applies only to this repository's development machine (UOS: GLib 2.58 / WebKitGTK 4.0 / glibc 2.28). Tauri v2 officially requires WebKitGTK 4.1 (GLib ≥ 2.70, glibc ≥ 2.36), which cannot be installed from this machine's Debian packages. Compatibility is implemented without changing the official project structure, entirely inside `.deps/`, `.cargo/config.toml` and the Rust dependency lock. Both local paths contain absolute paths to this machine and are excluded from version control, so a fresh clone does not have them.

- `.deps/root/.../pkgconfig/` provides compatible `.pc` descriptions such as `webkit2gtk-4.1` pointing to the local 4.0 / libsoup2.4 libraries; matching `.so` symlinks complete the link names.
- `.deps/openidm_compat.c` builds `libopenidm_compat.a` with stubs for 5 newer symbols (e.g. `g_uri_error_quark`, `webkit_uri_scheme_request_get_http_body`).
- `src-tauri/Cargo.toml` and `Cargo.lock` pin Tauri to the 2.0 series to match the local gtk-rs 0.18 stack; `edition` is 2021 (older tauri-build does not understand 2024). The `tauri` dependency enables `tray-icon`, implemented by `libappindicator` on Linux.
- `tauri.conf.json` enables CSP with `connect-src` limited to `'self'`: local WebKitGTK 4.0 cannot deliver the HTTP body of custom-protocol POST requests, so this makes Tauri fall back to its officially supported `postMessage` IPC channel and command arguments arrive intact.

On a system with WebKitGTK 4.1 you can delete `.deps/`, `.cargo/config.toml` and the `tauri-runtime-wry` version constraint in `Cargo.toml`, and change the Tauri dependency back to the template's `"2"`. `app.security.csp` may also be set back to `null` for the default custom-protocol IPC (keeping the CSP works too, it simply uses `postMessage`).

Other local limitations:

- inotify is unavailable in the sandbox, so `npm run tauri dev`'s file watcher reports `Too many open files`; use `npm run dev` + `cargo run` instead.
- Node 21 or older makes Vite 8 fail with `ERR_INVALID_ARG_VALUE`; use Node 22+.

## Native Builds on Each Platform

When you build on the target OS, no cross toolchain is needed: `npm run tauri build` runs `npm run build`, embeds `dist/` with `tauri/custom-protocol`, compiles the native binary and then calls the Tauri bundler. `.deps/`, `.cargo/config.toml` and mingw only exist for this repository's old-WebKitGTK machine and for cross builds.

| OS | System dependencies to install | Default Rust target | Bundles produced |
| --- | --- | --- | --- |
| Linux | WebKitGTK 4.1, GTK 3, appindicator, `build-essential`, `pkg-config` | host target | `.deb`, `.AppImage` |
| Windows | MSVC Build Tools + Windows SDK, WebView2 Runtime | `x86_64-pc-windows-msvc` | `.msi`, NSIS `.exe` |
| macOS | Xcode Command Line Tools | `aarch64` / `x86_64-apple-darwin` | `.app`, `.dmg` |

All platforms also need Node.js 22+, npm 10+, Rust 1.77.2+ (`rustup`) and `@tauri-apps/cli` from `npm install`. Development mode is the same everywhere: `npm run tauri dev` (or `npm run dev` + `cargo run` on this machine, where inotify is disabled).

### Linux (Debian / Ubuntu)

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
npm install
npm run tauri build                 # .deb + .AppImage under src-tauri/target/release/bundle/
npm run tauri build -- --no-bundle  # only src-tauri/target/release/openidm
```

Other distributions: install the equivalent of the [official Tauri v2 prerequisites](https://tauri.app/start/prerequisites/) (`webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator3`, `librsvg2`, `libxdo`, OpenSSL headers, a C/C++ toolchain and `pkg-config`). The AppImage bundler may download helper tools on first run. At runtime the machine needs the shared versions of those libraries plus a StatusNotifier-compatible tray host; see [Build & Environment Notes](#build--environment-notes) for the WebKitGTK 4.0 compatibility setup used here.

### Windows

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++** (MSVC linker) and the **Windows 10/11 SDK**, Node.js 22+ and `rustup` (its default target is already `x86_64-pc-windows-msvc`; `rustup target add x86_64-pc-windows-msvc` if in doubt). The **[WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download)** is required on both the build and target machines; Windows 11 and updated Windows 10 normally include it.

```powershell
npm install
npm run tauri build                 # .msi and NSIS installer under src-tauri\target\release\bundle\
npm run tauri build -- --no-bundle  # only src-tauri\target\release\openidm.exe
```

The MSVC target links `WebView2Loader` statically, so `openidm.exe` runs on its own — no separate `WebView2Loader.dll` (that is specific to the `x86_64-pc-windows-gnu` cross build). The WebView2 Runtime itself is still required, and NSIS/MSI installers additionally ship Microsoft's WebView2 bootstrapper. No MinGW-w64, `cd /tmp` workaround or `.cargo/config.toml` adjustments are involved.

### macOS

```bash
xcode-select --install   # Xcode Command Line Tools (Apple SDK, clang, codesign)
npm install
npm run tauri build      # .app + .dmg under src-tauri/target/<target>/release/bundle/
```

Rust targets (`aarch64-apple-darwin` on Apple Silicon, `x86_64-apple-darwin` on Intel) are installed by rustup automatically for the host; `rustup target add` the other one if you want a `universal-apple-darwin` build. The system WKWebView is the only WebView dependency, so there is no runtime to install and no extra DLL. For distribution, configure an Apple signing identity and notarization credentials so Gatekeeper does not block the app.

## Cross-Compilation & Platform Packaging

### Support matrix

| Platform | Build host | Rust target | WebView used | Deliverable |
| --- | --- | --- | --- | --- |
| Linux x86_64 | Linux | host target | WebKitGTK 4.1 | `openidm` (or `.deb` / `.AppImage`) |
| Windows x86_64 | Linux (cross) or Windows | `x86_64-pc-windows-gnu` | WebView2 | `OpenIDM.exe` **+ `WebView2Loader.dll`** |
| macOS (Apple Silicon / Intel) | **macOS only** | `aarch64-apple-darwin` / `x86_64-apple-darwin` | system WKWebView | `OpenIDM.app` / `.dmg` |

The code has no platform-specific assumptions in the download engine; `src-tauri/src/lib.rs` and `src-tauri/src/engine.rs` use `#[cfg(...)]` only where the OS API differs (tray activation, `xdg-open` / `open` / `explorer`). Tauri v2 supports all three platforms natively.

### Common prerequisites for every build

| Dependency | Notes |
| --- | --- |
| Node.js 22+ / npm 10+ | `npm install`; Vite 8 requires Node 22 |
| Rust 1.77.2+ | `rustup`, plus the relevant target below |
| Latest `dist/` | Run `npm run build` before invoking `cargo` directly — `--features tauri/custom-protocol` embeds `dist/` into the binary |
| `@tauri-apps/cli` | Installed by `npm install`; used by `npm run tauri build` |

`npm run tauri build` runs `beforeBuildCommand` (`npm run build`), passes `--features tauri/custom-protocol` and then bundles the result. When calling `cargo build` by hand, both the frontend build and the feature are your responsibility.

### Windows x86_64 from Linux

**1. Install the target and the MinGW-w64 toolchain:**

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev
```

Without root (as on this repository's development machine), unpack the packages locally instead:

```bash
mkdir -p .deps/mingw && cd .deps/mingw
apt-get download gcc-mingw-w64-x86-64 gcc-mingw-w64-x86-64-posix \
  binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev mingw-w64-common
for f in *.deb; do dpkg-deb -x "$f" .; done
ln -sf x86_64-w64-mingw32-gcc-posix usr/bin/x86_64-w64-mingw32-gcc
cd ../..
```

The mingw toolchain must be on `PATH` (`x86_64-w64-mingw32-gcc` is the linker, `windres` builds the Windows resources).

**2. Build the frontend and cross-compile:**

```bash
REPO=$PWD                 # run from the project root
npm run build
cd /tmp                   # leave the repo so .cargo/config.toml's Linux rustflags are not picked up
PATH="$REPO/.deps/mingw/usr/bin:$PATH" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --manifest-path "$REPO/src-tauri/Cargo.toml" \
  --target x86_64-pc-windows-gnu --release --features tauri/custom-protocol
cd "$REPO"
```

`cd /tmp` is required here because `.cargo/config.toml` contains Linux-only `rustflags` (the local `openidm_compat` static library and `rpath`); Cargo discovers config files from the current working directory, so `--manifest-path` alone is not enough. On a normal distribution without that file you can build from the project root and omit the `PATH` prefix when mingw is installed system-wide. The first cross-build takes a few minutes.

**3. Assemble the release folder — always keep both files together:**

```bash
mkdir -p dist-windows
cp src-tauri/target/x86_64-pc-windows-gnu/release/openidm.exe dist-windows/OpenIDM.exe
cp "$(find ~/.cargo/registry/src -path '*/webview2-com-sys-*/x64/WebView2Loader.dll' | head -1)" dist-windows/
(cd dist-windows && zip -r OpenIDM-windows-x86_64.zip OpenIDM.exe WebView2Loader.dll README.txt)
```

`x86_64-pc-windows-gnu` imports `WebView2Loader.dll` (visible in the PE import table); the MSVC target links it statically, which is why only the GNU build needs this DLL. The mingw runtime itself is statically linked — no `libgcc_s_seh-1.dll` or `libwinpthread-1.dll` is needed. Windows system DLLs (`kernel32.dll`, `user32.dll`, `ws2_32.dll`, ...) and the **WebView2 Runtime** come from the OS; install the [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download) (Evergreen) if the app refuses to start on an older machine.

> **Packaging rule:** do not hand out `OpenIDM.exe` alone. Copy the whole `dist-windows/` folder or distribute `OpenIDM-windows-x86_64.zip`, whose top level contains `OpenIDM.exe` + `WebView2Loader.dll`. Otherwise Windows shows "The code execution cannot proceed because WebView2Loader.dll was not found". Running `npm run tauri build` on Windows with its NSIS/MSI bundler is another option — the installer handles WebView2 and its loader for you.

### macOS

macOS **cannot be cross-compiled from Linux** — it needs the Apple SDK, Xcode tools and WKWebView, and distribution additionally requires signing. Build on a Mac:

```bash
xcode-select --install                 # Xcode Command Line Tools
rustup target add aarch64-apple-darwin  # Apple Silicon
rustup target add x86_64-apple-darwin   # Intel
npm install
npm run tauri build                     # native architecture: .app + .dmg
npm run tauri build -- --target aarch64-apple-darwin
npm run tauri build -- --target x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin   # universal binary, needs both targets
```

Output: `src-tauri/target/<target>/release/bundle/macos/OpenIDM.app` and `.../bundle/dmg/OpenIDM_0.1.0_<arch>.dmg`. `OpenIDM.app` is a self-contained bundle (`Contents/MacOS/openidm`, `Contents/Info.plist`, `Contents/Resources` icons, embedded frontend); ship the `.app` (or the `.dmg` / `.app.tar.gz`), never the bare `Contents/MacOS/openidm` binary, so the Dock icon, tray and bundle metadata are intact. Tauri v2 uses the system WKWebView, so there is **no extra WebView runtime or DLL** to install; macOS 10.15+ is required. Without an Apple Developer signature/notarization, Gatekeeper will ask users to right-click → Open on first launch; configure `APPLE_SIGNING_IDENTITY` and the notarization credentials in the Tauri bundler for public releases.

### Linux

```bash
npm run tauri build                     # .deb + .AppImage bundles
npm run tauri build -- --no-bundle      # only src-tauri/target/release/openidm
```

Runtime libraries on the target machine: `libwebkit2gtk-4.1.so.0`, `libgtk-3.so.0`, `libsoup-3.0.so.0`, `libayatana-appindicator3.so.1` (or `libappindicator3.so.1`) and a StatusNotifier-compatible tray host; `xdg-open` is used to open folders. `.deb` / `.AppImage` bundles declare or carry most of these dependencies. See [Build & Environment Notes](#build--environment-notes) for this repository's older WebKitGTK 4.0 compatibility setup.

### Release checklist

| Platform | Files to package together | Extra runtime on the target machine |
| --- | --- | --- |
| Windows (GNU cross-build) | `OpenIDM.exe`, `WebView2Loader.dll`, optional `README.txt` | WebView2 Runtime + system DLLs |
| macOS | `OpenIDM.app` (or `.dmg`) | none (system WKWebView); signing recommended |
| Linux | `openidm` or `.deb` / `.AppImage` | WebKitGTK 4.1, GTK 3, appindicator, tray host |

Task state and downloads live outside the binary in `<home>/.local/share/openidm/tasks.json` and `<home>/Downloads` (`$HOME` on Linux/macOS, `%USERPROFILE%` on Windows), so upgrading or moving these folders only requires copying the application files.

## Contributing

Issues and pull requests are welcome. Suggested workflow:

1. Fork the repository and create a feature branch;
2. Run `npm run build` after frontend changes and `cargo build` after backend changes;
3. Make sure both build commands pass before committing;
4. Describe the change and how you verified it in the PR.

Code conventions: use `cargo fmt` on the Rust side; keep Vue 3 `<script setup>` and the existing component split on the frontend. New Tauri commands must be added to `generate_handler!`, and permissions go in `capabilities/default.json`. New UI text should be added to all three dictionaries in `src/i18n.js` (and the tray strings in `tray_text()` in `src-tauri/src/lib.rs`).

## License

[MIT](LICENSE) © OpenIDM contributors

## Acknowledgements

- [Tauri](https://tauri.app/) and [create-tauri-app](https://github.com/tauri-apps/create-tauri-app)
- [Vue.js](https://vuejs.org/) / [Vite](https://vite.dev/)
- The interface layout is inspired by the classic Internet Download Manager
