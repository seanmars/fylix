# 更新日志

由 `cargo xtask version` 根据 `.changeset/` 中的文件生成；英文版是 [CHANGELOG.md](CHANGELOG.md)。

## 0.2.0 (2026-12-07)

### 新功能

- 设置 › 排序和视图新增“图标”视图的图标大小滑块。未手动调整过图标大小的文件夹会使用这个大小

## 0.1.1 (2026-12-07)

### 修复

- Windows 网络位置指向的共享文件夹，不会再在侧边栏的“网络”中重复出现，“从列表中移除”也不会再失效。主页与路径栏的最近共享文件夹也改为按名称排序，名称与侧边栏一致

## 0.1.0 (2026-12-06)

### 新功能

- Fylix 第一版，源自 [Arke](https://github.com/Koimsurai/Arke)（upstream commit `fff996f`）的文件管理器。Fylix 的设置保存在 `%APPDATA%\Fylix`，不会沿用 Arke 的任何安装数据，也可以和 Arke 同时安装
