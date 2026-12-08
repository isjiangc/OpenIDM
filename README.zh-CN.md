# OpenIDM

> 一个使用 Rust + Tauri v2 + Vue 3 构建的开源下载管理器，提供 IDM 风格的桌面体验。

![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Vue 3](https://img.shields.io/badge/Vue-3-42B883?logo=vue.js&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.77%2B-DEA584?logo=rust&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)

<p align="center"><img src="src-tauri/icons/icon.png" alt="OpenIDM 图标" width="96"></p>

**文档语言：** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

## 目录

- [项目简介](#项目简介)
- [界面预览](#界面预览)
- [功能特性](#功能特性)
- [技术栈](#技术栈)
- [环境要求](#环境要求)
- [快速开始](#快速开始)
- [项目结构](#项目结构)
- [使用说明](#使用说明)
- [构建与环境适配](#构建与环境适配)
- [各平台原生编译](#各平台原生编译)
- [交叉编译与各平台打包](#交叉编译与各平台打包)
- [贡献指南](#贡献指南)
- [许可证](#许可证)
- [致谢](#致谢)

## 项目简介

OpenIDM 是一个轻量、跨平台的桌面下载管理器。下载引擎由 Rust 实现，界面使用 Vue 3，通过 Tauri v2 打包为原生应用。项目骨架由官方 `cargo create-tauri-app`（Vue + JavaScript + npm）生成，遵循 Tauri 官方项目结构。

它采用多连接分段下载（默认 8 连接）、支持断点续传与暂停/继续，并提供实时速度波形图、任务分类与搜索、状态持久化等能力。前端不发起任何网络请求，下载全部由 Rust 后端完成。

软件界面语言**默认为英文**，可随时在 English、简体中文、繁體中文和「跟随系统」之间切换，无需重启。

## 界面预览

![OpenIDM 主界面](docs/screenshots/main-window-zh-CN.png)

*主界面：分类侧栏、任务列表、进度条、实时速度与可折叠的速度波形图。*

![新建下载任务](docs/screenshots/new-task-zh-CN.png)

*新建下载：可指定保存文件名与连接数（1–16）。*

![删除任务确认](docs/screenshots/delete-task-zh-CN.png)

*删除任务会弹出确认框，附带默认不勾选的「同时删除在硬盘上的文件」。*

![夜间模式](docs/screenshots/dark-mode.png)

*夜间模式：主题配色、波形图与对话框同步切换，可选择浅色 / 夜间 / 跟随系统。*

![语言切换](docs/screenshots/language-switch.png)

*标题栏紧凑的语言菜单：English、简体中文、繁體中文、跟随系统，选项文字居中显示。*

## 功能特性

| 类别 | 说明 |
| --- | --- |
| 下载引擎 | HTTP/HTTPS 多连接分段下载（默认 8 连接，可设 1–16） |
| 浏览器式请求 | 所有 HEAD / GET / Range 请求都带 Chrome 风格 User-Agent、`Accept` / `Accept-Language` / `Sec-Fetch-*` 头与同源 `Referer`，避免被 CDN 当作爬虫拦截或限速；可用 `OPENIDM_USER_AGENT` 覆盖 UA |
| 断点续传 | 暂停/继续、失败重试、已下载分段不重复传输 |
| 进度探测 | HEAD 无 `Content-Length` 时用 Range GET 探测总大小；未知大小显示流动进度条 |
| 速度统计 | 按连接独立采样后汇总，停滞连接自动归零；显示总速度、单任务速度与剩余时间 |
| 速度波形图 | 最近 36 秒总速度曲线 + 选中任务速度曲线，支持折叠并记忆状态 |
| 任务管理 | 分类筛选、文件名/地址搜索、右键菜单、批量开始/暂停、清除已完成 |
| 安全删除 | 删除任务需确认，提供默认不勾选的「同时删除在硬盘上的文件」；`.part` 临时文件始终清理 |
| 多语言 | 英文（默认）、简体中文、繁體中文、跟随系统；标题栏下拉框或「视图」菜单即时切换，窗口标题与托盘菜单同步 |
| 界面主题 | 浅色 / 夜间 / 跟随系统三种模式，选择会记住；`Ctrl+D` 或标题栏按钮快速切换 |
| 系统托盘 | 关闭窗口隐藏到托盘并继续下载；左键点击图标恢复窗口，右键菜单可隐藏、切换主题或完全退出 |
| 系统集成 | 打开下载目录、打开已完成文件；任务状态持久化到磁盘 |

## 技术栈

| 层次 | 技术 |
| --- | --- |
| 桌面框架 | Tauri v2（`cargo create-tauri-app` 官方模板） |
| 后端 | Rust、`reqwest`、`tokio`、`serde` |
| 前端 | Vue 3、Vite 8、`@tauri-apps/api` |
| IPC | Tauri commands（`invoke`）+ `capabilities/default.json` 权限清单 |

## 环境要求

| 依赖 | 版本 / 说明 |
| --- | --- |
| Node.js | **22 及以上**（Vite 8 需要 Node 22 的 `util.styleText`） |
| npm | 10 及以上 |
| Rust | 1.77.2 及以上（本项目在 1.97 验证） |
| Linux 系统库 | `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev` 等 Tauri v2 官方前置依赖 |
| Linux 托盘运行库 | 运行时需要 `libayatana-appindicator3.so.1`（或兼容的 `libappindicator3.so.1`）以及桌面环境提供的系统托盘 / StatusNotifier 宿主 |

> 本仓库在开发机（UOS，GLib 2.58 / WebKitGTK 4.0）上带有额外的本地兼容配置，详见 [构建与环境适配](#构建与环境适配)。在具备 WebKitGTK 4.1 的标准发行版上可直接删除这些配置。

## 快速开始

### 开发模式

```bash
npm install
npm run tauri dev
```

`tauri dev` 会自动启动 Vite 开发服务器（1420 端口）并编译运行桌面应用，前端修改热更新。

### 构建可执行程序

```bash
npm run tauri build -- --no-bundle
```

`--no-bundle` 表示只生成可执行文件、不打安装包；产物位于 `src-tauri/target/release/openidm`（Linux）。

等价的手动步骤：

```bash
npm run build
cd src-tauri
cargo build --release --features tauri/custom-protocol
```

> **关键点**：是否把 `frontendDist`（`dist/`）嵌入程序由 `tauri/custom-protocol` feature 决定，与 debug/release 无关。普通的 `cargo build` 编出的程序仍会去连 `devUrl`（1420 端口），没有前端服务时会显示 `Could not connect: Connection refused`。`npm run tauri build` 会自动带上这个 feature。

### 预编译的 Windows 版本

`dist-windows/` 是一个可直接运行的发布文件夹，存放交叉编译的 x86_64 Windows 版本：

- `OpenIDM.exe` — PE32+ 图形界面程序（`x86_64-pc-windows-gnu`），已嵌入前端。
- `WebView2Loader.dll` — **必须与 .exe 放在同一目录**（GNU 目标动态链接它）。
- `README.txt` — 简要运行说明；`OpenIDM-windows-x86_64.zip` 是整个文件夹的压缩包。

**请复制或分发整个文件夹（或 .zip），不要只拿 `OpenIDM.exe`**，否则 Windows 会提示「找不到 WebView2Loader.dll」。Windows 10/11 通常已自带微软 **WebView2 Runtime**；若程序仍无法启动，请从[下方下载地址](#webview2-runtime-下载地址)安装。构建命令、所需依赖、macOS 说明与完整打包清单见[交叉编译与各平台打包](#交叉编译与各平台打包)。

### WebView2 Runtime 下载地址

微软官方下载页提供三种语言（`#download` 区块列出各安装程序）：

- [英文](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download)
- [简体中文](https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download)
- [繁體中文](https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download)
- [Evergreen 引导程序直链](https://go.microsoft.com/fwlink/p/?LinkId=2124703)（`MicrosoftEdgeWebview2Setup.exe`）

页面提供三种方式：**常青引导程序**（小型在线安装器，推荐）、**常青独立安装程序**（离线安装，x86/x64/ARM64）和**固定版本**（随应用打包指定版本运行时）。OpenIDM 使用常青引导程序或独立安装程序即可。

## 项目结构

```
.
├── package.json / package-lock.json     # 前端依赖与脚本
├── index.html / vite.config.js
├── public/                             # 静态资源
├── src/                                # Vue 3 前端
│   ├── main.js / App.vue / style.css
│   ├── i18n.js                         # en / zh-CN / zh-TW 词典与语言状态
│   ├── assets/                         # 应用图标等资源
│   ├── store/downloader.js             # 状态与 invoke 封装
│   └── components/                     # 菜单栏、工具栏、任务表、波形图、对话框等
├── src-tauri/                          # Rust 后端
│   ├── Cargo.toml / Cargo.lock
│   ├── build.rs / tauri.conf.json
│   ├── capabilities/default.json       # Tauri v2 权限清单
│   ├── icons/                          # 全套应用图标
│   └── src/{lib.rs,main.rs,engine.rs}  # 命令注册 / 入口 / 下载引擎
├── scripts/generate-icons.py           # 重新生成全套图标
├── docs/screenshots/                   # README 截图
├── dist-windows/                       # Windows 发布文件夹（exe + DLL + zip）
├── README.md / README.zh-CN.md / README.zh-TW.md
├── .cargo/config.toml                  # 本机无 root 时的本地系统库配置（不纳入版本管理）
└── .deps/                              # 解包的本地系统开发库（不纳入版本管理）
```

配置采用 Tauri v2 的 `devUrl` / `frontendDist` / `app.windows` / `bundle`；Rust 入口按官方模板拆为 `lib.rs`（`pub fn run`）与 `main.rs`；前端 `invoke` 来自 `@tauri-apps/api/core`。

应用图标为自行设计的蓝色渐变下载箭头，生成脚本见 `scripts/generate-icons.py`（需 Pillow）：

```bash
python3 scripts/generate-icons.py
```

## 使用说明

| 项目 | 默认值 / 操作 |
| --- | --- |
| 下载目录 | `$HOME/Downloads`（Windows 为 `%USERPROFILE%\Downloads`） |
| 任务状态文件 | `$HOME/.local/share/openidm/tasks.json`（Windows 为 `%USERPROFILE%` 下相同结构） |
| 新建任务 | `Ctrl+N` 或工具栏「新建下载」 |
| 连接数 | 新建任务时设置，1–16，默认 8 |
| 任务操作 | 双击任务行开始/打开文件，右键菜单支持暂停、重试、删除、打开目录等 |
| 删除任务 | 在弹框中确认；仅当也要删除已完成文件时，才勾选「同时删除在硬盘上的文件」 |
| 波形图 | 标题栏右侧「折叠 / 展开」，状态保存在 localStorage |
| 界面语言 | 标题栏右上角下拉框，或「视图(V)」菜单；默认英文，「跟随系统」按系统语言自动选择 |
| 界面主题 | 「视图(V)」菜单，或标题栏右侧「☾ 夜间 / ☀ 浅色」按钮，或 `Ctrl+D` |
| 关闭窗口 | 隐藏到系统托盘，下载任务在后台继续；**鼠标左键点击托盘图标**恢复窗口 |
| 完全退出 | **右键托盘图标 →「完全退出」**；也可用「文件(F) → 退出 OpenIDM」 |
| 自定义 UA | 启动前设置 `OPENIDM_USER_AGENT` 环境变量，覆盖默认的 Chrome UA，用于特殊站点 |

当前环境若设置了 `HTTP_PROXY` / `HTTPS_PROXY`，运行前需清除，否则 WebKit 加载页面会被代理拦截：

```bash
env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy ./target/release/openidm
```

## 构建与环境适配

以下内容仅针对本仓库的开发机（UOS：GLib 2.58 / WebKitGTK 4.0 / glibc 2.28）。Tauri v2 官方要求 WebKitGTK 4.1（GLib ≥ 2.70、glibc ≥ 2.36），本机的 Debian 包无法直接使用，因此在不改变官方项目结构的前提下做了本地适配，全部位于 `.deps/`、`.cargo/config.toml` 与 Rust 依赖锁定中：这两个路径包含开发机绝对路径，均已排除在版本管理之外，全新 clone 不会包含它们。

- `.deps/root/.../pkgconfig/` 提供 `webkit2gtk-4.1` 等兼容 `.pc` 描述，指向本机 4.0 / libsoup2.4 库；同名 `.so` 软链补齐链接名。
- `.deps/openidm_compat.c` 编译为 `libopenidm_compat.a`，为 5 个新版本才有的符号（如 `g_uri_error_quark`、`webkit_uri_scheme_request_get_http_body`）提供桩实现。
- `src-tauri/Cargo.toml` 与 `Cargo.lock` 把 Tauri 依赖固定在 2.0 系列，与本机 gtk-rs 0.18 栈匹配；`edition` 用 2021（旧版 tauri-build 不识别 2024）。`tauri` 开启 `tray-icon` feature 以支持系统托盘，Linux 下由 `libappindicator` 提供实现。
- `tauri.conf.json` 中启用 CSP 且 `connect-src` 只允许 `'self'`：本机 WebKitGTK 4.0 无法传递自定义协议 POST 的 body，此配置让 Tauri 自动回退到官方支持的 `postMessage` IPC 通道，保证命令参数完整送达。

在具备 WebKitGTK 4.1 的系统上，可直接删掉 `.deps/`、`.cargo/config.toml` 与 `Cargo.toml` 中的 `tauri-runtime-wry` 版本约束，并把 Tauri 依赖改回官方模板的 `"2"`；此时也可将 `tauri.conf.json` 的 `app.security.csp` 改回 `null`，让 IPC 使用默认的自定义协议通道（保留 CSP 同样可用，只是走 `postMessage` 通道）。

其他本机限制：

- 沙箱禁用 inotify，`npm run tauri dev` 的文件监视器会报 `Too many open files`；改用 `npm run dev` + `cargo run` 两步等价启动。
- Node 21 或更低版本下 Vite 8 会报 `ERR_INVALID_ARG_VALUE`，请使用 Node 22+。

## 各平台原生编译

在目标系统上直接编译时不需要任何交叉工具链：`npm run tauri build` 会执行 `npm run build`、通过 `tauri/custom-protocol` 嵌入 `dist/`、编译本机二进制并调用 Tauri 打包器。`.deps/`、`.cargo/config.toml` 与 mingw 只用于本仓库旧版 WebKitGTK 开发机的兼容配置和交叉编译。

| 系统 | 需安装的系统依赖 | 默认 Rust target | 生成的安装包 |
| --- | --- | --- | --- |
| Linux | WebKitGTK 4.1、GTK 3、appindicator、`build-essential`、`pkg-config` | 本机 target | `.deb`、`.AppImage` |
| Windows | MSVC Build Tools + Windows SDK、WebView2 Runtime | `x86_64-pc-windows-msvc` | `.msi`、NSIS `.exe` |
| macOS | Xcode Command Line Tools | `aarch64` / `x86_64-apple-darwin` | `.app`、`.dmg` |

三个平台都另外需要 Node.js 22+、npm 10+、Rust 1.77.2+（`rustup`）以及 `npm install` 安装的 `@tauri-apps/cli`。开发模式一致：`npm run tauri dev`（本机因 inotify 不可用，改用 `npm run dev` + `cargo run`）。

### Linux（Debian / Ubuntu）

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
npm install
npm run tauri build                 # 在 src-tauri/target/release/bundle/ 下生成 .deb + .AppImage
npm run tauri build -- --no-bundle  # 只生成 src-tauri/target/release/openidm
```

其他发行版请按 [Tauri v2 官方前置依赖](https://tauri.app/start/prerequisites/) 安装等价软件包（`webkit2gtk-4.1`、`gtk3`、`libayatana-appindicator3`、`librsvg2`、`libxdo`、OpenSSL 头文件、C/C++ 工具链与 `pkg-config`）；首次打 AppImage 时打包器可能自动下载辅助工具。运行时目标机器需要这些库的动态版本以及兼容 StatusNotifier 的托盘宿主；本仓库针对 WebKitGTK 4.0 的兼容处理见[构建与环境适配](#构建与环境适配)。

### Windows

安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 并勾选**使用 C++ 的桌面开发**（MSVC 链接器）与 **Windows 10/11 SDK**，另需 Node.js 22+ 与 `rustup`（默认 target 已是 `x86_64-pc-windows-msvc`，必要时执行 `rustup target add x86_64-pc-windows-msvc`）。构建机与目标机都必须有 **[WebView2 Runtime](https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download)**；Windows 11 与已更新的 Windows 10 通常自带。

```powershell
npm install
npm run tauri build                 # 在 src-tauri\target\release\bundle\ 下生成 .msi 与 NSIS 安装程序
npm run tauri build -- --no-bundle  # 只生成 src-tauri\target\release\openidm.exe
```

MSVC 目标静态链接 `WebView2Loader`，因此 `openidm.exe` 可以单独运行，无需 `WebView2Loader.dll`（该 DLL 是 `x86_64-pc-windows-gnu` 交叉构建才需要的）；但 WebView2 Runtime 仍然必需，NSIS/MSI 安装包还会附带微软的 WebView2 引导程序。原生编译不涉及 MinGW-w64、`cd /tmp` 或 `.cargo/config.toml` 调整。

### macOS

```bash
xcode-select --install   # Xcode Command Line Tools（Apple SDK、clang、codesign）
npm install
npm run tauri build      # 在 src-tauri/target/<target>/release/bundle/ 下生成 .app + .dmg
```

rustup 会自动安装本机架构的 target（Apple Silicon 为 `aarch64-apple-darwin`，Intel 为 `x86_64-apple-darwin`）；若要构建 `universal-apple-darwin` 通用二进制，再 `rustup target add` 另一个 target。系统自带 WKWebView 是唯一的 WebView 依赖，无需安装运行时或额外 DLL。对外分发请配置 Apple 签名身份与公证凭据，避免被 Gatekeeper 拦截。

## 交叉编译与各平台打包

### 平台支持一览

| 平台 | 构建主机 | Rust target | 使用的 WebView | 交付形式 |
| --- | --- | --- | --- | --- |
| Linux x86_64 | Linux | 本机 target | WebKitGTK 4.1 | `openidm`（或 `.deb` / `.AppImage`） |
| Windows x86_64 | Linux（交叉）或 Windows | `x86_64-pc-windows-gnu` | WebView2 | `OpenIDM.exe` **+ `WebView2Loader.dll`** |
| macOS（Apple Silicon / Intel） | **仅限 macOS** | `aarch64-apple-darwin` / `x86_64-apple-darwin` | 系统 WKWebView | `OpenIDM.app` / `.dmg` |

下载引擎没有平台假设；`src-tauri/src/lib.rs` 与 `src-tauri/src/engine.rs` 只在系统 API 不同处使用 `#[cfg(...)]`（托盘激活、`xdg-open` / `open` / `explorer`）。Tauri v2 原生支持这三个平台。

### 所有构建共有的前置条件

| 依赖 | 说明 |
| --- | --- |
| Node.js 22+ / npm 10+ | `npm install`；Vite 8 需要 Node 22 |
| Rust 1.77.2+ | `rustup`，以及下表中对应的 target |
| 最新的 `dist/` | 直接调用 `cargo` 前先运行 `npm run build`；`--features tauri/custom-protocol` 会把 `dist/` 嵌入程序 |
| `@tauri-apps/cli` | 由 `npm install` 安装，供 `npm run tauri build` 使用 |

`npm run tauri build` 会执行 `beforeBuildCommand`（`npm run build`）、自动传入 `--features tauri/custom-protocol`，最后打包产物。手动调用 `cargo build` 时，前端构建与 feature 都要自己处理。

### 从 Linux 交叉编译 Windows x86_64

**1. 安装 target 与 MinGW-w64 工具链：**

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev
```

没有 root 时（本仓库开发机即如此），把软件包解包到本地目录：

```bash
mkdir -p .deps/mingw && cd .deps/mingw
apt-get download gcc-mingw-w64-x86-64 gcc-mingw-w64-x86-64-posix \
  binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev mingw-w64-common
for f in *.deb; do dpkg-deb -x "$f" .; done
ln -sf x86_64-w64-mingw32-gcc-posix usr/bin/x86_64-w64-mingw32-gcc
cd ../..
```

mingw 工具链必须在 `PATH` 中（`x86_64-w64-mingw32-gcc` 作链接器，`windres` 生成 Windows 资源）。

**2. 构建前端并交叉编译：**

```bash
REPO=$PWD                 # 在项目根目录执行
npm run build
cd /tmp                   # 离开仓库，避免读到 .cargo/config.toml 里仅适用于 Linux 的 rustflags
PATH="$REPO/.deps/mingw/usr/bin:$PATH" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --manifest-path "$REPO/src-tauri/Cargo.toml" \
  --target x86_64-pc-windows-gnu --release --features tauri/custom-protocol
cd "$REPO"
```

这里的 `cd /tmp` 是必须的：`.cargo/config.toml` 包含仅适用于 Linux 的 `rustflags`（本机 `openidm_compat` 静态库与 `rpath`），而 Cargo 从**当前工作目录**向上查找配置文件，仅指定 `--manifest-path` 不能绕过它。在没有该配置文件的常规发行版上可以直接在项目根目录构建；若 mingw 已装到系统路径，也可省略 `PATH` 前缀。首次交叉编译约需几分钟。

**3. 组装发布文件夹——两个文件必须放在一起：**

```bash
mkdir -p dist-windows
cp src-tauri/target/x86_64-pc-windows-gnu/release/openidm.exe dist-windows/OpenIDM.exe
cp "$(find ~/.cargo/registry/src -path '*/webview2-com-sys-*/x64/WebView2Loader.dll' | head -1)" dist-windows/
(cd dist-windows && zip -r OpenIDM-windows-x86_64.zip OpenIDM.exe WebView2Loader.dll README.txt)
```

`x86_64-pc-windows-gnu` 目标会导入 `WebView2Loader.dll`（可在 PE 导入表中看到）；MSVC 目标是静态链接该加载器，因此只有 GNU 构建需要附带这个 DLL。mingw 运行时本身已静态链接，无需 `libgcc_s_seh-1.dll` 或 `libwinpthread-1.dll`。Windows 系统 DLL（`kernel32.dll`、`user32.dll`、`ws2_32.dll` 等）与 **WebView2 Runtime** 由操作系统提供；在较旧的机器上若程序无法启动，请安装[微软的「WebView2 Runtime」](https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download)（Evergreen）。

> **打包规则**：不要单独分发 `OpenIDM.exe`。请复制整个 `dist-windows/` 文件夹，或分发顶层同时含 `OpenIDM.exe` 与 `WebView2Loader.dll` 的 `OpenIDM-windows-x86_64.zip`；否则 Windows 会报「无法继续执行代码，因为找不到 WebView2Loader.dll」。另一种做法是在 Windows 上执行 `npm run tauri build` 生成 NSIS/MSI 安装包，安装程序会自动处理 WebView2 及其加载器。

### macOS

macOS **无法从 Linux 交叉编译**：需要 Apple SDK、Xcode 工具与 WKWebView，对外分发还要签名。请在 Mac 上构建：

```bash
xcode-select --install                 # Xcode Command Line Tools
rustup target add aarch64-apple-darwin  # Apple Silicon
rustup target add x86_64-apple-darwin   # Intel
npm install
npm run tauri build                     # 本机架构：.app + .dmg
npm run tauri build -- --target aarch64-apple-darwin
npm run tauri build -- --target x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin   # 通用二进制，需要两个 target
```

产物位于 `src-tauri/target/<target>/release/bundle/macos/OpenIDM.app` 与 `.../bundle/dmg/OpenIDM_0.1.0_<arch>.dmg`。`OpenIDM.app` 是自包含 bundle（`Contents/MacOS/openidm`、`Contents/Info.plist`、`Contents/Resources` 图标、已嵌入的前端）；应分发 `.app`（或 `.dmg` / `.app.tar.gz`），不要只拿 `Contents/MacOS/openidm` 裸程序，否则 Dock 图标、托盘与 bundle 元数据都会丢失。Tauri v2 使用系统 WKWebView，**无需额外安装 WebView 运行时或 DLL**，系统要求 macOS 10.15+。没有 Apple 开发者签名/公证时，Gatekeeper 会要求用户首次启动时「右键 → 打开」；正式发布请在 Tauri bundler 中配置 `APPLE_SIGNING_IDENTITY` 与公证凭据。

### Linux

```bash
npm run tauri build                     # 生成 .deb + .AppImage
npm run tauri build -- --no-bundle      # 仅生成 src-tauri/target/release/openidm
```

目标机器需要 `libwebkit2gtk-4.1.so.0`、`libgtk-3.so.0`、`libsoup-3.0.so.0`、`libayatana-appindicator3.so.1`（或 `libappindicator3.so.1`）以及兼容 StatusNotifier 的托盘宿主；打开目录使用 `xdg-open`。`.deb` / `.AppImage` 会声明或携带其中大部分依赖。本仓库针对旧版 WebKitGTK 4.0 的兼容处理见[构建与环境适配](#构建与环境适配)。

### 发布清单

| 平台 | 必须放在一起的文件 | 目标机器上额外的运行时 |
| --- | --- | --- |
| Windows（GNU 交叉构建） | `OpenIDM.exe`、`WebView2Loader.dll`，可选 `README.txt` | WebView2 Runtime + 系统 DLL |
| macOS | `OpenIDM.app`（或 `.dmg`） | 无（系统 WKWebView）；建议签名 |
| Linux | `openidm` 或 `.deb` / `.AppImage` | WebKitGTK 4.1、GTK 3、appindicator、托盘宿主 |

任务状态与下载文件都在程序之外：`<home>/.local/share/openidm/tasks.json` 与 `<home>/Downloads`（Linux/macOS 用 `$HOME`，Windows 用 `%USERPROFILE%`），因此升级或迁移时只需复制上述程序文件。

## 贡献指南

欢迎提交 Issue 与 Pull Request。建议流程：

1. Fork 仓库并创建特性分支；
2. 前端修改后运行 `npm run build`，后端修改后运行 `cargo build`；
3. 提交前确保 `npm run build` 与 `cargo build` 均通过；
4. 在 PR 中说明变更内容与验证方式。

代码约定：Rust 侧使用 `cargo fmt`；前端保持 Vue 3 `<script setup>` 与现有组件划分；新增 Tauri 命令需同步 `generate_handler!` 注册，涉及权限的需在 `capabilities/default.json` 中声明。新增界面文案应同时补进 `src/i18n.js` 的三份词典，托盘文案还要同步 `src-tauri/src/lib.rs` 的 `tray_text()`。

## 许可证

[MIT](LICENSE) © OpenIDM contributors

## 致谢

- [Tauri](https://tauri.app/) 与 [create-tauri-app](https://github.com/tauri-apps/create-tauri-app)
- [Vue.js](https://vuejs.org/) / [Vite](https://vite.dev/)
- 界面设计参考经典 Internet Download Manager 的交互布局
