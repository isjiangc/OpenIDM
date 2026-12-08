OpenIDM 0.1.0 - Windows x86_64 (target: x86_64-pc-windows-gnu)

IMPORTANT - KEEP THESE TWO FILES IN THE SAME FOLDER:
  OpenIDM.exe          the application, frontend already embedded
  WebView2Loader.dll   runtime library required by this GNU build

Do NOT copy OpenIDM.exe alone. Windows will say "The code execution cannot
proceed because WebView2Loader.dll was not found". Copy the whole folder or
use OpenIDM-windows-x86_64.zip, which contains the complete folder.

Requirements on the Windows machine:
  - Windows 10/11, x86_64
  - Microsoft WebView2 Runtime (Evergreen), normally preinstalled.
    Install it from Microsoft if the application does not start.

WebView2 Runtime official download pages (choose your language):
  English:     https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download
  简体中文:    https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download
  繁體中文:    https://developer.microsoft.com/zh-tw/microsoft-edge/webview2/#download
  Evergreen Bootstrapper (direct download of MicrosoftEdgeWebview2Setup.exe):
               https://go.microsoft.com/fwlink/p/?LinkId=2124703
The page also offers an offline Standalone Installer (x86/x64/ARM64).

The task list is stored in %USERPROFILE%\.local\share\openidm\tasks.json
and downloads default to %USERPROFILE%\Downloads.

简体中文：
OpenIDM.exe 与 WebView2Loader.dll 必须放在同一个目录，请勿只复制 exe；
若提示缺少 WebView2Loader.dll 或程序无法启动，请安装微软 WebView2 Runtime。
完整的交叉编译命令、依赖与各平台打包清单见 README.md / README.zh-CN.md /
README.zh-TW.md 的「交叉编译与各平台打包」章节。
