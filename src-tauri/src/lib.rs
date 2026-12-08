pub mod engine;

use std::sync::{Arc, Mutex, OnceLock};

use engine::DownloadEngine;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent,
};

type EngineState = Arc<Mutex<DownloadEngine>>;
type LocaleState = Arc<Mutex<String>>;

/// 托盘菜单项句柄，语言切换时原地改文字，避免重建托盘。
/// libappindicator 的固定 DBus 路径 `/org/ayatana/NotificationItem/tray_icon_tray_app`
/// 只能注册一次，删除再新建会导致托盘图标彻底消失。
struct TrayMenuHandles {
    hide: MenuItem<tauri::Wry>,
    theme: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}
type TrayItems = Arc<Mutex<Option<TrayMenuHandles>>>;

static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();

#[derive(Clone, Copy)]
struct TrayText {
    hide: &'static str,
    theme: &'static str,
    quit: &'static str,
    tooltip: &'static str,
    title: &'static str,
}

fn tray_text(locale: &str) -> TrayText {
    match locale {
        "zh-CN" => TrayText {
            hide: "隐藏到系统托盘", theme: "切换夜间 / 浅色模式",
            quit: "完全退出", tooltip: "OpenIDM - 下载管理器", title: "OpenIDM - 下载管理器",
        },
        "zh-TW" => TrayText {
            hide: "隱藏到系統托盤", theme: "切換夜間 / 淺色模式",
            quit: "完全結束", tooltip: "OpenIDM - 下載管理員", title: "OpenIDM - 下載管理員",
        },
        _ => TrayText {
            hide: "Hide to System Tray", theme: "Toggle Dark / Light Mode",
            quit: "Quit", tooltip: "OpenIDM - Download Manager", title: "OpenIDM - Download Manager",
        },
    }
}

#[tauri::command]
fn list_tasks(state: State<'_, EngineState>) -> Result<Vec<engine::DownloadTask>, String> {
    Ok(state.lock().unwrap().tasks())
}

#[tauri::command]
fn add_task(
    url: String,
    name: Option<String>,
    connections: Option<usize>,
    state: State<'_, EngineState>,
) -> Result<String, String> {
    let engine = state.lock().unwrap();
    let id = engine
        .add_task(&url, None, connections.unwrap_or(8))
        .map_err(|e| e.to_string())?;
    if let Some(name) = name.filter(|n| !n.trim().is_empty()) {
        engine.set_name(&id, &name);
    }
    engine.start(&id);
    Ok(id)
}

#[tauri::command]
fn start_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().start(&id);
    Ok(())
}

#[tauri::command]
fn pause_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().pause(&id);
    Ok(())
}

#[tauri::command]
fn resume_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().resume(&id);
    Ok(())
}

#[tauri::command]
fn retry_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().retry(&id);
    Ok(())
}

#[tauri::command]
fn start_all(state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().start_all();
    Ok(())
}

#[tauri::command]
fn pause_all(state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().pause_all();
    Ok(())
}

#[tauri::command]
fn delete_task(id: String, delete_file: Option<bool>, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().remove(&id, delete_file.unwrap_or(false));
    Ok(())
}

#[tauri::command]
fn clear_completed(state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().clear_completed();
    Ok(())
}

#[tauri::command]
fn reveal_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().reveal(&id);
    Ok(())
}

#[tauri::command]
fn open_task(id: String, state: State<'_, EngineState>) -> Result<(), String> {
    state.lock().unwrap().open_file(&id);
    Ok(())
}

#[tauri::command]
fn download_dir() -> Result<String, String> {
    Ok(DownloadEngine::default_download_dir().to_string_lossy().into_owned())
}

#[tauri::command]
fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// 前端切换界面语言时同步窗口标题与系统托盘菜单。
#[tauri::command]
fn set_locale(locale: String, app: AppHandle, state: State<'_, LocaleState>) -> Result<(), String> {
    let changed = {
        let mut current = state.lock().unwrap();
        if *current == locale { false } else { *current = locale.clone(); true }
    };
    let text = tray_text(&locale);
    if let Some(window) = main_window(&app) {
        let _ = window.set_title(text.title);
    }
    if changed {
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_tooltip(Some(text.tooltip));
        }
        if let Some(handles) = app.try_state::<TrayItems>() {
            if let Some(h) = handles.lock().unwrap().as_ref() {
                let _ = h.hide.set_text(text.hide);
                let _ = h.theme.set_text(text.theme);
                let _ = h.quit.set_text(text.quit);
            }
        }
    }
    Ok(())
}

fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = main_window(app) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Linux 上 libappindicator 不会发出 `TrayIconEvent::Click`，托盘宿主的左键激活
/// 以 `org.kde.StatusNotifierItem.Activate` 方法调用到达共享的会话总线连接。
/// 通过 GDBus 消息过滤器捕获它，让左键点击托盘图标显示主窗口。
#[cfg(target_os = "linux")]
mod linux_activate {
    use std::ffi::{c_char, c_int, c_uint, c_void, CStr};

    use crate::{show_main_window, APP_HANDLE};

    type FilterFn = unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut c_void) -> *mut c_void;
    type DestroyNotify = unsafe extern "C" fn(*mut c_void);

    #[link(name = "gio-2.0")]
    extern "C" {
        fn g_bus_get_sync(bus_type: c_int, cancellable: *mut c_void, error: *mut *mut c_void) -> *mut c_void;
        fn g_dbus_connection_add_filter(
            connection: *mut c_void,
            filter: FilterFn,
            user_data: *mut c_void,
            destroy_notify: Option<DestroyNotify>,
        ) -> c_uint;
        fn g_dbus_message_get_message_type(message: *mut c_void) -> c_int;
        fn g_dbus_message_get_interface(message: *mut c_void) -> *const c_char;
        fn g_dbus_message_get_member(message: *mut c_void) -> *const c_char;
        fn g_dbus_message_get_path(message: *mut c_void) -> *const c_char;
    }

    const G_BUS_TYPE_SESSION: c_int = 2;
    const G_DBUS_MESSAGE_TYPE_METHOD_CALL: c_int = 1;
    const ITEM_PATH: &str = "/org/ayatana/NotificationItem/tray_icon_tray_app";

    unsafe fn text(ptr: *const c_char) -> &'static str {
        if ptr.is_null() { return ""; }
        CStr::from_ptr(ptr).to_str().unwrap_or("")
    }

    unsafe extern "C" fn on_message(
        _connection: *mut c_void,
        message: *mut c_void,
        incoming: c_int,
        _user_data: *mut c_void,
    ) -> *mut c_void {
        if incoming != 0 && g_dbus_message_get_message_type(message) == G_DBUS_MESSAGE_TYPE_METHOD_CALL {
            let member = text(g_dbus_message_get_member(message));
            let iface = text(g_dbus_message_get_interface(message));
            let path = text(g_dbus_message_get_path(message));
            if iface == "org.kde.StatusNotifierItem"
                && (member == "Activate" || member == "XAyatanaActivate")
                && path == ITEM_PATH
            {
                if let Some(app) = APP_HANDLE.get() {
                    show_main_window(app);
                }
            }
        }
        message
    }

    pub fn install() {
        unsafe {
            let connection = g_bus_get_sync(G_BUS_TYPE_SESSION, std::ptr::null_mut(), std::ptr::null_mut());
            if !connection.is_null() {
                g_dbus_connection_add_filter(connection, on_message, std::ptr::null_mut(), None);
            }
        }
    }
}

fn build_tray(app: &AppHandle, text: TrayText) -> tauri::Result<TrayMenuHandles> {
    let hide = MenuItem::with_id(app, "hide", text.hide, true, None::<&str>)?;
    let theme = MenuItem::with_id(app, "theme", text.theme, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", text.quit, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&hide, &sep1, &theme, &sep2, &quit])?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip(text.tooltip)
        .menu(&menu)
        .menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "hide" => { if let Some(window) = main_window(app) { let _ = window.hide(); } }
            "theme" => { let _ = app.emit("toggle-theme", ()); }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(TrayMenuHandles { hide, theme, quit })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Arc::new(Mutex::new(DownloadEngine::new())))
        .manage(Arc::new(Mutex::new(String::from("en"))))
        .manage(Arc::new(Mutex::new(None::<TrayMenuHandles>)))
        .setup(|app| {
            let _ = APP_HANDLE.set(app.handle().clone());
            #[cfg(target_os = "linux")]
            linux_activate::install();
            let handles = build_tray(app.handle(), tray_text("en"))?;
            if let Some(state) = app.try_state::<TrayItems>() {
                *state.lock().unwrap() = Some(handles);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // 关闭窗口只隐藏到系统托盘，下载任务继续运行。
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_tasks,
            add_task,
            start_task,
            pause_task,
            resume_task,
            retry_task,
            start_all,
            pause_all,
            delete_task,
            clear_completed,
            reveal_task,
            open_task,
            download_dir,
            hide_window,
            quit_app,
            set_locale,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenIDM");
}
