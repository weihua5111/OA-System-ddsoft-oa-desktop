#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    window::Color,
    webview::{NewWindowFeatures, NewWindowResponse, WebviewBuilder},
    AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, PhysicalPosition,
    PhysicalSize, Url, Webview, WebviewUrl, WebviewWindowBuilder, WindowEvent, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// 主窗口默认加载的地址，改这一行即可切换服务端。
const DEFAULT_URL: &str = "http://113.250.182.194:9527";
const WINDOW_LABEL: &str = "main";
/// 顶部工具栏（页签 + 地址栏）所在的本地 webview
const CHROME_LABEL: &str = "chrome";
const WINDOW_TITLE: &str = "DDSOFT办公";
/// 联调/换服时可临时用环境变量覆盖默认地址，不必重新编译。
const URL_ENV: &str = "OA_DESKTOP_URL";
/// 工具栏总高度：只保留一行页签（36→40 取决于 ui/chrome.html 的 .bar 高度），两边必须一致
const TOOLBAR_H: f64 = 40.0;
const MIN_W: f64 = 1000.0;
const MIN_H: f64 = 640.0;
const TAB_EVENT: &str = "tabs:update";
/// 页签右键菜单是一个独立的无边框透明小窗口（40px 高的工具栏放不下下拉菜单）
const MENU_LABEL: &str = "tabmenu";
const MENU_W: f64 = 200.0;
const MENU_H: f64 = 172.0;
/// 主页右侧下拉（后退/前进/刷新/技术支持/清缓存/配置主页）也是一个独立透明小窗，标签 `navmenu`
const NAV_MENU_LABEL: &str = "navmenu";
const NAV_MENU_W: f64 = 190.0;
/// 下拉高度按 HTML 内容算：6 个 30px 菜单项 + 4 条 9px 分隔线 + body 上下 8px + 卡片上下 6px + 卡片 1px 边框 = 246
const NAV_MENU_H: f64 = 246.0;
/// 「技术支持」说明窗口（与 OA 前端登录页弹框同款内容，独立本地窗口）
const SUPPORT_LABEL: &str = "support";
const SUPPORT_W: f64 = 760.0;
const SUPPORT_H: f64 = 660.0;
/// 「配置主页」窗口（本地页，临时把工具栏 ⌂ 打开的主页换成别的地址，也可以清除回默认）
const HOME_LABEL: &str = "homecfg";
const HOME_W: f64 = 520.0;
const HOME_H: f64 = 300.0;
/// 自定义主页落盘文件名：放在 app_config_dir，和浏览数据无关，清缓存不会丢
const HOME_FILE: &str = "home-url.txt";
/// 托盘图标 id
const TRAY_ID: &str = "oa-tray";
/// 开机自启拉起应用时带的参数：带这个参数就只驻留托盘、不弹主窗口
const AUTOSTART_ARG: &str = "--autostart";

/// 设置 OA_DESKTOP_LOG=1 后把标签/窗口动作追加写到 D:\dev\_logs\cmd.log，便于排查
fn trace(msg: &str) {
    if std::env::var("OA_DESKTOP_LOG").is_err() {
        return;
    }
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(r"D:\dev\_logs\cmd.log")
    {
        let _ = writeln!(file, "{msg}");
    }
}

#[derive(Default)]
struct Shell {
    seq: AtomicU32,
    tabs: Mutex<Vec<TabEntry>>,
    webviews: Mutex<HashMap<String, Webview<Wry>>>,
    active: Mutex<Option<String>>,
    /// 右键菜单点的是哪个标签（原生菜单回调里取用）
    menu_target: Mutex<Option<String>>,
}

struct TabEntry {
    label: String,
    title: String,
    url: String,
}

#[derive(Serialize, Clone)]
struct TabInfo {
    label: String,
    title: String,
    url: String,
    active: bool,
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .manage(Shell::default())
        .invoke_handler(tauri::generate_handler![
            tabs_snapshot,
            new_tab,
            switch_tab,
            close_tab,
            tab_menu,
            tab_menu_action,
            navigate,
            go_home,
            go_back,
            go_forward,
            reload_active,
            nav_menu,
            nav_menu_action,
            home_config_get,
            home_config_set,
            home_config_clear,
            win_minimize,
            win_toggle_max,
            win_close
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            let window = tauri::window::WindowBuilder::new(app, WINDOW_LABEL)
                .title(WINDOW_TITLE)
                .inner_size(1280.0, 800.0)
                .min_inner_size(MIN_W, MIN_H)
                .center()
                // 去掉系统标题栏：最小化/最大化/关闭由工具栏自绘（见 ui/chrome.html）
                .decorations(false)
                .shadow(true)
                .build()?;

            // 顶部工具栏（本地页，只它有 IPC 权限）
            window.add_child(
                WebviewBuilder::new(CHROME_LABEL, WebviewUrl::App("chrome.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(1280.0, TOOLBAR_H),
            )?;

            create_tab(&handle, resolve_home(&handle), true);
            apply_layout(&handle);

            // 两个自绘弹出菜单：页签右键菜单、主页右侧导航下拉。
            // 都是无边框 + 透明底色（只显示 HTML 里的圆角卡片），失焦自动收起。
            for (label, title, page, width, height) in [
                (MENU_LABEL, "标签菜单", "menu.html", MENU_W, MENU_H),
                (NAV_MENU_LABEL, "导航菜单", "navmenu.html", NAV_MENU_W, NAV_MENU_H),
            ] {
                let popup = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
                    .title(title)
                    .inner_size(width, height)
                    .decorations(false)
                    .transparent(true)
                    .background_color(Color(0, 0, 0, 0))
                    .shadow(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(false)
                    .visible(false)
                    .focused(false)
                    .build()?;

                let popup_handle = handle.clone();
                let popup_label = label.to_string();
                popup.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Focused(false)) {
                        if let Some(win) = popup_handle.get_webview_window(&popup_label) {
                            let _ = win.hide();
                        }
                    }
                });
            }

            // 开机自启：只在第一次运行时默认打开（写 HKCU 注册表，不需要管理员权限），
            // 之后完全尊重用户在托盘菜单里的选择；已开启时顺手把路径刷新成当前 exe。
            let autolaunch = handle.autolaunch();
            let seeded = handle
                .path()
                .app_config_dir()
                .map(|dir| dir.join("autostart-seeded"))
                .ok();
            let first_run = seeded.as_ref().map(|flag| !flag.exists()).unwrap_or(true);
            if first_run {
                if let Err(err) = autolaunch.enable() {
                    eprintln!("开启开机自启失败: {err}");
                }
                if let Some(flag) = &seeded {
                    if let Some(dir) = flag.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    let _ = std::fs::write(flag, "1");
                }
            } else if autolaunch.is_enabled().unwrap_or(false) {
                // 安装位置/换盘后把自启项指向当前 exe
                let _ = autolaunch.enable();
            }
            build_tray(app)?;

            let layout_handle = handle.clone();
            let close_handle = handle.clone();
            window.on_window_event(move |event| match event {
                // 点 ✕ / Alt+F4 都不退出，只是收进托盘继续后台运行
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    if let Some(window) = close_handle.get_window(WINDOW_LABEL) {
                        let _ = window.hide();
                    }
                    if let Some(menu) = close_handle.get_webview_window(MENU_LABEL) {
                        let _ = menu.hide();
                    }
                    if let Some(menu) = close_handle.get_webview_window(NAV_MENU_LABEL) {
                        let _ = menu.hide();
                    }
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    apply_layout(&layout_handle);
                }
                _ => {}
            });

            // 由开机自启拉起时只驻留托盘，不弹窗打扰登录
            if std::env::args().any(|arg| arg == AUTOSTART_ARG) {
                let _ = window.hide();
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Tauri 应用启动失败");
}

/// 托盘图标 + 右键菜单（显示主窗口 / 开机自启开关 / 退出）
fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItemBuilder::with_id("tray_show", "显示主窗口").build(app)?;
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItemBuilder::with_id("tray_autostart", "开机自动启动")
        .checked(autostart_on)
        .build(app)?;
    let quit = MenuItemBuilder::with_id("tray_quit", "退出").build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&show)
        .separator()
        .item(&autostart)
        .separator()
        .item(&quit)
        .build()?;

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("缺少应用图标".into()))?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip(WINDOW_TITLE)
        // 左键单击只打开窗口，右键才弹菜单
        .show_menu_on_left_click(false)
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_show" => show_main_window(app),
            "tray_autostart" => {
                let autolaunch = app.autolaunch();
                let enabled = autolaunch.is_enabled().unwrap_or(false);
                let result = if enabled {
                    autolaunch.disable()
                } else {
                    autolaunch.enable()
                };
                if let Err(err) = result {
                    eprintln!("切换开机自启失败: {err}");
                }
            }
            "tray_quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

/// 从托盘恢复主窗口（保持原来的标签页状态）
fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window(WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        apply_layout(app);
    }
}

/// 地址栏输入容错：没写协议头就按 http 处理
fn normalize_url(raw: &str) -> Option<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    candidate.parse().ok()
}

/// 自定义主页的落盘位置（app_config_dir 下的小文本文件）
fn home_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(HOME_FILE))
}

/// 读「配置主页」里保存的地址；没配过、文件读不到、内容不是合法地址都当作没配
fn saved_home(app: &AppHandle) -> Option<Url> {
    let raw = std::fs::read_to_string(home_file(app)?).ok()?;
    normalize_url(&raw)
}

/// 当前生效的主页，优先级：自定义主页（配置主页里保存的）> 启动参数 OA_DESKTOP_URL（联调换服）> 内置默认地址。
/// 也就是说：配了就一定用配置，没配才回落到默认。
fn resolve_home(app: &AppHandle) -> Url {
    if let Some(url) = saved_home(app) {
        return url;
    }
    if let Some(url) = std::env::var(URL_ENV).ok().and_then(|raw| normalize_url(&raw)) {
        return url;
    }
    DEFAULT_URL.parse().expect("DEFAULT_URL 不是合法地址")
}

/// 是不是空白地址（window.open('') / window.open('about:blank') 这类）。
/// 这种新窗口请求只会得到一个永远空白的标签页：壳拒掉原请求后网页拿不到窗口句柄，
/// 没法再往里写内容或赋地址，所以干脆不建标签。
fn is_blank_url(url: &Url) -> bool {
    url.as_str().is_empty() || url.scheme() == "about"
}

fn snapshot(app: &AppHandle) -> Vec<TabInfo> {
    let shell = app.state::<Shell>();
    let active = shell.active.lock().unwrap().clone();
    let tabs = shell.tabs.lock().unwrap();
    tabs.iter()
        .map(|tab| TabInfo {
            label: tab.label.clone(),
            title: tab.title.clone(),
            url: tab.url.clone(),
            active: active.as_deref() == Some(tab.label.as_str()),
        })
        .collect()
}

fn broadcast(app: &AppHandle) {
    let _ = app.emit_to(EventTarget::webview(CHROME_LABEL), TAB_EVENT, snapshot(app));
}

fn active_webview(app: &AppHandle) -> Option<Webview<Wry>> {
    let active = {
        let shell = app.state::<Shell>();
        let label = shell.active.lock().unwrap().clone();
        label
    }?;
    let webview = {
        let shell = app.state::<Shell>();
        let lock = shell.webviews.lock().unwrap();
        lock.get(&active).cloned()
    };
    webview
}

/// 把当前标签铺满内容区，其余标签隐藏；窗口缩放时也靠它重排
fn apply_layout(app: &AppHandle) {
    let Some(window) = app.get_window(WINDOW_LABEL) else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let size = window
        .inner_size()
        .unwrap_or(PhysicalSize::new(1280, 800))
        .to_logical::<f64>(scale);
    let width = size.width.max(1.0);
    let content_h = (size.height - TOOLBAR_H).max(1.0);

    if let Some(chrome) = app.get_webview(CHROME_LABEL) {
        let _ = chrome.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = chrome.set_size(LogicalSize::new(width, TOOLBAR_H));
    }

    let shell = app.state::<Shell>();
    let active = shell.active.lock().unwrap().clone();
    let webviews = shell.webviews.lock().unwrap();
    for (label, webview) in webviews.iter() {
        if active.as_deref() == Some(label.as_str()) {
            // 先落到内容区再 show，避免隐藏后重新显示出现空白/残留
            let _ = webview.set_position(LogicalPosition::new(0.0, TOOLBAR_H));
            let _ = webview.set_size(LogicalSize::new(width, content_h));
            let _ = webview.show();
            let _ = webview.set_focus();
        } else {
            // 双重保险：隐藏 + 移到窗口外缩小，即便 hide 失效也不会盖住活动页
            let _ = webview.hide();
            let _ = webview.set_size(LogicalSize::new(1.0, 1.0));
            let _ = webview.set_position(LogicalPosition::new(-10000.0, -10000.0));
        }
    }
}

/// 新建标签页，返回标签 label；失败返回 None
fn create_tab(app: &AppHandle, url: Url, activate: bool) -> Option<String> {
    let shell = app.state::<Shell>();
    let label = format!("tab-{}", shell.seq.fetch_add(1, Ordering::Relaxed));

    let window = app.get_window(WINDOW_LABEL)?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let size = window.inner_size().ok()?.to_logical::<f64>(scale);
    let width = size.width.max(1.0);
    let content_h = (size.height - TOOLBAR_H).max(1.0);

    let popup_app = app.clone();
    let title_app = app.clone();
    let load_app = app.clone();
    let title_label = label.clone();
    let load_label = label.clone();

    let builder = WebviewBuilder::new(label.clone(), WebviewUrl::External(url.clone()))
        // 网页里 target="_blank" / window.open 一律在本窗口开成新标签
        .on_new_window(move |target, _features: NewWindowFeatures| {
            trace(&format!("on_new_window -> {target}"));
            // 20261127-chenweihua：空白地址的请求不建标签页，直接拒掉。
            // 原因：壳对原请求一律回 Deny（见下），网页里的 window.open 拿到的是 null，
            // 后续无论「赋地址」还是「document.write 往新窗口写内容」都落不到这个标签上，
            // 建出来只会留下一个永远空白的垃圾标签。真正的新窗口内容由网页直接开目标地址实现。
            if is_blank_url(&target) {
                trace("on_new_window: 空白地址，跳过建标签");
                return NewWindowResponse::Deny;
            }
            let app = popup_app.clone();
            // 在 WebView2 事件回调里同步建 webview 会死锁，改到独立线程
            std::thread::spawn(move || {
                create_tab(&app, target, true);
            });
            NewWindowResponse::Deny
        })
        .on_document_title_changed(move |_webview, title| {
            if title.trim().is_empty() {
                return;
            }
            let shell = title_app.state::<Shell>();
            if let Some(tab) = shell
                .tabs
                .lock()
                .unwrap()
                .iter_mut()
                .find(|tab| tab.label == title_label)
            {
                tab.title = title;
            }
            broadcast(&title_app);
        })
        .on_page_load(move |_webview, payload| {
            let url_text = payload.url().to_string();
            let shell = load_app.state::<Shell>();
            if let Some(tab) = shell
                .tabs
                .lock()
                .unwrap()
                .iter_mut()
                .find(|tab| tab.label == load_label)
            {
                tab.url = url_text;
            }
            broadcast(&load_app);
        });

    let webview = window
        .add_child(
            builder,
            LogicalPosition::new(0.0, TOOLBAR_H),
            LogicalSize::new(width, content_h),
        )
        .map_err(|err| {
            trace(&format!("add_child 失败（{url}）: {err}"));
            eprintln!("创建标签失败（{url}）: {err}")
        })
        .ok()?;
    trace(&format!("create_tab {label} -> {url}"));

    {
        let shell = app.state::<Shell>();
        shell.tabs.lock().unwrap().push(TabEntry {
            label: label.clone(),
            title: url.host_str().unwrap_or("加载中").to_string(),
            url: url.to_string(),
        });
        shell.webviews.lock().unwrap().insert(label.clone(), webview);
        if activate {
            *shell.active.lock().unwrap() = Some(label.clone());
        }
    }

    apply_layout(app);
    broadcast(app);
    Some(label)
}

fn focus_tab(app: &AppHandle, label: &str) {
    let webview = app
        .state::<Shell>()
        .webviews
        .lock()
        .unwrap()
        .get(label)
        .cloned();
    if let Some(webview) = webview {
        let _ = webview.set_focus();
    }
}

#[tauri::command]
fn tabs_snapshot(app: AppHandle) -> Vec<TabInfo> {
    snapshot(&app)
}

#[tauri::command]
fn new_tab(app: AppHandle, url: Option<String>) {
    trace(&format!("cmd new_tab {:?}", url));
    let fallback = resolve_home(&app);
    let target = url
        .as_deref()
        .and_then(normalize_url)
        .unwrap_or(fallback);
    // 建 webview 必须在别的线程做：直接在 IPC 命令线程里 add_child 会死锁
    std::thread::spawn(move || {
        create_tab(&app, target, true);
    });
}

#[tauri::command]
fn switch_tab(app: AppHandle, label: String) {
    trace(&format!("cmd switch_tab {label}"));
    let exists = {
        let shell = app.state::<Shell>();
        let lock = shell.webviews.lock().unwrap();
        lock.contains_key(&label)
    };
    if !exists {
        return;
    }
    {
        let shell = app.state::<Shell>();
        *shell.active.lock().unwrap() = Some(label.clone());
    }
    apply_layout(&app);
    focus_tab(&app, &label);
    broadcast(&app);
}

#[tauri::command]
fn close_tab(app: AppHandle, label: String) {
    trace(&format!("cmd close_tab {label}"));
    close_tabs(&app, &[label]);
}

/// 批量关闭标签；活动标签被关掉时自动切到最近的邻居，全关完则补一个主页标签
fn close_tabs(app: &AppHandle, labels: &[String]) {
    if labels.is_empty() {
        return;
    }

    let was_active = {
        let shell = app.state::<Shell>();
        let active = shell.active.lock().unwrap();
        active
            .as_deref()
            .map(|label| labels.iter().any(|item| item == label))
            .unwrap_or(false)
    };

    let removed: Vec<Webview<Wry>> = {
        let shell = app.state::<Shell>();
        let mut webviews = shell.webviews.lock().unwrap();
        labels
            .iter()
            .filter_map(|label| webviews.remove(label))
            .collect()
    };
    for webview in removed {
        let _ = webview.close();
    }

    let (next, empty) = {
        let shell = app.state::<Shell>();
        let mut tabs = shell.tabs.lock().unwrap();
        let first_index = tabs
            .iter()
            .position(|tab| labels.iter().any(|label| label == &tab.label))
            .unwrap_or(0);
        tabs.retain(|tab| !labels.iter().any(|label| label == &tab.label));
        let empty = tabs.is_empty();
        let next = if empty {
            None
        } else {
            Some(tabs[first_index.min(tabs.len() - 1)].label.clone())
        };
        (next, empty)
    };

    if empty {
        // 全部关完时留一个默认页，避免只剩空白窗
        let app = app.clone();
        std::thread::spawn(move || {
            create_tab(&app, resolve_home(&app), true);
        });
        return;
    }

    if was_active {
        let shell = app.state::<Shell>();
        *shell.active.lock().unwrap() = next.clone();
    }

    apply_layout(app);
    broadcast(app);
    if was_active {
        if let Some(label) = next {
            focus_tab(app, &label);
        }
    }
}

/// 把弹出菜单放到屏幕坐标：`x/y` 是工具栏里的 CSS 坐标，`gap` 是向下偏移的间距
fn show_popup(
    app: &AppHandle,
    label: &str,
    width: f64,
    height: f64,
    x: f64,
    y: f64,
    gap: f64,
    center: bool,
) {
    let Some(main) = app.get_window(WINDOW_LABEL) else {
        return;
    };
    let Some(popup) = app.get_webview_window(label) else {
        return;
    };

    // 工具栏里是 CSS 像素，换成屏幕物理坐标再定位菜单窗口
    let scale = main.scale_factor().unwrap_or(1.0);
    let origin = main.inner_position().unwrap_or(PhysicalPosition::new(0, 0));
    let popup_w = (width * scale) as i32;
    let popup_h = (height * scale) as i32;
    let mut pos_x = origin.x + (x * scale) as i32 - if center { popup_w / 2 } else { 0 };
    let mut pos_y = origin.y + (y * scale) as i32 + (gap * scale) as i32;

    // 贴边时往回收，保证整个菜单都在屏幕里
    if let Ok(Some(monitor)) = main.current_monitor() {
        let mpos = monitor.position();
        let msize = monitor.size();
        pos_x = pos_x
            .min(mpos.x + msize.width as i32 - popup_w - 4)
            .max(mpos.x + 4);
        pos_y = pos_y
            .min(mpos.y + msize.height as i32 - popup_h - 4)
            .max(mpos.y + 4);
    }

    let _ = popup.set_position(PhysicalPosition::new(pos_x, pos_y));
    let _ = popup.show();
    let _ = popup.set_focus();
}

/// 标签右键菜单：在鼠标位置弹一个自绘的透明小窗口（原生菜单样式不统一，这里用本地 HTML）
#[tauri::command]
fn tab_menu(app: AppHandle, label: String, x: f64, y: f64) {
    trace(&format!("cmd tab_menu {label} at {x},{y}"));
    {
        let shell = app.state::<Shell>();
        *shell.menu_target.lock().unwrap() = Some(label.clone());
    }

    // 两个弹出菜单不同时出现
    if let Some(other) = app.get_webview_window(NAV_MENU_LABEL) {
        let _ = other.hide();
    }
    show_popup(&app, MENU_LABEL, MENU_W, MENU_H, x, y, 6.0, true);
}

/// 主页右侧的向下箭头：弹出「后退 / 前进 / 刷新 / 技术支持 / 清理全部缓存 / 配置主页」
#[tauri::command]
fn nav_menu(app: AppHandle, x: f64, y: f64) {
    trace(&format!("cmd nav_menu at {x},{y}"));
    if let Some(other) = app.get_webview_window(MENU_LABEL) {
        let _ = other.hide();
    }
    show_popup(&app, NAV_MENU_LABEL, NAV_MENU_W, NAV_MENU_H, x, y, 4.0, false);
}

/// 下拉里选了一项（或按 Esc / 点空白取消）
#[tauri::command]
fn nav_menu_action(app: AppHandle, action: String) {
    trace(&format!("cmd nav_menu_action {action}"));
    if let Some(menu) = app.get_webview_window(NAV_MENU_LABEL) {
        let _ = menu.hide();
    }
    let _ = app.emit_to(EventTarget::webview(CHROME_LABEL), "nav:closed", ());

    match action.as_str() {
        "back" | "forward" | "reload" => {
            if let Some(webview) = active_webview(&app) {
                let script = match action.as_str() {
                    "back" => "history.back()",
                    "forward" => "history.forward()",
                    _ => "location.reload()",
                };
                let _ = webview.eval(script);
                let _ = webview.set_focus();
            }
        }
        "clear" => {
            let _ = app.emit_to(EventTarget::webview(CHROME_LABEL), "nav:clearing", ());
            clear_all_cache(&app);
        }
        "support" => open_support_window(&app),
        "home" => open_home_window(&app),
        _ => {
            if let Some(main) = app.get_window(WINDOW_LABEL) {
                let _ = main.set_focus();
            }
        }
    }
}

/// 【许可强制标识 · LICENSE 第 2 条】「技术支持」：打开随包发布的本地说明窗口。
///
/// 左上角主页下拉里的「技术支持」项与本窗口，是《思软开放许可协议 1.0》唯一的许可条件。
/// 没有可关闭的配置项：菜单项在 ui/navmenu.html 里写死，本函数是它的唯一实现，
/// 窗口内容是 ui/support.html。删除入口、删除本函数、或让点击无响应，均属移除标识；
/// 确需移除须依 LICENSE 第 2.6 条取得书面授权（桌面版：一般纳税人 800 元／主体／年，
/// 小规模纳税人 500 元／主体／年）。
///
/// 已存在时只做显示与前置，不重复创建。
fn open_support_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SUPPORT_LABEL) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }

    match WebviewWindowBuilder::new(app, SUPPORT_LABEL, WebviewUrl::App("support.html".into()))
        .title("技术支持")
        .inner_size(SUPPORT_W, SUPPORT_H)
        .min_inner_size(560.0, 420.0)
        .center()
        .build()
    {
        Ok(win) => {
            let _ = win.set_focus();
        }
        Err(err) => eprintln!("打开技术支持窗口失败: {err}"),
    }
}

// —— 配置主页 ——

/// 主页配置窗口读写的状态，页面据此显示「当前生效 / 已保存 / 默认值」
#[derive(Serialize, Clone)]
struct HomeInfo {
    /// 当前生效的主页地址（可能是环境变量、自定义配置或内置默认）
    current: String,
    /// 已保存的自定义主页；没配过就是 None
    saved: Option<String>,
    /// 内置默认地址
    default_url: String,
    /// 是否没配置过、当前地址来自启动参数 OA_DESKTOP_URL（联调换服），页面据此给一句来源提示
    env_locked: bool,
}

fn home_info(app: &AppHandle) -> HomeInfo {
    let saved = saved_home(app);
    HomeInfo {
        current: resolve_home(app).to_string(),
        // 没配置时地址可能来自启动参数（联调换服），此时给页面一句来源提示
        env_locked: saved.is_none() && std::env::var(URL_ENV).is_ok(),
        saved: saved.map(|url| url.to_string()),
        default_url: DEFAULT_URL.to_string(),
    }
}

/// 「配置主页」窗口：已存在时只做显示与前置，不重复创建
fn open_home_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(HOME_LABEL) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }

    // 20261127-chenweihua：不能在 IPC 命令线程里同步建 WebView2 窗口，否则会踩到
    // wry 在 Windows 上的重入死锁（窗口壳出来了、页面却停在空白）。和 create_tab 一样另起线程。
    let app = app.clone();
    std::thread::spawn(move || {
        match WebviewWindowBuilder::new(&app, HOME_LABEL, WebviewUrl::App("home.html".into()))
            .title("配置主页")
            .inner_size(HOME_W, HOME_H)
            .resizable(false)
            .center()
            // 页面是否真的加载起来不好在黑窗口里看，开 OA_DESKTOP_LOG=1 时记一笔，便于排查白屏
            .on_page_load(|_win, payload| {
                trace(&format!("homecfg page_load {}", payload.url()));
            })
            .build()
        {
            Ok(win) => {
                let _ = win.set_focus();
            }
            Err(err) => eprintln!("打开配置主页窗口失败: {err}"),
        }
    });
}

/// 读当前主页配置（窗口打开时先调它回填输入框）
#[tauri::command]
fn home_config_get(app: AppHandle) -> HomeInfo {
    home_info(&app)
}

/// 保存自定义主页：地址不合法就原样返回错误文案，不落盘
#[tauri::command]
fn home_config_set(app: AppHandle, url: String) -> Result<HomeInfo, String> {
    let parsed = normalize_url(&url).ok_or_else(|| {
        "地址格式不正确，请填完整地址，例如 http://oa.example.com".to_string()
    })?;
    let path = home_file(&app).ok_or_else(|| "找不到应用的配置目录".to_string())?;
    if let Some(dir) = path.parent() {
        if let Err(err) = std::fs::create_dir_all(dir) {
            return Err(format!("创建配置目录失败：{err}"));
        }
    }
    std::fs::write(&path, parsed.as_str()).map_err(|err| format!("保存失败：{err}"))?;
    trace(&format!("home_config_set -> {parsed}"));
    Ok(home_info(&app))
}

/// 清除自定义主页：删掉落盘文件，主页回到默认地址（环境变量优先级仍然最高）
#[tauri::command]
fn home_config_clear(app: AppHandle) -> HomeInfo {
    if let Some(path) = home_file(&app) {
        // 文件本来就不存在也算清除成功，不必区分
        let _ = std::fs::remove_file(path);
    }
    trace("home_config_clear");
    home_info(&app)
}

/// 菜单里选了一项（或按 Esc 取消）
#[tauri::command]
fn tab_menu_action(app: AppHandle, action: String) {
    trace(&format!("cmd tab_menu_action {action}"));
    if let Some(menu) = app.get_webview_window(MENU_LABEL) {
        let _ = menu.hide();
    }
    if action != "cancel" {
        run_tab_menu_action(&app, &action);
    }
    if let Some(main) = app.get_window(WINDOW_LABEL) {
        let _ = main.set_focus();
    }
}

/// 菜单项 → 要关掉的标签列表
fn run_tab_menu_action(app: &AppHandle, id: &str) {
    let target = {
        let shell = app.state::<Shell>();
        let target = shell.menu_target.lock().unwrap().clone();
        target
    };
    let Some(target) = target else {
        return;
    };

    let (all, index) = {
        let shell = app.state::<Shell>();
        let tabs = shell.tabs.lock().unwrap();
        let all: Vec<String> = tabs.iter().map(|tab| tab.label.clone()).collect();
        let index = all.iter().position(|label| label == &target).unwrap_or(0);
        (all, index)
    };

    let labels: Vec<String> = match id {
        "tab_close" => vec![target.clone()],
        "tab_close_others" => all
            .iter()
            .filter(|label| label.as_str() != target.as_str())
            .cloned()
            .collect(),
        "tab_close_left" => all[..index.min(all.len())].to_vec(),
        "tab_close_right" => all[(index + 1).min(all.len())..].to_vec(),
        _ => Vec::new(),
    };

    trace(&format!("menu {id}: {} tab(s)", labels.len()));
    close_tabs(app, &labels);
}

#[tauri::command]
fn navigate(app: AppHandle, url: String) {
    trace(&format!("cmd navigate {url}"));
    let Some(parsed) = normalize_url(&url) else {
        return;
    };
    if let Some(webview) = active_webview(&app) {
        let _ = webview.navigate(parsed);
    }
}

#[tauri::command]
fn go_home(app: AppHandle) {
    if let Some(webview) = active_webview(&app) {
        let _ = webview.navigate(resolve_home(&app));
    }
}

#[tauri::command]
fn go_back(app: AppHandle) {
    if let Some(webview) = active_webview(&app) {
        let _ = webview.eval("history.back()");
    }
}

#[tauri::command]
fn go_forward(app: AppHandle) {
    if let Some(webview) = active_webview(&app) {
        let _ = webview.eval("history.forward()");
    }
}

#[tauri::command]
fn reload_active(app: AppHandle) {
    if let Some(webview) = active_webview(&app) {
        let _ = webview.eval("location.reload()");
    }
}

/// 一次性彻底清掉本应用的浏览数据：HTTP 缓存、Cookie、localStorage、IndexedDB、
/// Service Worker、GPU/着色器缓存等（WebView2 的 `ClearBrowsingDataAll`），
/// 清完把标签收成一个并回到干净主页。更新版本后要用它，避免旧资源还在缓存里。
fn clear_all_cache(app: &AppHandle) {
    trace("clear_all_cache");
    // 所有标签共用一个 WebView2 profile，逐个调用只是保险，不会重复清
    let webviews = {
        let shell = app.state::<Shell>();
        let lock = shell.webviews.lock().unwrap();
        lock.values().cloned().collect::<Vec<Webview<Wry>>>()
    };
    if webviews.is_empty() {
        return;
    }
    for webview in &webviews {
        if let Err(err) = webview.clear_all_browsing_data() {
            eprintln!("清理缓存失败: {err}");
        }
    }

    // 清理是异步落盘的：等一会儿再收标签、回主页，避免旧缓存/旧会话又被读回来
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1800));
        reset_to_home(&app);
        let _ = app.emit_to(EventTarget::webview(CHROME_LABEL), "nav:cleared", ());
    });
}

/// 只留一个标签，并把它导航回默认主页
fn reset_to_home(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let (keep_label, keep_webview, closing) = {
        let webviews = shell.webviews.lock().unwrap();
        let keep = webviews.iter().next().map(|(l, w)| (l.clone(), w.clone()));
        let closing: Vec<Webview<Wry>> = webviews.iter().skip(1).map(|(_, w)| w.clone()).collect();
        match keep {
            Some((label, webview)) => (label, webview, closing),
            None => return,
        }
    };

    shell
        .webviews
        .lock()
        .unwrap()
        .retain(|label, _| label == &keep_label);
    for webview in closing {
        let _ = webview.close();
    }

    {
        let mut tabs = shell.tabs.lock().unwrap();
        tabs.retain(|tab| tab.label == keep_label);
        // 标签条上的地址/标题跟着当前主页走（可能是「配置主页」里设的地址）
        let home = resolve_home(app);
        let host = home.host_str().unwrap_or("主页").to_string();
        if let Some(tab) = tabs.first_mut() {
            tab.url = home.to_string();
            tab.title = host;
        }
    }

    *shell.active.lock().unwrap() = Some(keep_label);
    apply_layout(app);
    broadcast(app);
    let _ = keep_webview.navigate(resolve_home(app));
}

// —— 无边框窗口的三个系统按钮 + 拖动 ——

/// 最小化
#[tauri::command]
fn win_minimize(window: tauri::Window) {
    let _ = window.minimize();
}

/// 最大化 / 还原
#[tauri::command]
fn win_toggle_max(window: tauri::Window) {
    let maximized = window.is_maximized().unwrap_or(false);
    let _ = if maximized {
        window.unmaximize()
    } else {
        window.maximize()
    };
}

/// ✕ 按钮：不退出应用，只把窗口收进托盘（后台继续运行）
#[tauri::command]
fn win_close(window: tauri::Window) {
    let _ = window.hide();
}
