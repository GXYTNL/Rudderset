<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/Rudderset-Logo-Horizontal-Dark.png">
  <img src="docs/brand/Rudderset-Logo-Horizontal.png" alt="Rudderset" width="360">
</picture>
</h1>

**Your Windows, Your Control.**

面向 Windows 11 的开源设置与高级管理工具。<br>
用液态玻璃界面集中管理系统设置，支持离线搜索、配置快照与可逆的 Windows 集成。

[![Website](https://img.shields.io/badge/website-rudderset.pages.dev-2f7cf6)](https://rudderset.pages.dev) [![Release](https://img.shields.io/github/v/release/GXYTNL/Rudderset?label=release&color=2f7cf6)](https://github.com/GXYTNL/Rudderset/releases/latest) [![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078d4)](#系统要求) [![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-3da639)](#许可证) [![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust%20%2B%20React-24c8db)](#从源码构建)

[**官网**](https://rudderset.pages.dev) · [**下载 0.1.8**](#下载) · [功能](#功能概览) · [界面截图](#界面截图) · [安装与使用](#安装与使用) · [从源码构建](#从源码构建) · [更新记录](CHANGELOG.md) · [English](#english)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-dark.png">
  <img src="docs/images/home-light.png" alt="Rudderset 系统概览：左侧为 Windows 11 设置分类，右侧为设备状态、快照与常用设置" width="960">
</picture>

</div>

## 下载

最新版本 **[0.1.8](https://github.com/GXYTNL/Rudderset/releases/tag/v0.1.8)**，提供安装程序和便携版，均不含开发用 `rudderset-server.exe`。也可以在 [官方网站](https://rudderset.pages.dev) 查看功能介绍和下载方式。

| 文件 | 说明 | 大小 |
| --- | --- | --- |
| [**Rudderset-Setup-0.1.8.exe**](https://github.com/GXYTNL/Rudderset/releases/download/v0.1.8/Rudderset-Setup-0.1.8.exe) | NSIS 安装程序，安装到当前用户目录，不需要管理员权限 | 6,321,678 字节 |
| [**Rudderset-0.1.8-portable-win-x64.zip**](https://github.com/GXYTNL/Rudderset/releases/download/v0.1.8/Rudderset-0.1.8-portable-win-x64.zip) | 便携版，解压后直接运行 `Rudderset.exe` | 8,986,567 字节 |

所有版本见 [Releases](https://github.com/GXYTNL/Rudderset/releases)。

<details>
<summary>SHA-256 校验值</summary>

```text
Rudderset-Setup-0.1.8.exe              c4863a2776ea7ba213153bf38ed2cfb9bf44d9d352a86829f7122c87b01827e3
Rudderset-0.1.8-portable-win-x64.zip   2cb6a89e4262abd1253bd009c108ae1588e33aa233fb70bafa832b99561a0c4d
```

在 PowerShell 中校验：

```powershell
Get-FileHash .\Rudderset-Setup-0.1.8.exe -Algorithm SHA256
```

</details>

## 功能概览

- **应用内 Windows 更新**：在 Rudderset 内检查、列出并安装待装更新（WUA），不只打开系统更新页。
- **按 Windows 11 的分类浏览设置**：系统、蓝牙和设备、网络和 Internet、个性化、应用、账户、时间和语言、游戏、辅助功能、隐私和安全、Windows 更新，共 11 个分类。
- **离线智能搜索（Ctrl+K）**：支持中文、英文、全拼和拼音首字母（如 `rwldq`），也能处理少量拼写错误，不依赖任何在线服务。
- **可验证、可恢复的修改**：常规低、中风险设置直接执行；高风险操作及需要二次确认的操作会先显示变更内容，确认后执行。执行后回读校验，失败时自动回滚。
- **快照与恢复**：可以手动创建配置快照，快照带 SHA-256 完整性校验，可与当前状态对比，并按计划恢复。
- **操作历史**：每次变更都会记录前后的值，可恢复的项目支持一键还原。
- **可逆的快捷集成入口**：支持注册 `rudderset://` 协议（如 `rudderset://settings/system`、`rudderset://search?q=...`）、开机静默托盘驻留（`--minimized`）与开始菜单快捷方式，并可随时一键还原。开启“接管 Win+I”后，Rudderset 在运行期间通过可逆的低级键盘钩子拦截 `Win+I` 并显示自身窗口，关闭开关即卸载钩子；Rudderset 绝不修改受系统保护的 `SystemSettings.exe`。
- **高级系统管理**：在高级模式下查看进程、服务、启动项、已安装应用、驱动、磁盘与网络等信息。高级模式不会自动提升权限，也不会跳过确认。
- **外观**：浅色、深色或跟随系统，5 种强调色，柔光玻璃与轻透磨砂两种材质，以及标准 / 紧凑两种界面密度。

### 每一项设置都标明实现方式

Rudderset 不会把“跳转到系统设置页”写成“已在应用内实现”。当前目录共 400 项：

| 标注 | 含义 | 数量 |
| --- | --- | ---: |
| NATIVE 原生 | 通过注册表或 Windows API 在应用内读写，并回读校验 | 312 |
| MANAGED 受控 | 通过受控的管理流程完成，例如电源计划、DNS、专注助手、Xbox 网络、磁盘清理、疑难解答、Win+I 接管 | 67 |
| READ ONLY 只读 | 只读取并显示状态 | 19 |
| URI 跳转 | 打开对应的 Windows 原生设置页 | 0 |
| 应用偏好 | 只影响 Rudderset 自身界面 | 1 |
| 不适用 | 当前系统或版本不适用 | 1 |

当前目录已实现 **0 项纯 URI 跳转**（专注助手、专注时段、Xbox 网络、字体管理、磁盘清理、疑难解答与多显示器投影均已改为应用内原生实现）。仅默认应用修改（受 Windows 11 `UCPD.sys` / `UserChoice` 加密保护）、重置此电脑（WinRE）与新蓝牙设备安全配对受系统硬锁，界面已明确标注。

## 界面截图

以下为 Rudderset 0.1.8 界面（使用示例数据）。

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/search-palette-light.png" alt="Ctrl+K 命令面板搜索"><br><sub>Ctrl+K 命令面板</sub></td>
    <td width="50%" align="center"><img src="docs/images/search-light.png" alt="全局智能搜索结果与当前设置值"><br><sub>全局智能搜索</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/snapshots-light.png" alt="配置版本与快照"><br><sub>配置版本与快照</sub></td>
    <td width="50%" align="center"><img src="docs/images/integration-light.png" alt="一键替代 Win11 设置页面"><br><sub>一键替代 Win11 设置</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/setup-light.png" alt="首次启动的初始化设置"><br><sub>首次启动设置</sub></td>
    <td width="50%" align="center"><img src="docs/images/advanced-processes-dark.png" alt="深色模式下的高级系统管理：实时进程"><br><sub>高级系统管理 · 深色</sub></td>
  </tr>
</table>

## 安装与使用

### 系统要求

- Windows 11 x64
- Microsoft Edge WebView2 Runtime（Windows 11 通常已内置）

### 安装程序

1. 下载并运行 `Rudderset-Setup-0.1.8.exe`。
2. 默认安装到 `%LOCALAPPDATA%\Rudderset`，同时创建开始菜单和桌面快捷方式。
3. 卸载可以在“设置 → 应用 → 已安装的应用”中进行，或使用开始菜单里的卸载快捷方式。

### 便携版

1. 下载 `Rudderset-0.1.8-portable-win-x64.zip` 并解压到任意文件夹。
2. 运行 `Rudderset.exe`。请把 `WebView2Loader.dll` 保留在同一目录。

> [!TIP]
> 安装程序目前没有代码签名。如果 Windows SmartScreen 提示“Windows 已保护你的电脑”，可以先核对上面的 SHA-256，再选择“更多信息 → 仍要运行”。

## 卸载与软件自身更新

- 卸载（开始菜单“卸载 Rudderset”、安装目录 `Uninstall.exe`、Windows“已安装的应用”，或软件设置 → 关于 → “卸载并清除全部数据”）会默认清除本软件留下的全部数据：`HKCU\Software\Rudderset`、`HKCU\Software\NewSettings`、`rudderset://` 协议 `HKCU\Software\Classes\rudderset`、开机启动项 `Run\NewSettings`、桌面/开始菜单快捷方式、快照/历史/审计/界面偏好与 WebView2 缓存（`%APPDATA%\dev.gxyt.rudderset`、`%LOCALAPPDATA%\dev.gxyt.rudderset`）以及安装目录。
- 通过 Rudderset 修改过的 Windows 系统设置不会在卸载时还原；唯一例外是 Rudderset 自己写入的“永久暂停更新”策略覆盖，卸载时会恢复原值。该步骤需要管理员权限，必要时会弹出一次授权；结果记录在 `%TEMP%\rudderset-uninstall-cleanup.log`。
- 软件设置 → 关于与更新 → “检查更新”检查的是 Rudderset 在 GitHub 上的新版本（与“Windows 更新”分类中的系统补丁无关）。发现新版本后可“下载更新”，校验通过后“安装并重启”：Rudderset 先退出，安装程序在原位置升级，保留本软件数据。升级后如 `rudderset://`、开机启动或快捷方式仍指向旧路径，启动时会自动修正。

## 从源码构建

需要 Rust stable、Node.js 和 pnpm。

```bash
# Rust 核心工作区测试（可在 Linux、macOS 或 Windows 上运行）
cargo test --workspace

# 前端类型检查、构建与单元测试
cd apps/desktop
pnpm install
pnpm build
pnpm test
```

在 Linux 上预览完整界面（连接本地 Rust 后端，以后端仿真模式运行）：

```bash
# 终端 1
cargo run --bin new-settings-server

# 终端 2
cd apps/desktop && pnpm dev
```

在 Windows 11 x64 上构建桌面程序：

```powershell
pnpm --dir apps/desktop install
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

更多说明见 [架构说明](ARCHITECTURE.md)、[设置目录](docs/WINDOWS_SETTINGS_CATALOG.md) 和 [安全模型](docs/SECURITY_MODEL.md)。

## English

Rudderset is an open-source settings and system-management app for Windows 11 x64, built with Tauri 2, Rust and React. It groups settings the way Windows 11 does, adds offline search (Chinese, English and pinyin), and records how each item is implemented: changed directly in the app, handled by a managed flow, or read-only. Regular low- and medium-risk changes apply directly; high-risk changes require confirmation. Changes are verified afterwards, and supported items can be restored from history or snapshots. It provides an optional, reversible Win+I takeover (a low-level keyboard hook active while Rudderset runs brings Rudderset to the foreground instead of Windows Settings), reversible `rudderset://` deep-link registration, `--minimized` system-tray startup, and Start Menu shortcuts; it never touches `SystemSettings.exe`. The current catalog contains no items that only open a Windows Settings page; Focus assist, Focus sessions and Xbox networking are handled in the app. Changing default apps, resetting this PC and securely pairing new Bluetooth devices remain subject to Windows restrictions, which the app identifies. Download the installer or the portable zip from [Releases](https://github.com/GXYTNL/Rudderset/releases/latest).

Visit the [official website](https://rudderset.pages.dev) for an overview of features, screenshots and downloads.

## 许可证

本项目采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双许可证，你可以任选其一使用。
