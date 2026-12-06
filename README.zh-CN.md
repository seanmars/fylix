<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Fylix 标志"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>高速、GPU 渲染、永不卡顿的 Windows 文件管理器。</b><br>
使用 Rust 编写，基于 GPUI 构建，封装为单个独立可执行文件。</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="最新版本"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 与 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix 深色模式主界面与预览窗格"></p>

## 为什么选择 Fylix

**始终保持流畅。** 目录枚举、排序、缩略图生成、文件夹大小统计、搜索和文件操作全部在后台线程完成。即便面对离线网络共享或包含十万个文件的文件夹，滚动、输入和切换标签页依然毫无停顿。

**即时搜索。** 在当前文件夹内边输边模糊筛选、以原生速度递归搜索子文件夹，或通过本地文件名索引瞬间搜索整台电脑。安装可选的后台服务后，Fylix 会直接读取 NTFS 主文件表并持续跟踪 USN 变更日志，确保索引始终处于最新状态。

**快速可靠的文件操作。** 本地磁盘上的大型文件夹可在零点几秒内移入 Windows 回收站，并可照常还原。复制和移动任务支持实时进度、同块物理磁盘自动排队、暂停以及撤销／重做，本地 SSD 之间的海量小文件还支持并行复制。

**专为多文件夹工作流打造。** 侧边栏纵向标签页支持固定和保存为命名工作区；任意标签页都可拆分为左右双窗格，进行同步浏览或文件夹对比。将文件直接拖拽至标签页、收藏夹或路径栏层级，即可立刻放入目标目录。

**尊重系统与隐私。** 零遥测，也不会在未经允许的情况下发起后台联网。仅当你主动开启“用 Fylix 打开文件夹”时才会写入注册表（并备份原有值，关闭后完整还原）；第三方 Windows 外壳扩展都在独立进程中运行，有缺陷的扩展不会导致 Fylix 崩溃。

如果 Fylix 对你有帮助，欢迎在 GitHub 点一个 ⭐，让更多人发现这个项目。

## 功能特性

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Fylix 双窗格分屏视图：左侧详细信息、右侧图标视图"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Fylix 原生右键菜单，包含设为 Fylix 背景与快捷操作"></td>
  </tr>
  <tr>
    <td>任意标签页均可拆分为双窗格，支持同步浏览、文件夹对比与独立视图模式。</td>
    <td>高速内置右键菜单，可固定常用 Windows 命令，完整系统菜单一键直达。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Fylix 快速预览渲染包含任务清单、表格与代码块的 Markdown 文件"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Fylix 属性窗口展示文件夹空间占用分布"></td>
  </tr>
  <tr>
    <td>快速预览（空格键）支持 GitHub 风格 Markdown、图片、PDF、Office 文档和语法高亮代码。</td>
    <td>内置属性窗口（Alt+Enter），直观呈现空间分布、SHA-256 校验值与下载文件解除锁定。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Fylix 浅色主题的图标视图与预览窗格"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Fylix 外观设置页面，包含主题、背景材质与强调色"></td>
  </tr>
  <tr>
    <td>支持详细信息、图标（最大 256 px）与分栏三种视图，并集成可调宽度的预览窗格。</td>
    <td>提供浅色、深色、深灰与跟随系统主题，支持 Mica／Acrylic／纯色材质、自定义强调色与背景图片。</td>
  </tr>
</table>

### 浏览与整理

- **三种视图模式**：详细信息、图标（支持 `Ctrl+滚轮` 自由缩放至 256 px）和分栏视图。详细信息视图支持就地展开目录树、多列排序、拖拽调整列顺序、显示链接目标及可折叠分组，且每个文件夹均可记住各自的视图与排序方式。
- **标签页、工作区与双窗格**：可固定标签页、将一组标签页保存为命名工作区、将标签页拖出成为独立窗口，或将任意标签页拆分为双窗格并共享预览窗格、同步浏览和对比文件夹差异。在侧边栏、主页或地址栏中键点击或 `Ctrl+点击` 文件夹即可在新标签页打开（文件列表中为 `Ctrl+双击`；`Ctrl+中键` 打开并切换过去）。
- **默认单窗口模式**：从其他应用打开文件夹、按 `Win+E` 或再次启动 Fylix 时，会在当前窗口中新增标签页；若偏好独立窗口，可在设置中关闭“单窗口”。配合“新窗口打开：上次的标签页”，重启后可恢复所有窗口与标签页。
- **收藏、主页与暂存架**：在侧边栏和主页以磁贴或列表形式固定文件夹，支持拖拽排序和移除，也可自定义显示别名而不更改磁盘上的原名；在 Windows 文件资源管理器固定到“快速访问”的文件夹会自动同步显示。利用“暂存架”可跨文件夹收集文件，拖拽时悬停在文件夹上也会自动打开进入。
- **灵活布局与手势**：侧边栏可调节宽度或折叠为图标栏（`Ctrl+B`，可选悬停展开），各分组均可折叠或隐藏；点击路径栏前的 `›` 可快速跳转到常用位置；支持触控板双指左右滑动前进／后退，以及独立于 Windows DPI 之外的 80%–150% 界面缩放。
- **命令面板与自定义快捷键**：按 `Ctrl+Shift+P` 即可搜索并执行任意命令，每个快捷键都可在“设置 › 键盘快捷键”中自由修改。

### 预览与快速预览

- 可调宽度的预览窗格与即时**快速预览（空格键）**，支持图片（含 SVG）、PDF、Word／Excel／PowerPoint 文档、Markdown、带语法高亮的代码与文本、压缩包、`.gz` 文件以及文件夹。
- 视频显示真实帧缩略图，PDF 显示首页缩略图。快速预览中可通过 `Ctrl+滚轮` 缩放文本、文档和 PDF，也可以将空格键配置为移交给 QuickLook 等外部预览程序。

### 搜索

- 当前文件夹即时模糊筛选、子文件夹高速递归搜索，以及全盘索引搜索，支持类型、扩展名、大小和日期筛选语法（见[搜索语法](#搜索语法)）。
- 支持在文件夹及其子文件夹内检索文件内容，涵盖纯文本、代码、PDF 和 Office 文档。
- 全盘搜索结果会优先展示你经常打开的文件和文件夹（仅本地记录，随时可在“设置 › 搜索”关闭或清除）。

### 文件操作

- 基于 Windows 外壳引擎提供实时进度、暂停、撤销和重做。面向同一块物理磁盘的任务会自动排队以减少磁头／通道争抢；支持复制后校验、本地 SSD 小文件并行复制，或移交给 TeraCopy 等外部复制工具*（实验性）*。
- 内置批量重命名、“移至新文件夹”，以及右键拖拽／按住 `Alt` 放下时的移动、复制、创建快捷方式菜单。
- 专属**属性窗口（`Alt+Enter`）**：展示精确大小、按类型和子文件夹划分的空间占用、文件属性、默认打开方式、SHA-256 校验值与解除下载锁定，一键即可打开 Windows 原生属性窗口。
- **快速回收站**：在本地磁盘上，大型目录树可在数百毫秒内直接移入 Windows 回收站，无需预先枚举每个文件，且还原体验与系统完全一致。网络驱动器、OneDrive、被占用文件或受策略限制的路径会自动交由 Windows 引擎处理，也可在设置中关闭。

### 网络、云盘、设备与压缩包

- **网络与远程位置**：离线的 SMB 共享会快速失败并展示上次缓存内容；输入 `\\服务器` 可列出所有可用共享。内置 SFTP 与 WebDAV 支持*（实验性；明文 HTTP 需针对该位置单独确认）*。可在 Fylix 中为映射驱动器和远程位置设置自定义名称，不改动 Windows 自身标签。
- **云盘与 USB 设备**：为 OneDrive 及其他云盘文件夹显示同步状态，预览时绝不会触发纯云端文件下载。通过 USB 连接的手机和 MTP 设备会显示在“此电脑”下，支持浏览、打开并复制到电脑（只读）。
- **压缩包**：支持预览与解压 ZIP 和 7z（含加密压缩包）、tar（`.gz`、`.xz`、`.bz2`、`.zst`）与 RAR，并可直接压缩为 ZIP。RAR 和 `.xz`／`.bz2`／`.zst` tar 使用 Windows 内置的 `libarchive`（在 Windows 11 23H2 及以上支持最完整）。

### Windows 集成与省电优化

- **独立菜单窗口**：菜单在独立弹出窗口中打开，靠近屏幕或窗口边缘时也不会被截断。可将“更多选项”中的常用 Windows 命令（Git Bash、Windows Terminal、VS Code、7-Zip、NanaZip 等）固定到主菜单；`Shift+右键` 可展开扩展菜单项。
- **集成 API**：启动器与自动化脚本（Listary、ALTRun、AutoHotkey、PowerShell）可通过统一的 JSON 接口读取窗口、标签页与选中项，或控制打开目录与执行命令（见 [docs/integration.md](docs/integration.md)）。
- **低功耗与空闲静默**：画面无变化时零重绘；后台索引和文件夹大小统计运行于 Windows 效率模式；最小化到系统托盘时自动释放缓存。
- **可选文件夹接管*（实验性）***：可选择由 Fylix 接管文件夹打开请求（包括浏览器的“在文件夹中显示”和其他程序的“打开文件位置”），并可另行开启 `Win+E` 与任务栏图标接管；关闭设置即可完全还原。
- **更新与多语言**：经签名校验的后台更新会在下次重启时自动安装（绝不在文件传输期间或按流量计费网络下下载）。提供原生 x64 和 ARM64 构建、任务栏跳转列表、安全弹出 USB、设置备份与导入、屏幕阅读器支持以及 7 种界面语言（英语、简体中文、繁体中文、日语、德语、西班牙语、巴西葡萄牙语）。

*实验性*功能均已覆盖自动化测试，仍在持续打磨实际使用体验，欢迎通过 [Issues](https://github.com/seanmars/fylix/issues) 反馈意见。

## 性能实测

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix 实时打开十万个文件的文件夹、流畅滚动、按大小重新排序并边输边筛选（实时速度）"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="在十万个文件与子文件夹中搜索单个文档：Windows 文件资源管理器与 Fylix 对比（2 倍速，计时器显示真实秒数）"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="将两万个文件（约 320 MB）移入 Windows 回收站：Fylix 0.1.0 耗时 0.19 秒，Windows 文件资源管理器耗时 2.8 秒（实时速度）"></p>

| 测试项 | Fylix 0.1.0 | Windows 文件资源管理器 |
| --- | --- | --- |
| 打开十万个文件的文件夹（冷启动） | **0.23 秒**完成完整列表（首帧 142 ms；纯枚举＋排序 80 ms，峰值内存 31 MB） | — |
| 在十万个文件及子文件夹中搜索单个文件 | **< 1.2 秒**（输入同时即时呈现结果） | 8.5 秒 |
| 将两万个文件（约 320 MB）移入回收站 | **0.19 秒**（可从回收站正常还原） | 2.8 秒 |

<details>
<summary>测试环境与测量方式</summary>

所有数据均在同一台 Windows 11 专业版（内部版本 26300）电脑上实测：AMD Ryzen 7 9800X3D、128 GB 内存、NVMe SSD，开启默认 Windows Defender 实时防护，文件系统缓存已预热。

- **十万文件文件夹**：使用 `cargo run --release -p genfiles -- 100000` 生成（共 100,001 项，包含子文件夹与中英文混合文件名）。冷启动时间为连续运行三次 `fylix <文件夹> --bench startup` 的中位数（`first_frame_ms`：141.9 ms、`first_listing_ms`：225.2 ms、加载阶段帧时间 p95：17.0 ms）；无界面枚举与排序由 `fylix <文件夹> --bench list` 测得（`list_total_ms`：79.7 ms、峰值工作集：30.7 MB）。
- **十万文件搜索**：两个程序在同一棵未加入 Windows Search 索引的十万文件目录树中搜索深层子文件夹内的目标 PDF，从开始搜索计时至匹配文件出现。
- **回收站**：在同一块 NVMe 固态硬盘上创建两份完全相同的两万文件目录（20 个子文件夹 × 1,000 个文件，各约 320 MB）连续测试；Fylix 使用默认快速回收站耗时 `0.187 秒`，Windows 文件资源管理器通过系统标准回收流程耗时 `2.795 秒`，两者均可从 Windows 回收站正常还原。

实际表现会因硬件、存储介质和杀毒软件配置而有所差异。Fylix 会将详细计时写入 `%LOCALAPPDATA%\Fylix\fylix.log`，你也可以随时在自己的设备上运行基准测试：

```bash
fylix --bench list     # 无界面测试枚举与排序十万个项目
fylix --bench index    # 从头构建全盘搜索索引并报告耗时与内存
```

</details>

## 安装

前往 [Releases](https://github.com/seanmars/fylix/releases) 下载最新版本。两种安装包包含完全相同的 Fylix 程序与功能：

- **独立可执行文件**（`fylix-<version>.exe`）：无需安装、无运行时依赖，放在任意目录即可运行。默认将配置保存在 `%APPDATA%\Fylix`，缓存与日志保存在 `%LOCALAPPDATA%\Fylix`。如需启用**完全便携模式**（将全部数据留在程序同目录），只需在 `fylix.exe` 旁新建名为 `portable` 的空文件或名为 `data` 的文件夹即可。
- **安装程序**（`fylix-<version>-setup.exe`）：支持免管理员权限为当前用户安装，或为所有用户安装至 Program Files，并注册开始菜单快捷方式及“Windows 设置 › 应用”卸载入口。

ARM64 设备请下载 `-arm64` 构建（`fylix-<version>-arm64.exe` 或 `fylix-<version>-arm64-setup.exe`）。

目前发布版本尚未进行 Authenticode 代码签名，首次运行时 Windows SmartScreen 可能会弹出提示。校验方式请见[验证下载文件](#验证下载文件)。

Fylix 大约每小时检查一次 GitHub Releases（可在“设置 › 关于”中关闭），且只安装通过 Fylix 专用 minisign 密钥签名校验的更新。若访问 GitHub 较慢，可在“设置 › 关于 › 更新 › 下载线路”中配置自定义镜像或 HTTP 代理（参见[隐私说明](#隐私说明)）。

<details>
<summary><b>可选后台搜索服务</b></summary>

开启**设置 › 搜索 › 实时更新**会安装一个轻量 Windows 服务（`FylixIndex`，安装时需管理员授权一次）。该服务仅读取 NTFS 主文件表和 USN 变更日志，从不读取文件内容，也不会暴露其他用户配置目录内的路径；随时可在同一设置项中卸载。

</details>

## 搜索语法

按 `Ctrl+F` 聚焦搜索框，展开下方筛选面板（按 `Tab` 进入）可切换范围（**当前文件夹**、**子文件夹**或**此电脑**）及筛选条件。

当前文件夹内支持边输边模糊筛选（例如输入 `rprt` 可匹配 `report`）；子文件夹和全盘搜索优先展示直接命中的结果，模糊匹配项归入“相似结果”分组（若无直接命中则立即展开）。在查询前加 `'`（如 `'report`）可限定仅精确匹配。筛选语法可直接输入并组合使用：

| 筛选器 | 示例 | 说明 |
| --- | --- | --- |
| `type:` | `type:image;video`、`type:folder` | 文件分类：`folder`、`document`、`image`、`audio`、`video`、`archive`、`code`、`app` |
| `ext:` 或 `*.` | `ext:pdf;docx`、`*.png` | 文件扩展名 |
| `size:` | `size:>10mb`、`size:1mb..10mb`、`size:large` | 文件大小（`empty`、`tiny`、`small`、`medium`、`large`、`huge`、`gigantic`） |
| `dm:` | `dm:today`、`dm:7d`、`dm:2026-12`、`dm:>2026-01-01` | 修改日期：关键字、相对时间（`h`／`d`／`w`）或日期范围 |
| `file:` / `folder:` | `folder: photos` | 仅限文件或仅限文件夹 |
| `文件夹\名称` | `docs\report` | 位于名称匹配 `docs` 的文件夹内的项目 |
| `content:` | `content:"截止日期"` | 搜索文件内容，包含 PDF 和 Office 文档（当前文件夹及子文件夹） |

仅输入筛选条件而不填文件名时（如 `ext:pdf dm:7d`），结果按修改时间倒序排列。日期关键词同样支持当前界面语言（如 `今天`、`本周`）。

## 键盘快捷键

<details>
<summary>常用快捷键一览</summary>

| 按键 | 操作 |
| --- | --- |
| `Ctrl+T` | 转到文件夹（最近位置、已打开标签页与路径） |
| `Ctrl+Shift+P` | 命令面板（搜索并执行所有命令，快捷键均可在设置中自定义） |
| `Ctrl+N` | 在当前文件夹打开新窗口 |
| `Ctrl+W` · `Ctrl+Shift+T` | 关闭标签页（分屏时关闭当前窗格）· 重新打开刚关闭的标签页 |
| `Ctrl+Tab` · `Ctrl+Shift+Tab` · `Ctrl+1…9` | 切换标签页 |
| `Ctrl+Shift+S` · `Ctrl+Shift+D` | 双窗格：切换同步浏览 · 对比文件夹 |
| `Alt+C` · `Alt+M` | 分屏视图：复制 · 移动选中项至另一窗格 |
| `Ctrl+F` · `Ctrl+Shift+F` · `Ctrl+K` | 搜索当前文件夹 · 含子文件夹 · 整台电脑（`Tab` 进入范围与筛选） |
| `Ctrl+L` · `Alt+D` | 编辑地址栏 |
| `F6` · `Shift+F6` | 切换主要区域：文件列表、侧边栏、路径栏、工具栏、搜索框 |
| `Tab` · `Shift+Tab` | 依次切换焦点：各窗格、侧边栏、路径栏、工具栏按钮、搜索框 |
| `Alt+←` · `Alt+→` · `Alt+↑` | 后退 · 前进 · 返回上一级 |
| `F5` · `Ctrl+R` | 刷新 |
| `Space` | 快速预览 |
| `Alt+Enter` | 属性 |
| `F2` | 重命名（多选时批量重命名） |
| `Shift+F10` | 打开右键菜单 |
| `Ctrl+Shift+N` | 新建文件夹 |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | 复制 · 剪切 · 粘贴（与 Windows 剪贴板共享） |
| `Ctrl+Shift+C` | 复制完整路径 |
| `Ctrl+Z` · `Ctrl+Y`／`Ctrl+Shift+Z` | 撤销 · 重做上一次文件操作 |
| `Ctrl+Shift+A` | 添加到暂存架 |
| `Delete` · `Shift+Delete` | 移入回收站 · 永久删除 |
| `Ctrl+H` | 显示／隐藏隐藏项 |
| `Ctrl+B` | 折叠／展开侧边栏 |
| `Ctrl+Shift+1…4` · `Ctrl+Shift+6` | 图标视图（超大到小）· 详细信息视图 |
| `Ctrl+,` | 打开设置 |

</details>

## 无障碍支持

Fylix 通过 Windows UI Automation 向屏幕阅读器（讲述人、NVDA、JAWS）开放完整界面语义，并已通过 NVDA 与 UI Automation 工具检查。文件列表、侧边栏、标签页、路径栏、工具栏、搜索、设置、右键菜单与属性窗口均可全程键盘操作（`F6`／`Shift+F6` 在主要区域间切换）。

完整分区快捷键请参阅[键盘操作指南](docs/keyboard.md)。如发现任何控件无法到达或播报不准确，欢迎[提交 Issue](https://github.com/seanmars/fylix/issues)并注明屏幕阅读器名称及版本。

## 常见问题

<details>
<summary><b>在个人电脑或公司环境中使用 Fylix，会受 AGPL-3.0 协议限制吗？</b></summary>

不会。AGPL-3.0 仅在你分发修改后的 Fylix 或将其作为网络服务对外提供时才产生开源义务；个人或公司内部正常使用没有任何限制。

</details>

<details>
<summary><b>Fylix 会对我的系统做出哪些修改？</b></summary>

除非你明确开启，否则不会改动系统配置。

- **配置与缓存**：保存在 `%APPDATA%\Fylix` 和 `%LOCALAPPDATA%\Fylix`（便携模式下位于程序旁的 `data` 文件夹）。
- **可选搜索服务**：安装后由 Windows 注册 `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\FylixIndex`（需 UAC 授权）。
- **可选“用 Fylix 打开文件夹”**：仅在当前用户的 `HKEY_CURRENT_USER\Software\Classes` 下注册 `Folder` 的打开动作，并将原注册表项备份至 `%APPDATA%\Fylix\folder-handler-backup.json`，关闭开关或运行 `fylix --restore-explorer` 即可原样还原。若需响应管理员权限程序（如任务管理器的“打开文件位置”），开启时会请求一次 UAC 授权在 `HKEY_LOCAL_MACHINE\Software\Classes` 注册以当前标准用户身份运行的 COM 类（Fylix 本身永不以管理员权限运行）。在系统绕过注册表直接将 `Win+E` 交给资源管理器的 Windows 版本上，若开启 `Win+E` 接管，后台运行时会通过轻量键盘钩子仅检测 `Win+E` 且不记录任何按键。
- **快捷方式与凭据**：“登录时启动”和“在开始菜单显示”仅创建标准 `.lnk` 快捷方式；SFTP／WebDAV 密码仅在勾选“记住”时存入 Windows 凭据管理器。

</details>

<details>
<summary><b>如何彻底卸载 Fylix？</b></summary>

打开**设置 › 关于 › 从此电脑移除 Fylix**（如通过安装程序安装，也可在“Windows 设置 › 应用”中卸载）。该功能会自动移除可选搜索服务、还原文件夹打开程序设置、删除开始菜单和开机启动快捷方式、清理已保存的远程凭据与跳转列表、删除 `%LOCALAPPDATA%\Fylix` 和 `%APPDATA%\Fylix`（除非勾选“保留设置”），最后移除可执行文件本身。

也可在终端运行 `fylix --uninstall`（支持 `--keep-settings`、`--quiet`、`--dry-run`）。若手动删除独立版 exe，请先关闭“用 Fylix 打开文件夹”或运行 `fylix --restore-explorer`。

</details>

<details>
<summary><b>为什么 SmartScreen 或杀毒软件会发出警告？</b></summary>

发布构建暂未进行 Authenticode 代码签名，未签名的新 exe 在 SmartScreen 中没有信誉积累。每个版本均提供 SHA-256 校验和、minisign 签名、GitHub 构建证明（`gh attestation verify fylix-<version>.exe -R seanmars/fylix`）以及 VirusTotal 扫描链接，你也可以随时从源码自行编译。若杀毒软件在自动更新重启时拦截新版本，Fylix 会自动回退到原先可用的版本并给出提示。

</details>

<details>
<summary><b>会有 Linux 或 macOS 版本吗？</b></summary>

目前暂无计划。尽管 `crates/core` 和 `crates/formats` 大部分与平台无关，但 Fylix 的核心速度优势深度依赖 Windows 原生能力（NTFS MFT／USN 日志、Win32 外壳扩展进程隔离、快速回收站）。欢迎在 Issue 中分享你的需求。

</details>

## 设计边界

为确保 Fylix 保持高速、可靠且易于长期维护，以下几类高频请求明确不纳入规划：

- **进程内插件或扩展**：文件管理器每天会被打开上百次，加载到主进程内的第三方代码一旦出错、卡顿或崩溃，就会直接破坏体验并束缚底层演进；因此连 Windows 自带的右键扩展也运行在独立进程中。**替代方式：** 使用外部 JSON [集成 API](docs/integration.md) 配合启动器或脚本联动 Fylix。
- **向其他进程注入代码（替换打开／保存对话框）**：Fylix 不会注入 DLL 或覆盖系统组件来劫持其他软件的文件对话框。
- **自动以管理员身份运行**：Fylix 始终以普通用户权限运行，即便以管理员身份启动也会主动降权。仅在单个文件操作确实需要提权（例如粘贴到 `Program Files`）时，才由 Windows UAC 在外部进程中单独执行该操作。
- **针对单个软件的专用适配**：不为某款特定启动器或同步客户端编写特例代码，所有工具统一使用集成 API 和标准 Windows 机制。
- **未经请求的联网行为**：无遥测，除可关闭的签名更新检查与你主动访问的远程位置外不发起任何网络连接。
- **内嵌网页浏览器**：不集成浏览器引擎，不在地址栏加载网页，也不在预览中执行动态 HTML。
- **设置项膨胀与速度退化**：任何会拖慢启动、列目录或右键响应的功能，即便提供开关也不会合入。
- **暂不接受 Pull Request**：Fylix 目前暂不接受外部 PR（见 [CONTRIBUTING.md](CONTRIBUTING.md)）。非常欢迎在 [Issues](https://github.com/seanmars/fylix/issues) 提交缺陷报告、根因定位或功能建议。

## 报告问题

最便捷的方式是在 Fylix 中点击**设置 › 关于 › 报告问题 › 在 GitHub 上提交 Issue**。它会自动填入 Fylix 与 Windows 版本、核心设置和近期日志，并自动脱敏用户名、计算机名、服务器地址及文件路径；你也可以复制或导出报告，或直接查看 `%LOCALAPPDATA%\Fylix\fylix.log`。

## 从源码构建

环境要求：Windows 10 或 11、Visual Studio MSVC 构建工具以及 `rustup`（`rust-toolchain.toml` 锁定的工具链会自动安装）。

```bash
cargo fylix                                     # 编译并运行
cargo fylix -- "C:\Windows"                     # 打开指定文件夹
cargo nextest run --workspace --test-threads 1  # 串行运行完整测试套件
cargo lint                                      # 运行与 CI 一致的严格 clippy 检查
```

| 路径 | 说明 |
| --- | --- |
| `crates/core` | 平台无关核心模型：目录枚举、排序、筛选、搜索与索引 |
| `crates/formats` | 预览与内容搜索解析器：Office Open XML、Markdown、PDF 文本、EXIF、编码识别、语法高亮 |
| `crates/remote` | 远程文件系统后端（SFTP 与 WebDAV） |
| `crates/platform` | 独立于 UI 的操作系统层：文件操作、隔离外壳菜单、驱动器与回收站 |
| `crates/ui` | 设计系统与 GPUI 组件库：主题、图标、动效、文本输入与弹窗 |
| `crates/app` | GPUI 桌面应用与 Windows 集成层 |
| `crates/indexd` | 可选 Windows 后台搜索服务（NTFS MFT 与 USN 变更日志） |
| `crates/notes` | 发布说明解析器与多语言内嵌更新日志 |
| `tools/xtask` | 发布自动化工具：changeset、版本管理、许可证打包、构建与发布 |

开发规范、架构说明和发布流程详见 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [docs/architecture.md](docs/architecture.md)。

## 验证下载文件

由于发布包尚未进行 Authenticode 代码签名，每次发布均提供两种独立的验证手段：

- **GitHub 构建证明**：运行 `gh attestation verify fylix-<version>.exe -R seanmars/fylix`，可验证该可执行文件确由本仓库的 GitHub Actions 发布工作流生成。
- **Minisign 签名**：每个产物均附带 `.minisig` 签名文件，可通过 [minisign](https://jedisct1.github.io/minisign/) 验证；Fylix 内置更新器仅安装与自有密钥匹配的下载文件。

## 代码签名政策

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

签名范围、团队角色与隐私说明请参阅 [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)。

## 隐私说明

Fylix 不收集任何统计或遥测数据，从不上传与你或你的文件有关的任何信息。程序仅会在以下场景联网：约每小时检查一次 GitHub Releases 更新（可在“设置 › 关于”中关闭）、在你确认安装时下载更新，以及访问你主动打开的 SMB、SFTP 或 WebDAV 位置。

如果你所在网络访问 GitHub 较慢或受限，可通过**设置 › 关于 › 更新 › 下载线路**指定自定义的 HTTPS 镜像前缀或 HTTP 代理（`host:port`）。Fylix 不内置任何镜像，仅在你手动填写时启用；若自定义线路不可用，将自动回退直连 GitHub 并在设置中提示。无论经由何种线路，所有更新均受 Fylix 专用 minisign 密钥签名保护。

## 致谢

Fylix 构建于 Zed 的 [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 框架以及 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) 列出的开源库之上。搜索语法借鉴自 [Everything](https://www.voidtools.com/)，视觉风格受到 [Files](https://files.community/) 启发，纵向标签侧边栏致敬 Arc 浏览器。

Fylix 最初分叉自 Koimsurai 及其贡献者开发的 [Arke](https://github.com/Koimsurai/Arke)，感谢他们打下的坚实基础。

## 许可证

采用 [AGPL-3.0](LICENSE) 协议开源。Fylix 是 [Arke](https://github.com/Koimsurai/Arke) 的修改衍生版本，基于上游 commit `fff996f`（2026-12-05）分叉并于 2026-12-06 更名为 Fylix；原有版权声明均完整保留。第三方声明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)，可执行文件内所有依赖的完整许可文本见 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)（亦可在**设置 › 关于 › 许可证**中查看）。
