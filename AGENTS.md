# HashTool — 哈希值提取工具

Rust + CPUI 桌面工具，Windows 10+，发布版为单文件可执行程序。

## 项目

- **入口**: `src/main.rs`
- **界面**: `src/app.rs`（CPUI 0.4.3）
- **哈希计算**: `src/hash.rs`，调用 `certutil -hashfile <path> <algorithm>`
- **报告导出**: `src/report.rs`
- **资源**: `xmh_logo.ico`（exe 与窗口图标）、`assets/app.png`（界面显示的位图）
- **构建脚本**: `build.rs` 使用 `winresource` 将 `xmh_logo.ico` 嵌入可执行文件
- **截图**: `docs/screenshot.png`

## 命令

| 操作 | 命令 |
| --- | --- |
| 运行 | `cargo run --release` |
| 构建 | `cargo build --release` |
| 测试 | `cargo test` |
| 静态检查 | `cargo clippy --all-targets -- -D warnings` |

## 约定

- 支持算法：SHA256（默认）、SHA1、MD5、SHA384、SHA512
- 使用直接参数调用 `certutil`，不通过 shell 拼接命令；Windows 下隐藏子进程控制台窗口
- 哈希解析忽略空行与 `CertUtil` 提示行，兼容本地化输出和带空格分组的十六进制
- 窗口使用 `Options::decorations(false)` 去除系统边框，自绘标题栏并通过 `.drag_window()` 支持拖动
- 标题栏左上角使用 `ui.image(...)` 绘制 `xmh_logo.ico` 对应的位图，`Options::icon(...)` 设置窗口图标
- 标题栏按钮调用 `ui.minimize_window()`、`ui.set_window_maximized(...)`、`ui.request_close()`
- 最大化按钮使用 `.maximize_button()` 以支持 Windows 11 Snap Layouts
- 文件读写统一 UTF-8；报告命名 `YYYYMMDD_HHMMSS_哈希.md`
- 界面与报告统一字段：`文件名`、`文件路径`、`提取命令`、`哈希值`
- 哈希计算在后台线程执行，通过 `Waker` 唤醒界面刷新
