# Scratch Desktop Patch Tool

[English](#english) | [中文](#中文)

---

## 中文

将 [scratchblocks-to-scratch (sb2s)](https://github.com/LuYifei2011/scratchblocks-to-scratch) 用户脚本注入到 Scratch Desktop / TurboWarp 桌面版中，实现离线使用 scratchblocks 代码转换为 Scratch 积木块。

### 功能

- 🖥️ 轻量级 GUI 界面，支持中文/英文切换
- 🔍 自动检测 Scratch 3 和 TurboWarp 安装路径
- 📦 使用 [asar](https://crates.io/crates/asar) 库解包/打包 `.asar` 文件
- 🔄 一键修补与一键还原
- 🔑 Windows 自动请求管理员权限（UAC），Linux/macOS 提示使用 `sudo`
- 🐧 跨平台支持：Windows、Linux、macOS

### 使用方法

1. 从 [Releases](https://github.com/LuYifei2011/scratch_desktop_patch_tool/releases) 下载对应平台的可执行文件
2. 运行程序（Windows 可能需要以管理员身份运行）
3. 选择检测到的目标应用（Scratch 3 或 TurboWarp）
4. 点击"执行"进行修补或还原

### 从源码构建

```bash
# 安装 Rust: https://rustup.rs

# 克隆仓库
git clone https://github.com/LuYifei2011/scratch_desktop_patch_tool.git
cd scratch_desktop_patch_tool

# 构建 release 版本
cargo build --release
```

Linux 构建需要安装以下依赖：

```bash
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libgl1-mesa-dev libegl1-mesa-dev pkg-config
```

### 项目结构

| 文件 | 说明 |
|------|------|
| `src/main.rs` | 程序入口，创建 GUI 窗口 |
| `src/app.rs` | GUI 界面逻辑 |
| `src/asar.rs` | ASAR 解包/打包 |
| `src/detect.rs` | 跨平台安装路径检测 |
| `src/patcher.rs` | 修补/还原核心逻辑 |
| `src/i18n.rs` | 中英文国际化 |
| `src/elevate.rs` | 权限检查与提升 |

### 相关项目

- [scratchblocks-to-scratch](https://github.com/LuYifei2011/scratchblocks-to-scratch) — sb2s 用户脚本

### 许可证

[MIT](LICENSE)

---

## English

Inject the [scratchblocks-to-scratch (sb2s)](https://github.com/LuYifei2011/scratchblocks-to-scratch) userscript into Scratch Desktop / TurboWarp desktop for offline conversion of scratchblocks code to Scratch blocks.

### Features

- 🖥️ Lightweight GUI with Chinese/English language toggle
- 🔍 Auto-detect Scratch 3 and TurboWarp installations
- 📦 ASAR pack/unpack via the [asar](https://crates.io/crates/asar) crate
- 🔄 One-click patch and one-click restore
- 🔑 Automatic UAC elevation on Windows; `sudo` hint on Linux/macOS
- 🐧 Cross-platform: Windows, Linux, macOS

### Usage

1. Download the executable for your platform from [Releases](https://github.com/LuYifei2011/scratch_desktop_patch_tool/releases)
2. Run the program (may require administrator privileges on Windows)
3. Select the detected target application (Scratch 3 or TurboWarp)
4. Click "Execute" to patch or restore

### Build from Source

```bash
# Install Rust: https://rustup.rs

# Clone the repository
git clone https://github.com/LuYifei2011/scratch_desktop_patch_tool.git
cd scratch_desktop_patch_tool

# Build release
cargo build --release
```

Linux builds require the following dependencies:

```bash
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libgl1-mesa-dev libegl1-mesa-dev pkg-config
```

### Project Structure

| File | Description |
|------|-------------|
| `src/main.rs` | Entry point, creates GUI window |
| `src/app.rs` | GUI logic |
| `src/asar.rs` | ASAR pack/unpack |
| `src/detect.rs` | Cross-platform installation detection |
| `src/patcher.rs` | Patch/restore core logic |
| `src/i18n.rs` | Chinese/English i18n |
| `src/elevate.rs` | Permission check and elevation |

### Related Projects

- [scratchblocks-to-scratch](https://github.com/LuYifei2011/scratchblocks-to-scratch) — sb2s userscript

### License

[MIT](LICENSE)