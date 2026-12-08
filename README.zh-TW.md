# OpenIDM

> 一個使用 Rust + Tauri v2 + Vue 3 建構的開源下載管理員，提供 IDM 風格的桌面體驗。

![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Vue 3](https://img.shields.io/badge/Vue-3-42B883?logo=vue.js&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.77%2B-DEA584?logo=rust&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)

<p align="center"><img src="src-tauri/icons/icon.png" alt="OpenIDM 圖示" width="96"></p>

**文件語言：** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

## 目錄

- [專案簡介](#專案簡介)
- [介面預覽](#介面預覽)
- [功能特色](#功能特色)
- [技術棧](#技術棧)
- [環境需求](#環境需求)
- [快速開始](#快速開始)
- [專案結構](#專案結構)
- [使用說明](#使用說明)
- [建置與環境調適](#建置與環境調適)
- [各平台原生建置](#各平台原生建置)
- [交叉編譯與各平台封裝](#交叉編譯與各平台封裝)
- [貢獻指南](#貢獻指南)
- [授權](#授權)
- [致謝](#致謝)

## 專案簡介

OpenIDM 是一個輕量、跨平台的桌面下載管理員。下載引擎由 Rust 實作，介面使用 Vue 3，透過 Tauri v2 封裝為原生應用程式。專案骨架由官方 `cargo create-tauri-app`（Vue + JavaScript + npm）產生，遵循 Tauri 官方專案結構。

它採用多連線分段下載（預設 8 連線）、支援斷點續傳與暫停/繼續，並提供即時速度波形圖、任務分類與搜尋、狀態保存等能力。前端不發起任何網路請求，下載全部由 Rust 後端完成。

軟體介面語言**預設為英文**，可隨時在 English、简体中文、繁體中文與「跟隨系統」之間切換，無需重新啟動。

## 介面預覽

![OpenIDM 主視窗](docs/screenshots/main-window-zh-TW.png)

*主視窗：分類側欄、任務清單、進度條、即時速度與可收合的速度波形圖。*

![新增下載任務](docs/screenshots/new-task-zh-TW.png)

*新增下載：可指定儲存檔名與連線數（1–16）。*

![刪除任務確認](docs/screenshots/delete-task-zh-TW.png)

*刪除任務會跳出確認框，附帶預設不勾選的「同時刪除硬碟上的檔案」。*

![夜間模式](docs/screenshots/dark-mode.png)

*夜間模式：主題配色、波形圖與對話框同步切換，可選擇淺色 / 夜間 / 跟隨系統。*

![語言切換](docs/screenshots/language-switch.png)

*標題欄緊湊的語言選單：English、简体中文、繁體中文、跟隨系統，選項文字置中顯示。*

## 功能特色

| 類別 | 說明 |
| --- | --- |
| 下載引擎 | HTTP/HTTPS 多連線分段下載（預設 8 連線，可設 1–16） |
| 瀏覽器式請求 | 所有 HEAD / GET / Range 請求都帶 Chrome 風格 User-Agent、`Accept` / `Accept-Language` / `Sec-Fetch-*` 標頭與同源 `Referer`，避免被 CDN 當作爬蟲攔截或限速；可用 `OPENIDM_USER_AGENT` 覆寫 UA |
| 斷點續傳 | 暫停/繼續、失敗重試、已下載區段不重複傳輸 |
| 進度偵測 | HEAD 無 `Content-Length` 時用 Range GET 偵測總大小；未知大小顯示流動進度條 |
| 速度統計 | 依連線獨立取樣後彙總，停滯連線自動歸零；顯示總速度、單一任務速度與剩餘時間 |
| 速度波形圖 | 最近 36 秒總速度曲線 + 選取任務速度曲線，支援收合並記憶狀態 |
| 任務管理 | 分類篩選、檔名/網址搜尋、右鍵選單、批次開始/暫停、清除已完成 |
| 安全刪除 | 刪除任務需確認，提供預設不勾選的「同時刪除硬碟上的檔案」；`.part` 暫存檔一律清理 |
| 多語言 | 英文（預設）、简体中文、繁體中文、跟隨系統；標題欄下拉選單或「檢視」選單即時切換，視窗標題與托盤選單同步 |
| 介面主題 | 淺色 / 夜間 / 跟隨系統三種模式，選擇會記住；`Ctrl+D` 或標題欄按鈕快速切換 |
| 系統托盤 | 關閉視窗隱藏到托盤並繼續下載；左鍵點擊圖示恢復視窗，右鍵選單可隱藏、切換主題或完全結束 |
| 系統整合 | 開啟下載資料夾、開啟已完成檔案；任務狀態保存至磁碟 |

## 技術棧

| 層次 | 技術 |
| --- | --- |
| 桌面框架 | Tauri v2（`cargo create-tauri-app` 官方模板） |
| 後端 | Rust、`reqwest`、`tokio`、`serde` |
| 前端 | Vue 3、Vite 8、`@tauri-apps/api` |
| IPC | Tauri commands（`invoke`）+ `capabilities/default.json` 權限清單 |

## 環境需求

| 依賴 | 版本 / 說明 |
| --- | --- |
| Node.js | **22 以上**（Vite 8 需要 Node 22 的 `util.styleText`） |
| npm | 10 以上 |
| Rust | 1.77.2 以上（本專案在 1.97 驗證） |
| Linux 系統庫 | `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev` 等 Tauri v2 官方前置依賴 |
| Linux 托盤執行庫 | 執行時需要 `libayatana-appindicator3.so.1`（或相容的 `libappindicator3.so.1`）以及桌面環境提供的系統托盤 / StatusNotifier 宿主 |

> 本儲存庫在開發機（UOS，GLib 2.58 / WebKitGTK 4.0）上帶有額外的本機相容設定，詳見 [建置與環境調適](#建置與環境調適)。在具備 WebKitGTK 4.1 的標準發行版上可直接移除這些設定。

## 快速開始

### 開發模式

```bash
npm install
npm run tauri dev
```

`tauri dev` 會自動啟動 Vite 開發伺服器（1420 埠）並編譯執行桌面應用，前端修改即時更新。

### 建置可執行檔

```bash
npm run tauri build -- --no-bundle
```

`--no-bundle` 表示只產生可執行檔、不打包安裝檔；產出位於 `src-tauri/target/release/openidm`（Linux）。

等效的手動步驟：

```bash
npm run build
cd src-tauri
cargo build --release --features tauri/custom-protocol
```

> **關鍵點**：是否把 `frontendDist`（`dist/`）嵌入程式由 `tauri/custom-protocol` feature 決定，與 debug/release 無關。一般的 `cargo build` 編出的程式仍會去連 `devUrl`（1420 埠），沒有前端服務時會顯示 `Could not connect: Connection refused`。`npm run tauri build` 會自動帶上這個 feature。

### 預先編譯的 Windows 版本

`dist-windows/` 是一個可直接執行的發佈資料夾，存放交叉編譯的 x86_64 Windows 版本：

- `OpenIDM.exe` — PE32+ 圖形介面程式（`x86_64-pc-windows-gnu`），已嵌入前端。
- `WebView2Loader.dll` — **必須與 .exe 放在同一目錄**（GNU 目標動態連結它）。
- `README.txt` — 簡要執行說明；`OpenIDM-windows-x86_64.zip` 是整個資料夾的壓縮檔。

**請複製或散佈整個資料夾（或 .zip），不要只拿 `OpenIDM.exe`**，否則 Windows 會提示「找不到 WebView2Loader.dll」。Windows 10/11 通常已內建微軟 **WebView2 Runtime**；若程式仍無法啟動，請從[下方下載網址](#webview2-runtime-下載網址)安裝。建置命令、所需依賴、macOS 說明與完整封裝清單請見[交叉編譯與各平台封裝](#交叉編譯與各平台封裝)。

### WebView2 Runtime 下載網址

微軟官方下載頁提供三種語言（`#download` 區塊列出各安裝程式）：

- [English](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download)
- [簡體中文](https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download)
- [繁體中文](https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download)
- [Evergreen 啟動程式直連](https://go.microsoft.com/fwlink/p/?LinkId=2124703)（`MicrosoftEdgeWebview2Setup.exe`）

頁面提供三種方式：**Evergreen 啟動程式**（小型線上安裝程式，建議）、**Evergreen 獨立安裝程式**（離線安裝，x86/x64/ARM64）與**固定版本**（隨應用程式封裝指定版本執行環境）。OpenIDM 使用 Evergreen 啟動程式或獨立安裝程式即可。

## 專案結構

```
.
├── package.json / package-lock.json     # 前端依賴與指令稿
├── index.html / vite.config.js
├── public/                             # 靜態資源
├── src/                                # Vue 3 前端
│   ├── main.js / App.vue / style.css
│   ├── i18n.js                         # en / zh-CN / zh-TW 字典與語言狀態
│   ├── assets/                         # 應用圖示等資源
│   ├── store/downloader.js             # 狀態與 invoke 封裝
│   └── components/                     # 選單列、工具列、任務表、波形圖、對話框等
├── src-tauri/                          # Rust 後端
│   ├── Cargo.toml / Cargo.lock
│   ├── build.rs / tauri.conf.json
│   ├── capabilities/default.json       # Tauri v2 權限清單
│   ├── icons/                          # 全套應用圖示
│   └── src/{lib.rs,main.rs,engine.rs}  # 命令註冊 / 入口 / 下載引擎
├── scripts/generate-icons.py           # 重新產生全套圖示
├── docs/screenshots/                   # README 截圖
├── dist-windows/                       # Windows 發佈資料夾（exe + DLL + zip）
├── README.md / README.zh-CN.md / README.zh-TW.md
├── .cargo/config.toml                  # 本機無 root 時的本機系統庫設定（不納入版本管理）
└── .deps/                              # 解包的本機系統開發庫（不納入版本管理）
```

設定採用 Tauri v2 的 `devUrl` / `frontendDist` / `app.windows` / `bundle`；Rust 入口依官方模板拆為 `lib.rs`（`pub fn run`）與 `main.rs`；前端 `invoke` 來自 `@tauri-apps/api/core`。

應用圖示為自行設計的藍色漸層下載箭頭，產生指令稿見 `scripts/generate-icons.py`（需 Pillow）：

```bash
python3 scripts/generate-icons.py
```

## 使用說明

| 項目 | 預設值 / 操作 |
| --- | --- |
| 下載資料夾 | `$HOME/Downloads`（Windows 為 `%USERPROFILE%\Downloads`） |
| 任務狀態檔 | `$HOME/.local/share/openidm/tasks.json`（Windows 為 `%USERPROFILE%` 下相同結構） |
| 新增任務 | `Ctrl+N` 或工具列「新增下載」 |
| 連線數 | 新增任務時設定，1–16，預設 8 |
| 任務操作 | 雙擊任務列開始/開啟檔案，右鍵選單支援暫停、重試、刪除、開啟目錄等 |
| 刪除任務 | 在對話框中確認；僅當也要刪除已完成檔案時，才勾選「同時刪除硬碟上的檔案」 |
| 波形圖 | 圖表右側「收合 / 展開」，狀態保存在 localStorage |
| 介面語言 | 標題欄右上角下拉選單，或「檢視(V)」選單；預設英文，「跟隨系統」依系統語言自動選擇 |
| 介面主題 | 「檢視(V)」選單，或標題欄右側「☾ 夜間 / ☀ 淺色」按鈕，或 `Ctrl+D` |
| 關閉視窗 | 隱藏到系統托盤，下載任務在背景繼續；**滑鼠左鍵點擊托盤圖示**恢復視窗 |
| 完全結束 | **右鍵托盤圖示 →「完全結束」**；也可用「檔案(F) → 結束 OpenIDM」 |
| 自訂 UA | 啟動前設定 `OPENIDM_USER_AGENT` 環境變數，覆寫預設 Chrome UA，用於特殊站台 |

目前環境若設定了 `HTTP_PROXY` / `HTTPS_PROXY`，執行前需清除，否則 WebKit 載入頁面會被代理攔截：

```bash
env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy ./target/release/openidm
```

## 建置與環境調適

以下內容僅針對本儲存庫的開發機（UOS：GLib 2.58 / WebKitGTK 4.0 / glibc 2.28）。Tauri v2 官方要求 WebKitGTK 4.1（GLib ≥ 2.70、glibc ≥ 2.36），本機的 Debian 套件無法直接使用，因此在不改變官方專案結構的前提下做了本機調適，全部位於 `.deps/`、`.cargo/config.toml` 與 Rust 依賴鎖定中：這兩個路徑包含開發機絕對路徑，均已排除在版本管理之外，全新 clone 不會包含它們。

- `.deps/root/.../pkgconfig/` 提供 `webkit2gtk-4.1` 等相容 `.pc` 描述，指向本機 4.0 / libsoup2.4 庫；同名 `.so` 軟鏈補齊連結名稱。
- `.deps/openidm_compat.c` 編譯為 `libopenidm_compat.a`，為 5 個新版本才有的符號（如 `g_uri_error_quark`、`webkit_uri_scheme_request_get_http_body`）提供樁實作。
- `src-tauri/Cargo.toml` 與 `Cargo.lock` 把 Tauri 依賴固定在 2.0 系列，與本機 gtk-rs 0.18 棧匹配；`edition` 用 2021（舊版 tauri-build 不辨識 2024）。`tauri` 開啟 `tray-icon` feature 以支援系統托盤，Linux 下由 `libappindicator` 提供實作。
- `tauri.conf.json` 中啟用 CSP 且 `connect-src` 只允許 `'self'`：本機 WebKitGTK 4.0 無法傳遞自訂協定 POST 的 body，此設定讓 Tauri 自動回退到官方支援的 `postMessage` IPC 通道，保證命令參數完整送達。

在具備 WebKitGTK 4.1 的系統上，可直接刪掉 `.deps/`、`.cargo/config.toml` 與 `Cargo.toml` 中的 `tauri-runtime-wry` 版本限制，並把 Tauri 依賴改回官方模板的 `"2"`；此時也可將 `tauri.conf.json` 的 `app.security.csp` 改回 `null`，讓 IPC 使用預設的自訂協定通道（保留 CSP 同樣可用，只是走 `postMessage` 通道）。

其他本機限制：

- 沙箱停用 inotify，`npm run tauri dev` 的檔案監看器會回報 `Too many open files`；改用 `npm run dev` + `cargo run` 兩步等效啟動。
- Node 21 或更低版本下 Vite 8 會回報 `ERR_INVALID_ARG_VALUE`，請使用 Node 22+。

## 各平台原生建置

在目標系統上直接編譯時不需要任何交叉工具鏈：`npm run tauri build` 會執行 `npm run build`、透過 `tauri/custom-protocol` 嵌入 `dist/`、編譯本機二進位並呼叫 Tauri bundler。`.deps/`、`.cargo/config.toml` 與 mingw 只用於本專案舊版 WebKitGTK 開發機的相容設定與交叉編譯。

| 系統 | 需安裝的系統依賴 | 預設 Rust target | 產生的安裝包 |
| --- | --- | --- | --- |
| Linux | WebKitGTK 4.1、GTK 3、appindicator、`build-essential`、`pkg-config` | 本機 target | `.deb`、`.AppImage` |
| Windows | MSVC Build Tools + Windows SDK、WebView2 Runtime | `x86_64-pc-windows-msvc` | `.msi`、NSIS `.exe` |
| macOS | Xcode Command Line Tools | `aarch64` / `x86_64-apple-darwin` | `.app`、`.dmg` |

三個平台都另外需要 Node.js 22+、npm 10+、Rust 1.77.2+（`rustup`）以及 `npm install` 安裝的 `@tauri-apps/cli`。開發模式一致：`npm run tauri dev`（本機因 inotify 不可用，改用 `npm run dev` + `cargo run`）。

### Linux（Debian / Ubuntu）

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
npm install
npm run tauri build                 # 在 src-tauri/target/release/bundle/ 下產生 .deb + .AppImage
npm run tauri build -- --no-bundle  # 只產生 src-tauri/target/release/openidm
```

其他發行版請按 [Tauri v2 官方前置需求](https://tauri.app/start/prerequisites/) 安裝等效套件（`webkit2gtk-4.1`、`gtk3`、`libayatana-appindicator3`、`librsvg2`、`libxdo`、OpenSSL 標頭檔、C/C++ 工具鏈與 `pkg-config`）；首次封裝 AppImage 時 bundler 可能自動下載輔助工具。執行時目標機器需要這些程式庫的動態版本以及相容 StatusNotifier 的托盤宿主；本專案針對 WebKitGTK 4.0 的相容處理請見[建置與環境調適](#建置與環境調適)。

### Windows

安裝 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 並勾選**使用 C++ 的桌面開發**（MSVC 連結器）與 **Windows 10/11 SDK**，另需 Node.js 22+ 與 `rustup`（預設 target 已是 `x86_64-pc-windows-msvc`，必要時執行 `rustup target add x86_64-pc-windows-msvc`）。建置機與目標機都必須有 **[WebView2 Runtime](https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download)**；Windows 11 與已更新的 Windows 10 通常內建。

```powershell
npm install
npm run tauri build                 # 在 src-tauri\target\release\bundle\ 下產生 .msi 與 NSIS 安裝包
npm run tauri build -- --no-bundle  # 只產生 src-tauri\target\release\openidm.exe
```

MSVC 目標靜態連結 `WebView2Loader`，因此 `openidm.exe` 可以單獨執行，不需要 `WebView2Loader.dll`（該 DLL 是 `x86_64-pc-windows-gnu` 交叉建置才需要的）；但 WebView2 Runtime 仍然必需，NSIS/MSI 安裝包還會附上微軟的 WebView2 引導程式。原生建置不涉及 MinGW-w64、`cd /tmp` 或 `.cargo/config.toml` 調整。

### macOS

```bash
xcode-select --install   # Xcode Command Line Tools（Apple SDK、clang、codesign）
npm install
npm run tauri build      # 在 src-tauri/target/<target>/release/bundle/ 下產生 .app + .dmg
```

rustup 會自動安裝本機架構的 target（Apple Silicon 為 `aarch64-apple-darwin`，Intel 為 `x86_64-apple-darwin`）；若要建置 `universal-apple-darwin` 通用二進位，再 `rustup target add` 另一個 target。系統內建 WKWebView 是唯一的 WebView 依賴，無需安裝執行環境或額外 DLL。對外散佈請設定 Apple 簽章身分與公證憑據，避免被 Gatekeeper 攔截。

## 交叉編譯與各平台封裝

### 平台支援一覽

| 平台 | 建置主機 | Rust target | 使用的 WebView | 交付形式 |
| --- | --- | --- | --- | --- |
| Linux x86_64 | Linux | 本機 target | WebKitGTK 4.1 | `openidm`（或 `.deb` / `.AppImage`） |
| Windows x86_64 | Linux（交叉）或 Windows | `x86_64-pc-windows-gnu` | WebView2 | `OpenIDM.exe` **+ `WebView2Loader.dll`** |
| macOS（Apple Silicon / Intel） | **僅限 macOS** | `aarch64-apple-darwin` / `x86_64-apple-darwin` | 系統 WKWebView | `OpenIDM.app` / `.dmg` |

下載引擎沒有平台假設；`src-tauri/src/lib.rs` 與 `src-tauri/src/engine.rs` 只在系統 API 不同處使用 `#[cfg(...)]`（托盤啟動、`xdg-open` / `open` / `explorer`）。Tauri v2 原生支援這三個平台。

### 所有建置共有的前置條件

| 依賴 | 說明 |
| --- | --- |
| Node.js 22+ / npm 10+ | `npm install`；Vite 8 需要 Node 22 |
| Rust 1.77.2+ | `rustup`，以及下表中對應的 target |
| 最新的 `dist/` | 直接呼叫 `cargo` 前先執行 `npm run build`；`--features tauri/custom-protocol` 會把 `dist/` 嵌入程式 |
| `@tauri-apps/cli` | 由 `npm install` 安裝，供 `npm run tauri build` 使用 |

`npm run tauri build` 會執行 `beforeBuildCommand`（`npm run build`）、自動帶上 `--features tauri/custom-protocol`，最後封裝產物。手動呼叫 `cargo build` 時，前端建置與 feature 都要自己處理。

### 從 Linux 交叉編譯 Windows x86_64

**1. 安裝 target 與 MinGW-w64 工具鏈：**

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev
```

沒有 root 時（本專案開發機即如此），把套件解包到本機目錄：

```bash
mkdir -p .deps/mingw && cd .deps/mingw
apt-get download gcc-mingw-w64-x86-64 gcc-mingw-w64-x86-64-posix \
  binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev mingw-w64-common
for f in *.deb; do dpkg-deb -x "$f" .; done
ln -sf x86_64-w64-mingw32-gcc-posix usr/bin/x86_64-w64-mingw32-gcc
cd ../..
```

mingw 工具鏈必須在 `PATH` 中（`x86_64-w64-mingw32-gcc` 作連結器，`windres` 產生 Windows 資源）。

**2. 建置前端並交叉編譯：**

```bash
REPO=$PWD                 # 在專案根目錄執行
npm run build
cd /tmp                   # 離開專案，避免讀到 .cargo/config.toml 中僅適用於 Linux 的 rustflags
PATH="$REPO/.deps/mingw/usr/bin:$PATH" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --manifest-path "$REPO/src-tauri/Cargo.toml" \
  --target x86_64-pc-windows-gnu --release --features tauri/custom-protocol
cd "$REPO"
```

這裡的 `cd /tmp` 是必須的：`.cargo/config.toml` 包含僅適用於 Linux 的 `rustflags`（本機 `openidm_compat` 靜態程式庫與 `rpath`），而 Cargo 是從**目前工作目錄**向上尋找設定檔，僅指定 `--manifest-path` 無法避開它。在沒有該設定檔的一般發行版上可直接於專案根目錄建置；若 mingw 已裝在系統路徑，也可省略 `PATH` 前綴。首次交叉編譯約需數分鐘。

**3. 組裝發佈資料夾——兩個檔案必須放在一起：**

```bash
mkdir -p dist-windows
cp src-tauri/target/x86_64-pc-windows-gnu/release/openidm.exe dist-windows/OpenIDM.exe
cp "$(find ~/.cargo/registry/src -path '*/webview2-com-sys-*/x64/WebView2Loader.dll' | head -1)" dist-windows/
(cd dist-windows && zip -r OpenIDM-windows-x86_64.zip OpenIDM.exe WebView2Loader.dll README.txt)
```

`x86_64-pc-windows-gnu` 目標會匯入 `WebView2Loader.dll`（可在 PE 匯入表中看到）；MSVC 目標是靜態連結該載入器，因此只有 GNU 建置需要附上這個 DLL。mingw 執行環境本身已靜態連結，不需要 `libgcc_s_seh-1.dll` 或 `libwinpthread-1.dll`。Windows 系統 DLL（`kernel32.dll`、`user32.dll`、`ws2_32.dll` 等）與 **WebView2 Runtime** 由作業系統提供；在較舊的機器上若程式無法啟動，請安裝[微軟的「WebView2 Runtime」](https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download)（Evergreen）。

> **封裝規則**：不要單獨散佈 `OpenIDM.exe`。請複製整個 `dist-windows/` 資料夾，或散佈頂層同時含 `OpenIDM.exe` 與 `WebView2Loader.dll` 的 `OpenIDM-windows-x86_64.zip`；否則 Windows 會回報「無法繼續執行程式碼，因為找不到 WebView2Loader.dll」。另一種做法是在 Windows 上執行 `npm run tauri build` 產生 NSIS/MSI 安裝包，安裝程式會自動處理 WebView2 及其載入器。

### macOS

macOS **無法從 Linux 交叉編譯**：需要 Apple SDK、Xcode 工具與 WKWebView，對外散佈還需要簽章。請在 Mac 上建置：

```bash
xcode-select --install                 # Xcode Command Line Tools
rustup target add aarch64-apple-darwin  # Apple Silicon
rustup target add x86_64-apple-darwin   # Intel
npm install
npm run tauri build                     # 本機架構：.app + .dmg
npm run tauri build -- --target aarch64-apple-darwin
npm run tauri build -- --target x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin   # 通用二進位，需要兩個 target
```

產物位於 `src-tauri/target/<target>/release/bundle/macos/OpenIDM.app` 與 `.../bundle/dmg/OpenIDM_0.1.0_<arch>.dmg`。`OpenIDM.app` 是自包含 bundle（`Contents/MacOS/openidm`、`Contents/Info.plist`、`Contents/Resources` 圖示、已嵌入的前端）；應散佈 `.app`（或 `.dmg` / `.app.tar.gz`），不要只拿 `Contents/MacOS/openidm` 裸程式，否則 Dock 圖示、托盤與 bundle 中繼資料都會遺失。Tauri v2 使用系統 WKWebView，**無需額外安裝 WebView 執行環境或 DLL**，系統需求為 macOS 10.15+。沒有 Apple 開發者簽章/公證時，Gatekeeper 會要求使用者首次啟動時「右鍵 → 開啟」；正式發佈請在 Tauri bundler 中設定 `APPLE_SIGNING_IDENTITY` 與公證憑據。

### Linux

```bash
npm run tauri build                     # 產生 .deb + .AppImage
npm run tauri build -- --no-bundle      # 僅產生 src-tauri/target/release/openidm
```

目標機器需要 `libwebkit2gtk-4.1.so.0`、`libgtk-3.so.0`、`libsoup-3.0.so.0`、`libayatana-appindicator3.so.1`（或 `libappindicator3.so.1`）以及相容 StatusNotifier 的托盤宿主；開啟資料夾使用 `xdg-open`。`.deb` / `.AppImage` 會宣告或攜帶其中大部分依賴。本專案針對舊版 WebKitGTK 4.0 的相容處理請見[建置與環境調適](#建置與環境調適)。

### 發佈清單

| 平台 | 必須放在一起的檔案 | 目標機器上額外的執行環境 |
| --- | --- | --- |
| Windows（GNU 交叉建置） | `OpenIDM.exe`、`WebView2Loader.dll`，可選 `README.txt` | WebView2 Runtime + 系統 DLL |
| macOS | `OpenIDM.app`（或 `.dmg`） | 無（系統 WKWebView）；建議簽章 |
| Linux | `openidm` 或 `.deb` / `.AppImage` | WebKitGTK 4.1、GTK 3、appindicator、托盤宿主 |

任務狀態與下載檔案都在程式之外：`<home>/.local/share/openidm/tasks.json` 與 `<home>/Downloads`（Linux/macOS 用 `$HOME`，Windows 用 `%USERPROFILE%`），因此升級或搬移時只需複製上述程式檔案。

## 貢獻指南

歡迎提交 Issue 與 Pull Request。建議流程：

1. Fork 儲存庫並建立特性分支；
2. 前端修改後執行 `npm run build`，後端修改後執行 `cargo build`；
3. 提交前確保 `npm run build` 與 `cargo build` 均通過；
4. 在 PR 中說明變更內容與驗證方式。

程式碼約定：Rust 側使用 `cargo fmt`；前端保持 Vue 3 `<script setup>` 與現有元件劃分；新增 Tauri 命令需同步 `generate_handler!` 註冊，涉及權限的需在 `capabilities/default.json` 中宣告。新增介面文案應同時補進 `src/i18n.js` 的三份字典，托盤文案還要同步 `src-tauri/src/lib.rs` 的 `tray_text()`。

## 授權

[MIT](LICENSE) © OpenIDM contributors

## 致謝

- [Tauri](https://tauri.app/) 與 [create-tauri-app](https://github.com/tauri-apps/create-tauri-app)
- [Vue.js](https://vuejs.org/) / [Vite](https://vite.dev/)
- 介面設計參考經典 Internet Download Manager 的互動配置
