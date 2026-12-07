# 更新紀錄

由 `cargo xtask version` 從 `.changeset/` 的檔案產生；英文版是 [CHANGELOG.md](CHANGELOG.md)。

## 0.2.0 (2026-12-07)

### 新功能

- 設定 › 排序與檢視新增「圖示」檢視的圖示大小滑桿。未手動調整過圖示大小的資料夾會使用這個大小

## 0.1.1 (2026-12-07)

### 修正

- Windows 網路位置指向的共用資料夾，不會再於側邊欄的「網路」重複出現，「從清單移除」也不會再失效。首頁與路徑列的最近共用資料夾也改為依名稱排序，名稱與側邊欄一致

## 0.1.0 (2026-12-06)

### 新功能

- Fylix 第一版，源自 [Arke](https://github.com/Koimsurai/Arke)（upstream commit `fff996f`）的檔案管理器。Fylix 的設定存在 `%APPDATA%\Fylix`，不會沿用 Arke 的任何安裝資料，也可以和 Arke 同時安裝
