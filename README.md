# DDSOFT 办公（Tauri 2）

把现有 OA 网页（`http://oa.weiteam.cn:9527`）包成原生桌面客户端：启动即打开该地址，窗口 / 任务栏 / 安装包图标使用 `D:\dev\ddsoft-oa-electron\build\icons\icon-1024.png` 生成。**已在本机完成编译、打包并实测运行。**

功能结构：即时通讯、流程审批、0代码设计平台、通知公告、信息管理、文件管理、人事管理、文库管理、ERM伙伴关系管理、报表管理、项目管理、任务管理、OKR管理、考试系统、指标系统、CRM客户管理、CRM客户中台、智能办公workAI、办平服务平台、移动办公、桌面客户端等综合OA办公系统专业级功能，其他功能不断完善中

工程位置：`D:\dev\ddsoft-oa-desktop`

> 日常改配置、换图标、打包发布的完整操作步骤见 
>
> [使用指南.md](./使用指南.md)
>
> ；本文既是本仓库的工程说明，也是整套 DDSOFT 办公的产品入口与项目导航。

## 项目导航

DDSOFT 办公是一套企业级「OA + 工作流 + 业务中台」产品族，由下面五个仓库组成，代码在 GitCode、GitHub 两处同步托管，本仓库是其中之一（Tauri 2 桌面客户端），同时也是整套系统的导航入口。



| 仓库                  | 定位                                                                                  | 技术栈                                                             | 代码托管                                                                                                                                                               |
| ------------------- | ----------------------------------------------------------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **ddsoft-oa-desktop**（本仓库） | Windows 桌面客户端（可自行打包多平台，请看使用手册）：浏览器式多标签、页签右键菜单、主页下拉（后退 / 前进 / 刷新 / 清理全部缓存）、托盘常驻、开机自启 | Tauri 2 + Rust + WebView2                                       | [GitHub](https://github.com/weihua5111/OA-System-ddsoft-oa-desktop) · [GitCode](https://gitcode.com/chen-weihua/oa-desktop)    |
| **ddsoft-oa-web**     | OA 前端管理后台：工作台、日程管理、即时通讯、流程审批、系统管理                                                   | Vue 3 + Vite + TypeScript + Naive UI                            | [GitHub](https://github.com/weihua5111/OA-System-ddsoft-oa-web) · [GitCode](https://gitcode.com/chen-weihua/oa-web)                |
| **ddsoft-oa-service** | OA 后端服务：综合 OA + 工作流 + 业务中台，DDD / Clean / Hexagonal 分层                               | JDK 25 + Spring Boot 4.1 + Flowable 8 + MyBatis-Plus + Sa-Token | [GitHub](https://github.com/weihua5111/OA-System-ddsoft-oa-service) · [GitCode](https://gitcode.com/chen-weihua/oa-service)    |
| **ddsoft-oa-electron**| 专门版桌面客户端（Electron）：多标签浏览器外壳、免登录内嵌后台、消息中心                                            | Electron 45 + Vue 3 + TypeScript + Vite 8                       | [GitHub](https://github.com/llm52283/ddsoft-oa-electron) · [GitCode](https://gitcode.com/chen-weihua/oa-electron) |
| **ddsoft-oa-office**  | 同源内嵌 Office 编辑器静态站：Quire 文字 / Ledger 表格 / Lectern 演示，直接读写 `.docx / .xlsx / .pptx`   | 纯静态站点 + iframe（源自 VibeOffice，Apache-2.0）                        | [GitHub](https://github.com/llm52283/ddsoft-oa-office) · [GitCode](https://gitcode.com/chen-weihua/oa-office)                                                             |

各仓库的调用关系：



```
oa-web（前端后台）── iframe ──▶ oa-office / mini-office（文档预览与在线编辑）
   │
   └── REST + WebSocket ──▶ oa-service（Spring Boot + Flowable + PostgreSQL）

oa-desktop / oa-electron（桌面外壳）── 加载 ──▶ oa-web 页面（http://oa.weiteam.cn:9527）
```

> 以上仓库在 GitHub 上为公开库，GitCode 上有对应镜像；若打开提示 404，说明该仓尚未在 GitHub 建立，请联系维护者。

## 在线试用

浏览器直接打开 [http://oa.weiteam.cn:9527/](http://oa.weiteam.cn:9527/) 即可体验完整的 OA（工作台、日程、即时通讯、流程审批等），不需要安装任何东西。登录账号请联系维护者分配，当前环境没有对外开放的测试账号。

## 界面预览

客户端里跑的是现有 OA 网页。第一组是客户端外壳的实际运行效果（每张图顶部那条 40px 工具栏和标签条由客户端自绘）；后面几组是网页端各业务模块，直接用浏览器打开 `http://oa.weiteam.cn:9527` 看到的就是这个样子。

### 客户端外壳

**企业工作台**：待办 / 已办 / 抄送 / 消息四项统计，日程与待办列表、通知公告、系统应用入口一屏排开。图中同时展示了标签页右键菜单 —— 关闭本标签 / 关闭其他标签 / 关闭左侧标签 / 关闭右侧标签。



![企业工作台](public/demo/workbench.png)

**日程管理**：月视图日历，个人日程、流程实例、节假日分别用绿 / 黄 / 红标出，左下是当天的议程清单。图中展开的是主页 `⌂` 右侧的向下箭头 —— 后退、前进、刷新、清理全部缓存。



![日程管理](public/demo/calendar.png)

**即时通讯**：消息 / 通讯录 / 待办 / 工作台四个分区，会话区右侧是成员资料卡、工作动态和本月任务类别占比。



![即时通讯](public/demo/im.png)

### 工作台与入口

**企业工作台（网页端）**：待办 12 / 已办 86 / 抄送 24 / 消息 5 四项统计，配日程、待办 / 已办 / 抄送三个页签、通知公告和系统应用入口。

![企业工作台](public/demo/1.png)

**业务流程**：在线办事的流程卡片墙，每张卡带缩略流程图和「在线办理」按钮。

![业务流程](public/demo/2.png)

**应用市场**：全部应用按行政 / 业务 / 人事 / 财务分组，一屏 24 个，按需开通。

![应用市场](public/demo/4.png)

**信息平台**：通知公告 / 内部新闻 / 公司新闻 / 人事信息四个栏目并列，左侧是正文摘要。

![信息平台](public/demo/17.png)

### 流程与审批

**流程审批**：待我办理列表，行内可加签 / 委托 / 收回 / 催办，右侧是流程流转记录。

![流程审批](public/demo/9.png)

**审批业务报表**：发起量、办结率、流程 Top10、部门 Top10，支持按周期切换。

![审批业务报表](public/demo/10.png)

**流程节点配置**：节点上的意见框、样式、可见性、限时设置，配好即生效，不必改代码。

![流程节点配置](public/demo/11.png)

**流程图编辑器**：开始事件 → 申请 → 部门审核 → 分管领导 → 总经理 → 人事归档 → 结束，拖拽连线即可画。

![流程图编辑器](public/demo/12.png)

**政务办事大厅模板**：一网通办门户样式，高频事项做成宫格入口。

![政务办事大厅模板](public/demo/14.png)

### 协同与文档

**文件管理**：左侧文件夹树、右侧文件列表，带下载 / 分享 / 回收站，Office 文件点开即进在线编辑。

![文件管理](public/demo/5.png)

**文库系统**：业务资料 / 规章制度 / 合同模板分类归档，支持全文检索与在线预览。

![文库系统](public/demo/7.png)

**ERM 伙伴管理**：伙伴台账、准入审核、资质临期提醒，供应商与经销商关系统一在一处。

![ERM 伙伴管理](public/demo/6.png)

### 专业应用

**OKR 目标管理**：五维健康雷达配跨周期趋势，目标、关键结果、复盘在同一条链上。

![OKR 目标管理](public/demo/15.png)

**指标监测**：指标总量、接入率与关键指标趋势一屏看清，异常指标带标记。

![指标监测](public/demo/16.png)

**考试管理**：题库 → 组卷 → 考试 → 阅卷 → 成绩 → 证书，六步走完一场内部考试。

![考试管理](public/demo/18.png)

**WorkAi 智能体**：对话式入口，问业务数据、查流程、办事都能在一个对话框里完成。

![WorkAi 智能体](public/demo/3.png)

## 下载试用

桌面客户端已经打包归档在 `dist/`，并随仓库一起提交，看完 README 直接点下载就能跑：



| 文件                             | 说明                                    | 下载                                      |
| ------------------------------ | ------------------------------------- | --------------------------------------- |
| `DDSOFT办公.exe`                 | 绿色版，约 3MB，双击即用，无需安装（依赖系统已有的 WebView2） | [下载](dist/DDSOFT办公.exe)                 |
| `DDSOFT办公_0.1.0_x64-setup.exe` | NSIS 安装包，约 1MB，装到当前用户，带开始菜单 / 桌面快捷方式  | [下载](dist/DDSOFT办公_0.1.0_x64-setup.exe) |

在仓库页面点 `Download` 即可拿到 exe；首次运行时 Windows SmartScreen 可能提示未知发布者，选「更多信息 → 仍要运行」即可（当前构建未做代码签名）。

已实测：exe 启动后窗口标题为「DDSOFT 办公」，WebView2 正常拉起并加载远端页面（1280×800，最小 1000×640，居中）。点 `✕` 不退出，收进托盘常驻；默认写入当前用户开机自启项。


## 目录结构



```
D:\dev\ddsoft-oa-desktop\
├─ dist/                         # 构建产物归档（exe + 安装包），已纳入版本库，可直接下载
├─ package.json                  # 仅用于 @tauri-apps/cli（npm run dev / build）
├─ ui/index.html                 # 构建占位页（Tauri 要求 frontendDist 存在，运行时不用它）
├─ ui/chrome.html                # 顶部工具栏（40px）：⌂ + 下拉箭头 + 页签条 + 拖动区 + 最小化/最大化/关闭
├─ ui/navmenu.html               # 左上角主页右侧下拉（后退/前进/刷新/技术支持/清理全部缓存/配置主页），透明小窗里的圆角卡片
├─ ui/support.html               # 「技术支持」说明窗口（许可强制标识，见 LICENSE 第 2 条）
├─ ui/home.html                  # 配置主页窗口（临时把 ⌂ 的主页换成别的地址，也可清除回默认）
├─ ui/menu.html                  # 页签右键菜单（透明小窗里的圆角卡片）
├─ tools/round-icon.ps1          # 给图标套圆角遮罩，生成 icon-rounded-1024.png 母版
├─ tools/make-icons.ps1          # 从单张 PNG 生成整套图标（也可用 npx tauri icon）
├─ tools/build.ps1               # 一键构建（带工具链变量 + 自动归档 dist）
└─ src-tauri/
   ├─ Cargo.toml                 # tauri 2.12.x，release 开 LTO + strip
   ├─ build.rs
   ├─ tauri.conf.json            # 产品名、标识符、NSIS 打包、图标清单
   ├─ capabilities/default.json  # 只给本地工具栏 webview 开 core:default，页面 webview 无本地权限
   ├─ icons/                     # 32/128/256/512 PNG + 多尺寸 icon.ico
   ├─ src/main.rs                # 顶层窗口 + 工具栏 + 标签页 webview + IPC 命令
   └─ target/                    # 编译中间产物与最终二进制
```

## 关键实现（浏览器式标签页）

整体是 "一个顶层窗口 + 多个子 webview" 的结构：顶部一条本地工具栏，下面是若干个页面 webview，同一时刻只有活动那个可见。



```
// 顶层窗口：无边框，缩放/投影交给系统
let window = WindowBuilder::new(app, "main").title("DDSOFT办公")
    .decorations(false).shadow(true)
    .build()?;
// 顶部工具栏（本地页 ui/chrome.html，只有它有 IPC 权限），只有页签这一行 40px
window.add_child(WebviewBuilder::new("chrome", WebviewUrl::App("chrome.html".into())), (0,0), (宽, 40))?;
// 每个标签 = 一个子 webview
window.add_child(WebviewBuilder::new(label, WebviewUrl::External(url)), (0,40), (宽, 高-40))?;
```



* `apply_layout()` 负责排版：活动标签铺满内容区并 `show()`，其余 `hide()` + 移到 `(-10000,-10000)` 并缩到 1×1，确保隐藏后不会盖住活动页（WebView2 单靠 `SetIsVisible(false)` 偶发不生效）。

* 工具栏用 `window.__TAURI__.core.invoke` 调 Rust 命令：`tabs_snapshot` / `new_tab` / `switch_tab` / `close_tab` / `go_home` / `nav_menu` / `nav_menu_action` / `tab_menu` / `tab_menu_action` / `home_config_get` / `home_config_set` / `home_config_clear` / `win_minimize` / `win_toggle_max` / `win_close`；Rust 侧通过 `emit_to("chrome", "tabs:update")` 把标签列表推回工具栏。

* 工具栏只保留一个主页 `⌂`，右侧紧跟一个向下箭头：下拉里是 `后退 / 前进 / 刷新 / 技术支持 / 清理全部缓存 / 配置主页`。下拉是独立透明小窗 `navmenu`（`ui/navmenu.html`），因此不受 40px 高度限制，样式完全自绘。

* **`技术支持` 是许可强制标识**（`LICENSE` 第 2 条）：入口在下拉里固定为「技术支持」四字，位于「刷新」与「清理全部缓存」之间；点击由 `nav_menu_action` 的 `support` 分支打开本地窗口 `ui/support.html`。两者都由静态 HTML 与固定代码实现，**没有可关闭的配置项**，删除或隐藏即视为移除标识。

* `配置主页` 打开本地小窗 `ui/home.html`：填地址后点保存，地址写进 `app_config_dir/home-url.txt`（和浏览数据无关，清缓存不会丢），`⌂`、新标签页、清缓存后的落地页都改用它；点「恢复默认主页」删掉这个文件即回到 `DEFAULT_URL`。优先级是 自定义主页 > 环境变量 `OA_DESKTOP_URL` > `DEFAULT_URL`，即配了就用配置、没配才回落到默认。

* `清理全部缓存` 点一次即执行：`clear_all_cache()` 对当前 profile 调 `Webview::clear_all_browsing_data()`（WebView2 `ICoreWebView2Profile2::ClearBrowsingDataAll`），清 HTTP 缓存、Cookie、localStorage、IndexedDB、Service Worker 等，等 1.8s 让磁盘落盘后再收成一个标签回到当前主页（`配置主页` 设过的地址优先）。

* 没有系统标题栏：最小化 / 最大化 / 关闭是 `ui/chrome.html` 自绘的按钮（走 `win_*` 命令）；拖动和双击最大化用 Tauri 自带 `data-tauri-drag-region`，需要在 capability 里放 `core:window:allow-start-dragging` 和 `core:window:allow-internal-toggle-maximize`。

* 需要 `tauri` crate 的 `unstable` feature（`Window::add_child` 被它门控），`Cargo.toml` 里已开。

* 换服务端地址：日常用主页下拉的 `配置主页` 临时改；要改发行版默认值就改 `src-tauri/src/main.rs` 的 `DEFAULT_URL` 一行，或用启动参数 `OA_DESKTOP_URL` 覆盖（没配自定义主页时生效）。

* 工具栏、标签条、页签右键菜单和主页下拉的实际样子见上方「界面预览」：前两张截图分别展开了标签右键菜单和 `⌂` 下拉。

## 新窗口（target="\_blank" /window.open）

WebView2 默认不接管新窗口请求，点了没有任何反应。现在每个标签的 `on_new_window` 都把请求转成**同一窗口内的新标签**，并 `Deny` 原来的独立窗口：



```
.on_new_window(move |target, _features| {
    // 不能在 WebView2 回调里同步建 webview（会死锁），必须另起线程
    std::thread::spawn(move || { create_tab(&app, target, true); });
    NewWindowResponse::Deny
})
```



* 尺寸策略：不再理会网页 `window.open` 传的 width/height（OA 里常见 600×500 小窗），新标签直接铺满内容区。

* 空白地址（`window.open('')`、`window.open('about:blank')`）不建标签：原请求被 `Deny` 后网页拿到的返回值是 `null`，后续「赋地址」或「往新窗口写内容」都落不到这个标签上，建出来只会是一个永远空白的垃圾标签。这类入口要改成直接开目标地址（OA 里流程定义列表的【步骤】已按此改造）。

* 独立窗口按钮已去掉，工具栏右侧也不再有清缓存按钮：清缓存移到了主页右侧下拉（见上），点一次即生效。

* 已用 `tests/` 里的本地页验证：`target="_blank"`、`window.open`、新建标签、切换标签、关闭标签全部生效；清缓存后回到登录页。

* 标签右键菜单：`tab_menu` 弹的是一个独立的无边框透明小窗 `ui/menu.html`（label `tabmenu`，`decorations(false)` + `transparent(true)` + `always_on_top`），所以不受 40px 工具栏高度限制、样式完全可控；点菜单项走 `tab_menu_action` → `close_tabs()`，失焦 / 点空白 / 按 Esc 自动收起。

* 主页下拉 `navmenu` 与标签菜单共用 `show_popup()` 的坐标换算 / 贴边回夹逻辑，两个菜单互斥显示。

* 已知取舍：标签页之间没有 `window.opener` 关系，依赖 opener 回写数据的弹窗（打开后由子窗口 `opener.xxx()` 自动填表那种）需要在网页侧改造；`window.open` 返回 `null` 也可能让个别 JS 报错（不影响主流程）。

* 复现方式：`node tests/serve.js` 起本地页，`OA_DESKTOP_URL=http://127.0.0.1:8765/popup-auto.html` 启动客户端；要看动作日志再加 `OA_DESKTOP_LOG=1`，日志在 `D:\dev\_logs\cmd.log`。

## 本机已安装的工具链（都在 D 盘）



| 组件               | 位置 / 版本                                                          |
| ---------------- | ---------------------------------------------------------------- |
| Rust             | `D:\dev\.rust\rustup` + `D:\dev\.rust\cargo`，rustc/cargo 1.100.0 |
| MSVC C++ 生成工具    | `D:\VS\BuildTools`，MSVC 14.44.35207                              |
| Windows SDK      | `10.0.26100.0`                                                   |
| WebView2 Runtime | 158.0.4370.33（系统自带）                                              |
| Node             | 22.23.2                                                          |
| 编译产物             | `src-tauri\target`（工程内，无需外部 CARGO\_TARGET\_DIR）                  |

`D:\dev\.rust\cargo\bin` 已加入用户 PATH，新开终端可直接 `cargo -V`。

## 构建命令



```
cd D:\dev\ddsoft-oa-desktop
pwsh -File .\tools\build.ps1          # release 构建 + NSIS 安装包，自动归档到 dist
pwsh -File .\tools\build.ps1 -Dev     # 调试运行
```

等价的原始命令：



```
$env:RUSTUP_HOME='D:\dev\.rust\rustup'
$env:CARGO_HOME='D:\dev\.rust\cargo'
$env:Path="D:\dev\.rust\cargo\bin;$env:Path"
npx tauri build
```

产物原始路径：`src-tauri\target\release\oa-desktop.exe`、`src-tauri\target\release\bundle\nsis\DDSOFT办公_0.1.0_x64-setup.exe`。首次全量编译约 7 分钟，改代码后二次构建约 30 秒。

`dist/` 已纳入版本库（`.gitignore` 不再忽略该目录），重新构建后请把新版 exe 一并提交，README 里「下载试用」的链接才会指向最新版。

## 常驻托盘与开机自启



* `WindowEvent::CloseRequested` 里 `api.prevent_close()` 后隐藏窗口；`win_close` 命令同样只做 `window.hide()`。所以 `✕`、`Alt+F4` 都只是收起窗口，进程继续跑（登录态、标签都在）。

* 托盘由 `build_tray()` 构建（`TRAY_ID="oa-tray"`，图标取 `default_window_icon()`）：左键单击恢复窗口（`show + unminimize + set_focus + apply_layout`），右键菜单 `显示主窗口` / `开机自动启动`（勾选态取真实 `is_enabled()`）/ `退出`（`app.exit(0)`）。

* 开机自启用 `tauri-plugin-autostart`（`Cargo.toml` 里 `tauri-plugin-autostart = "2"`），写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，**普通用户权限即可，不弹 UAC**。

* 启动时带 `--autostart`（`AUTOSTART_ARG`）就不显示窗口，只驻留托盘。

* 首次运行才默认 `enable()` 并写标记 `%APPDATA%\com.ddsoft.oa.desktop\autostart-seeded`；标记存在后完全尊重用户在托盘里的勾选状态（取消了不会下次又被打开）；若当前仍为开启状态则再 `enable()` 一次把路径刷新成当前 exe，解决换目录 / 换盘后自启失效。

* 托盘图标常被 Windows 收进 `^` 隐藏图标区，属系统策略，不是程序没建托盘。

## 图标

从 `D:\dev\ddsoft-oa-electron\build\icons\icon-1024.png` 出发：先由 `tools\round-icon.ps1` 套一层 26% 圆角 + 2% 留白的遮罩，得到 `tools\icon-rounded-1024.png`，再用它生成 `32x32.png`、`64x64.png`、`128x128.png`、`128x128@2x.png`(256)、`icon.png`(512)、`icon.ico`(16/24/32/48/64/256 多尺寸内嵌)。exe 图标、窗口图标、任务栏图标都用这套。

安装包 `setup.exe` 的图标是另一套资源，由 `tauri.conf.json` 的 `bundle.windows.nsis.installerIcon` 指向 `icons/icon.ico`；不配的话 setup.exe 会显示 NSIS 自带的通用图标。

重新生成：



```
pwsh -File .\tools\round-icon.ps1 -Source 'D:\dev\ddsoft-oa-electron\build\icons\icon-1024.png' -Out '.\tools\icon-rounded-1024.png'
npx tauri icon '.\tools\icon-rounded-1024.png' -o src-tauri\icons
Remove-Item src-tauri\icons\android,src-tauri\icons\ios -Recurse -Force -ErrorAction SilentlyContinue
```

Windows 会缓存旧图标，换完执行 `ie4uinit.exe -show` 刷新；仍不对就重启资源管理器。

## 注意事项



* 对外名称统一为 `DDSOFT办公`：`productName` 决定安装包 / 快捷方式 / 控制面板名，`WINDOW_TITLE` 决定任务栏文字，`build.ps1` 按 `productName` 把绿色版归档成 `DDSOFT办公.exe`。Cargo 包名仍是 `oa-desktop`（只影响编译中间产物名）。

* 首次打包会下载 NSIS 到 `%LOCALAPPDATA%\tauri\NSIS`（已缓存，后续离线也能打）。

* 构建日志里有一条 `__TAURI_BUNDLE_TYPE variable not found` 警告，属于 bundler 元数据提示，不影响安装包运行，只影响将来接入自动更新插件时的兼容性。

* 图标由 `D:\dev\ddsoft-oa-electron\build\icons\icon-1024.png` 生成；若换回 180px 级小图，32×32 处白色笔画会偏细。

* 安装包只支持 x64；要 32 位或 ARM64 需补对应 target 与签名配置。

* C 盘只剩约 0.8GB，所以工程、工具链、编译产物全部落在 D 盘；为腾空间清空过 npm 下载缓存（可再生），未动任何业务与个人文件。

---

## 许可与使用规范

本仓是 OA 办公的桌面客户端（Tauri 2 外壳），适用**本仓自带**的 **《思软开放许可协议 1.0（桌面客户端版）》**（`SPDX-License-Identifier: LicenseRef-SiRuan-Open-1.0`）。该协议的授权范围以 MIT 许可证为蓝本，附加一项品牌标识保留条件，整合为一份综合许可：**只要保留左上角「主页」下拉菜单中的「技术支持」入口及其弹窗，即可自由使用、修改、分发与商业利用，无需付费、无需登记、无需另行取得书面许可。**

本协议整体**不是 MIT 许可证**，SPDX 标识为 `LicenseRef-SiRuan-Open-1.0`，不得标注为 MIT 或任何 OSI 认证许可。许可文本随本仓发布：[`LICENSE`](./LICENSE)、[`LICENSE.en.md`](./LICENSE.en.md)、[`COMMERCIAL.md`](./COMMERCIAL.md)、[`TRADEMARK.md`](./TRADEMARK.md)。

### 一、免费范围：保留标识即可任意使用

只要保留下文第 2 条的标识，以下行为全部免费，无须付费、无须登记、无须申请：

- 使用、复制、修改、合并、发布、分发本软件；
- 任何目的的使用，包括商业使用、内部运营、交付第三方；
- 以任意许可（包括闭源商业许可）再分发修改后的版本，无义务公开你的修改；
- 再许可、对外提供服务、OEM / 白标。

### 二、「技术支持」标识：左上角主页下拉 + 弹窗

桌面客户端的许可标识由两部分组成（`LICENSE` 第 1.2、1.3、2.1 条）：

1. **入口**：主窗口左上角工具栏，「主页」按钮右侧下拉菜单中的「技术支持」项，位于「刷新」与「清理全部缓存」之间；
2. **弹窗**：点击后打开的本地说明窗口（`ui/support.html`），含仓库地址、著作权与授权说明、许可文件链接与邮箱。

约束：

- **不得删除、注释、隐藏、遮挡、改写**：含删除菜单项、删除 `nav_menu_action` 的 `support` 分支、用 CSS 隐藏、压缩菜单高度使入口不可见、把「技术支持」改成其他文字、改为点击无响应或跳转无关页面；移除须事先取得书面授权。
- **本来就没有**该标识的（历史版本、定制版本、二次打包版本、精简版本），在未取得「可移除」书面授权的情况下，**有义务按官方现行规范主动补上**，不得默认跳过。
- **使用前必须自行核对**：下拉展开后入口可见可点，点击能弹出「技术支持」窗口，窗口内信息完整可读；外壳的缩放、全屏、托盘模式不得导致标识不可见或点击无响应。
- **「不知道有此要求」「原来就没有」「以为可以不留」「没找到该标识」等情形，一律不构成免责**。

### 三、修改、分发与商业利用：不受限制

授权不以主体范围、部署形态、分发方式或衍生成果归属为条件。在保留标识的前提下：

- **修改与二次开发**：可自由修改、定制、二次开发，无义务公开或回授你的修改；
- **分发与对外交付**：可自由分发、对外交付、以你自己的产品名义提供，包括闭源分发；
- **商业利用**：可用于任何商业目的，不因此产生授权费用或登记义务。

### 四、移除标识：须另行书面授权与付费（桌面客户端版价目）

| 纳税人类型 | 标准价格（每个被授权主体每年） |
| --- | --- |
| 一般纳税人 | 800 元 |
| 小规模纳税人 | 500 元 |

"一个被授权主体"指一个独立法人或其他组织，母子公司、兄弟公司分别计费；两年及以上可优惠。申请流程与授权书要素见 [`COMMERCIAL.md`](./COMMERCIAL.md)，条款依据见 `LICENSE` 第 2.6 条。未取得授权即移除的，全部授权自动终止（`LICENSE` 第 4.1 条）。

本价目仅适用于桌面客户端；服务器端（oa-service）、Web 前端（oa-web）按各自仓库的价目单独计费。

第三方组件（Tauri、WebView2 等）按其各自原始许可协议处理，不受本协议约束。

## 交流群

QQ 群扫码加入。**每人最多加 2 个群，多加会被移出**，请按需选择；二维码如遇过期，在 Issue 里提醒一声即可更新。

| 群 | 加入 | 群 | 加入 |
| --- | --- | --- | --- |
| **用户交流群**<br>使用答疑、需求建议、经验分享 | <img src="public/qr/group-user.jpg" width="200" alt="用户交流群"> | **产品功能发布群**<br>新版本与功能上线通知 | <img src="public/qr/group-release.jpg" width="200" alt="产品功能发布群"> |
| **体验频道功能预览群**<br>抢先体验未发布功能 | <img src="public/qr/group-preview.jpg" width="200" alt="体验频道功能预览群"> | **前端开发群**<br>Vue / 前端实现交流 | <img src="public/qr/group-frontend.jpg" width="200" alt="前端开发群"> |
| **后端开发群**<br>Spring Boot / Flowable / 部署交流 | <img src="public/qr/group-backend.jpg" width="200" alt="后端开发群"> | **桌面客户端开发群**<br>Tauri / Electron 客户端 | <img src="public/qr/group-desktop.jpg" width="200" alt="桌面客户端开发群"> |
| **测试频道交流群**<br>缺陷反馈、测试版本 | <img src="public/qr/group-testing.jpg" width="200" alt="测试频道交流群"> | | |

## 请作者喝茶

如果这套系统帮你省了时间，可以扫码请作者喝杯茶，金额随意，纯属心意。赞助是鼓励不是购买：移除「技术支持」标识的书面授权仍按本仓 `LICENSE` 第 2.6 条与 `COMMERCIAL.md` 执行，赞助不改变许可条款。

| 微信支付 | 支付宝 |
| --- | --- |
| <img src="public/qr/tip-wechat.png" width="240" alt="微信支付赞赏码"> | <img src="public/qr/tip-alipay.png" width="240" alt="支付宝赞赏码"> |



本页面所有解释权归作者所有
