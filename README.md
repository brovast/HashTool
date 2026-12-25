# HashTool

多文件哈希值提取桌面工具，使用 Rust 与 [CPUI](https://cpui.io/zh-cn/guides/guide/) 构建。

![HashTool 界面](docs/screenshot.png)

## 功能

- 批量选择多个文件，逐个计算并展示哈希值
- 支持 `SHA256`（默认）、`SHA1`、`MD5`、`SHA384`、`SHA512`
- 后台线程调用 Windows 内置 `certutil -hashfile`，计算过程不阻塞界面
- 实时进度条与日志输出，单个文件失败不会中断其余文件
- 结果表格右键菜单：复制哈希值、复制文件名、复制全部结果
- 一键清空文件与结果
- 导出 Markdown 报告，编码统一为 UTF-8

## 界面

- 无边框窗口，使用 CPUI 自绘标题栏
- 标题栏左上角、窗口图标与 exe 文件图标统一使用 `xmh_logo.ico`
- 自定义最小化、最大化/还原、关闭按钮
- 拖动标题栏空白区域移动窗口，双击最大化或还原，右键打开系统窗口菜单
- 最大化按钮支持 Windows 11 Snap Layouts
- 保留窗口边缘缩放与系统投影
- 可在屏幕工作区内自由拖动窗口位置

## 哈希算法

| 算法 | 摘要长度（十六进制字符） |
| --- | --- |
| SHA256 | 64 |
| SHA1 | 40 |
| MD5 | 32 |
| SHA384 | 96 |
| SHA512 | 128 |

哈希计算通过 `certutil -hashfile <文件路径> <算法>` 完成，不经过 shell 拼接。

## 报告导出

- 默认文件名：`YYYYMMDD_HHMMSS_哈希.md`
- 报告包含生成时间、哈希算法、文件数量，以及每个文件的名称、路径、提取命令和哈希值
- 保存位置由系统保存对话框选择

## 构建与运行

环境要求：Windows 10 或更高版本，Rust 1.89 及以上。

```bash
# 运行
cargo run --release

# 构建发布版
cargo build --release
```

构建产物位于 `target/release/hashtool.exe`，为单一可执行文件，无需额外运行库文件。

## 测试

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## 项目结构

```text
src/
  main.rs      程序入口与窗口配置
  app.rs       应用状态与 CPUI 界面
  hash.rs      certutil 调用与哈希解析
  report.rs    Markdown 报告与复制文本生成
assets/
  app.png      标题栏与窗口图标（由 xmh_logo.ico 转换）
xmh_logo.ico   应用图标，嵌入 exe 并用于标题栏和任务栏
docs/
  screenshot.png
```

## 许可

本项目的界面框架 [CPUI](https://github.com/DEEIX-AI/cpui) 采用 Apache License 2.0。
