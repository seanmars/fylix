<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Fylix 標誌"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>高速、GPU 繪製、絕不卡頓的 Windows 檔案總管。</b><br>
以 Rust 開發，基於 GPUI 打造，封裝為單一獨立執行檔。</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="最新版本"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 與 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <b>繁體中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix 深色模式主介面與預覽窗格"></p>

## 為什麼選擇 Fylix

**永遠保持流暢。** 目錄列舉、排序、縮圖產生、資料夾大小計算、搜尋與檔案操作全數在背景執行緒完成。即使面對離線的網路芳鄰或內含十萬個檔案的資料夾，捲動、打字與切換分頁依然毫無停頓。

**即時搜尋。** 在目前資料夾中邊打字邊模糊篩選、以原生速度遞迴搜尋子資料夾，或透過本機檔名索引瞬間搜尋整台電腦。安裝選用的背景服務後，Fylix 會直接讀取 NTFS 主檔案表並持續追蹤 USN 變更記錄，讓搜尋索引始終保持最新。

**快速且可靠的檔案操作。** 本機磁碟上的大型資料夾可在零點幾秒內移至 Windows 資源回收筒，並可照常還原。複製與移動作業具備即時進度、同顆實體磁碟自動排隊、暫停與復原／重做機制，本機 SSD 間的大量小檔案更支援平行複製。

**專為多資料夾工作流程打造。** 側邊欄直式分頁支援釘選與儲存為命名工作區；任何分頁皆可分割為左右雙窗格，進行同步瀏覽或資料夾比對。將檔案直接拖曳至分頁、最愛資料夾或路徑列層級，即可立刻放入目標位置。

**尊重系統與隱私。** 零遙測，也不會在未經同意下進行背景連線。僅在你主動開啟「用 Fylix 開啟資料夾」時才會寫入登錄檔（並備份原始設定，關閉後完整還原）；第三方 Windows 殼層擴充皆在獨立行程中執行，異常擴充不會拖垮 Fylix。

如果 Fylix 對你有幫助，歡迎在 GitHub 點個 ⭐，讓更多人認識這個專案。

## 功能特色

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Fylix 雙窗格分割檢視：左側詳細資料、右側圖示檢視"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Fylix 原生右鍵選單，包含設為 Fylix 背景與常用操作"></td>
  </tr>
  <tr>
    <td>任何分頁皆可分割為雙窗格，支援同步瀏覽、資料夾比對與獨立檢視模式。</td>
    <td>高速內建右鍵選單，可釘選常用 Windows 命令，完整的系統選單一鍵可達。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Fylix 快速預覽顯示包含核取清單、表格與程式碼區塊的 Markdown 檔案"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Fylix 內容視窗顯示資料夾空間占用分析"></td>
  </tr>
  <tr>
    <td>快速預覽（空白鍵）可渲染 GitHub 風格 Markdown、圖片、PDF、Office 文件與語法高亮程式碼。</td>
    <td>內建內容視窗（Alt+Enter），一眼掌握空間分布、SHA-256 雜湊值與下載檔解除封鎖。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Fylix 淺色主題的圖示檢視與預覽窗格"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Fylix 外觀設定頁面，包含主題、背景材質與強調色"></td>
  </tr>
  <tr>
    <td>支援詳細資料、圖示（最大 256 px）與欄位三種檢視，並整合可調寬度的預覽窗格。</td>
    <td>提供淺色、深色、深灰與跟隨系統主題，支援 Mica／Acrylic／純色材質、自訂強調色與背景圖片。</td>
  </tr>
</table>

### 瀏覽與整理

- **三種檢視模式**：詳細資料、圖示（支援 `Ctrl+滾輪` 自由縮放至 256 px）與欄位檢視。詳細資料檢視支援就地展開資料夾樹、多欄位排序、拖曳重排欄位、顯示連結目標以及可收合分組，且每個資料夾皆可記憶各自的檢視與排序設定。
- **分頁、工作區與雙窗格**：可釘選分頁、將分頁組存為工作區、將分頁拖出成為獨立視窗，或將任意分頁分割為左右雙窗格並共用預覽窗格、同步瀏覽與比對差異。在側邊欄、首頁或路徑列對資料夾按滑鼠中鍵或 `Ctrl+點擊` 即可在新分頁開啟（檔案清單中為 `Ctrl+按兩下`；`Ctrl+中鍵` 開啟並切換過去）。
- **預設單一視窗**：從其他程式開啟資料夾、按下 `Win+E` 或再次啟動 Fylix 時，會在目前視窗中新增分頁；若偏好各自開啟獨立視窗，可在設定中關閉「單一視窗」。搭配「新視窗開啟：上次的分頁」，重新啟動後可還原所有視窗與分頁。
- **最愛、首頁與暫存架**：在側邊欄與首頁以磚塊或清單方式釘選資料夾，支援拖曳排序與移除，亦可替最愛自訂顯示別名而不更動磁碟名稱；在 Windows 檔案總管釘選到「快速存取」的資料夾會自動同步顯示。透過「暫存架」可跨資料夾收集檔案，拖曳時停留在資料夾上也會自動展開進入。
- **彈性版面與手勢**：側邊欄可調寬或收合為圖示欄（`Ctrl+B`，可選滑鼠懸停展開），各區塊皆可收合或隱藏；點擊路徑列前的 `›` 可快速跳轉常用位置；支援觸控板兩指左右滑動上一頁／下一頁，以及獨立於 Windows DPI 之外的 80%–150% 介面縮放。
- **命令面板與自訂快速鍵**：按 `Ctrl+Shift+P` 即可搜尋並執行所有功能，每組快速鍵皆可在「設定 › 鍵盤快速鍵」中自訂。

### 預覽與快速預覽

- 可調寬度的預覽窗格與即時**快速預覽（空白鍵）**，支援圖片（含 SVG）、PDF、Word／Excel／PowerPoint 文件、Markdown、語法高亮程式碼與純文字、壓縮檔、`.gz` 檔案與資料夾。
- 影片顯示實際影格縮圖、PDF 顯示首頁縮圖。快速預覽中可用 `Ctrl+滾輪` 縮放文字、文件與 PDF，也可將空白鍵設為交給外部預覽工具（例如 QuickLook）。

### 搜尋

- 目前資料夾即時模糊篩選、子資料夾高速遞迴搜尋，以及全機索引搜尋，支援類型、副檔名、大小與日期篩選語法（見[搜尋語法](#搜尋語法)）。
- 支援在資料夾與子資料夾內搜尋檔案內容，包含純文字、程式碼、PDF 與 Office 文件。
- 全機搜尋結果會將你常開啟的檔案與資料夾排在前面（僅儲存於本機，隨時可在「設定 › 搜尋」關閉或清除）。

### 檔案操作

- 基於 Windows 殼層引擎提供即時進度、暫停、復原與重做。針對同一顆實體磁碟的作業會自動排隊以避免磁碟爭搶；支援複製後驗證、本機 SSD 小檔案平行複製，或交由 TeraCopy 等外部複製工具處理*（實驗性）*。
- 內建批次重新命名、「移至新資料夾」，以及右鍵拖曳／按住 `Alt` 放下時的移動、複製、建立捷徑選單。
- 專屬**內容視窗（`Alt+Enter`）**：清楚列出大小、檔案類別與子資料夾空間占比、屬性、預設開啟程式、SHA-256 雜湊值與下載檔解除封鎖；Windows 原生內容視窗也只需點一下即可開啟。
- **快速資源回收筒**：在本機磁碟上，大型資料夾結構會直接於數百毫秒內移至 Windows 資源回收筒，無須事先逐一列舉所有檔案，且還原方式與系統完全一致。網路磁碟、OneDrive、使用中檔案或受原則限制的路徑會自動回退給 Windows 引擎處理，亦可在設定中關閉。

### 網路、雲端、裝置與壓縮檔

- **網路與遠端位置**：離線的 SMB 共用資料夾會快速回報並顯示上次快取內容；輸入 `\\伺服器` 可列出其共用資料夾。內建 SFTP 與 WebDAV 支援*（實驗性；明文 HTTP 需針對該位置明確允許）*。對應的網路磁碟與遠端位置可在 Fylix 中另取顯示名稱，不更動 Windows 系統設定。
- **雲端與 USB 裝置**：顯示 OneDrive 等雲端資料夾的同步狀態，預覽時絕不會觸發僅存於雲端之檔案的下載。透過 USB 連接的手機與 MTP 裝置會顯示於「此電腦」下，支援瀏覽、開啟與複製回電腦（唯讀）。
- **壓縮檔**：支援預覽與解壓縮 ZIP 與 7z（含密碼保護）、tar（`.gz`、`.xz`、`.bz2`、`.zst`）與 RAR，並可直接壓縮為 ZIP。RAR 與 `.xz`／`.bz2`／`.zst` tar 採用 Windows 內建的 `libarchive`（在 Windows 11 23H2 以上支援最完整）。

### Windows 整合與效能省電

- **獨立右鍵選單視窗**：選單在專屬彈出視窗中開啟，靠近視窗邊緣也不會被裁切。可從「更多選項」釘選常用系統命令（Git Bash、Windows Terminal、VS Code、7-Zip、NanaZip 等）至主選單；`Shift+右鍵` 則顯示進階項目。
- **整合 API**：啟動器與自動化腳本（Listary、ALTRun、AutoHotkey、PowerShell）可透過統一的 JSON 介面查詢視窗、分頁與選取項目，或控制導覽與執行命令（見 [docs/integration.md](docs/integration.md)）。
- **低耗電與閒置靜默**：畫面無變動時完全不重繪；背景索引與資料夾大小計算於 Windows 效率模式下執行；縮小至系統匣時自動釋放快取。
- **選用資料夾接管*（實驗性）***：可選擇由 Fylix 取代檔案總管開啟資料夾（包含瀏覽器的「在資料夾中顯示」與其他程式的「開啟檔案位置」），並可另行勾選接管 `Win+E` 與工作列圖示；關閉設定即完整復原。
- **更新與在地化**：簽章驗證的背景更新會於下次重啟時安裝（絕不在檔案傳輸中或計量付費網路下載）。提供原生 x64 與 ARM64 版本、工作列捷徑清單、安全退出 USB、設定匯出／匯入、螢幕報讀器支援與 7 種介面語言（英文、簡體中文、繁體中文、日文、德文、西班牙文、巴西葡萄牙文）。

*實驗性*功能已具備自動化測試涵蓋，但仍在持續累積實際使用回饋，歡迎在 [Issues](https://github.com/seanmars/fylix/issues) 回報意見。

## 效能實測

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix 即時開啟十萬個檔案的資料夾、流暢捲動、依大小重新排序並邊打邊篩選（真實速度）"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="在十萬個檔案與子資料夾中搜尋單一文件：Windows 檔案總管與 Fylix 對比（2 倍速，計時器顯示真實秒數）"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="將兩萬個檔案（約 320 MB）移至 Windows 資源回收筒：Fylix 0.1.0 耗時 0.19 秒，Windows 檔案總管耗時 2.8 秒（真實速度）"></p>

| 測試項目 | Fylix 0.1.0 | Windows 檔案總管 |
| --- | --- | --- |
| 開啟十萬個檔案的資料夾（冷啟動） | **0.23 秒**完成完整列表（首幀 142 ms；純列舉＋排序 80 ms，峰值記憶體 31 MB） | — |
| 在十萬個檔案與子資料夾中搜尋單一檔案 | **< 1.2 秒**（輸入當下即時出現結果） | 8.5 秒 |
| 將兩萬個檔案（約 320 MB）移至資源回收筒 | **0.19 秒**（可自資源回收筒正常還原） | 2.8 秒 |

<details>
<summary>測試環境與量測方式</summary>

所有數據均於同一台 Windows 11 專業版（組建 26300）主機實測：AMD Ryzen 7 9800X3D、128 GB RAM、NVMe SSD，開啟預設 Windows Defender 即時防護，檔案系統快取為預熱狀態。

- **十萬檔資料夾**：使用 `cargo run --release -p genfiles -- 100000` 建立（共 100,001 個項目，含子資料夾與中英混合檔名）。冷啟動數據為執行三次 `fylix <資料夾> --bench startup` 之中位數（`first_frame_ms`：141.9 ms、`first_listing_ms`：225.2 ms、載入期間幀時間 p95：17.0 ms）；純列舉與排序以 `fylix <資料夾> --bench list` 量測（`list_total_ms`：79.7 ms、峰值工作集：30.7 MB）。
- **十萬檔搜尋**：兩個程式於同一個未納入 Windows Search 索引的十萬檔目錄樹中搜尋深層子資料夾內的目標 PDF，從搜尋開始計時至結果出現。
- **資源回收筒**：於同一顆 NVMe 磁碟建立兩份完全相同的兩萬檔目錄（20 個子資料夾 × 1,000 個檔案，各約 320 MB）連續測試；Fylix 使用預設快速資源回收筒耗時 `0.187 秒`，Windows 檔案總管透過系統標準回收流程耗時 `2.795 秒`，兩者皆可自 Windows 資源回收筒正常還原。

實際數據會因硬體、儲存媒體與防毒軟體設定而異。Fylix 會將詳細耗時記錄於 `%LOCALAPPDATA%\Fylix\fylix.log`，你也可以隨時在自己的電腦上執行基準測試：

```bash
fylix --bench list     # 無介面測試列舉與排序十萬個項目
fylix --bench index    # 從頭建立全機搜尋索引並回報耗時與記憶體
```

</details>

## 安裝方式

前往 [Releases](https://github.com/seanmars/fylix/releases) 下載最新版本。兩種發行版本包含完全相同的 Fylix 執行檔與功能：

- **獨立執行檔**（`fylix-<version>.exe`）：免安裝、無外部執行期相依，放於任意資料夾即可執行。預設將設定存於 `%APPDATA%\Fylix`，快取與日誌存於 `%LOCALAPPDATA%\Fylix`。若想啟用**完全可攜模式**（將所有設定與快取保存在執行檔旁），只需在 `fylix.exe` 同目錄建立名為 `portable` 的空檔案，或建立名為 `data` 的資料夾即可。
- **安裝程式**（`fylix-<version>-setup.exe`）：可無須系統管理員權限安裝至目前使用者帳戶，或為所有使用者安裝至 Program Files，並自動建立「開始」功能表捷徑與「Windows 設定 › 應用程式」解除安裝項目。

ARM64 裝置請下載 `-arm64` 版本（`fylix-<version>-arm64.exe` 或 `fylix-<version>-arm64-setup.exe`）。

目前建置版本尚未進行 Authenticode 程式碼簽章，首次執行時 Windows SmartScreen 可能會跳出提醒。驗證方式請參閱[驗證下載檔案](#驗證下載檔案)。

Fylix 約每小時檢查一次 GitHub Releases（可在「設定 › 關於」關閉），且僅會安裝通過 Fylix 專用 minisign 金鑰簽章驗證的更新。若連線至 GitHub 較慢，可在「設定 › 關於 › 更新 › 下載路由」設定自訂鏡像或 HTTP 代理（見[隱私聲明](#隱私聲明)）。

<details>
<summary><b>選用的背景搜尋服務</b></summary>

開啟**設定 › 搜尋 › 即時更新**會安裝一個輕量 Windows 服務（`FylixIndex`，安裝時需經過一次系統管理員同意）。此服務僅讀取 NTFS 主檔案表與 USN 變更記錄，絕不讀取檔案內容，也不會回報其他使用者設定檔資料夾內的路徑；隨時可於同一設定處移除。

</details>

## 搜尋語法

按 `Ctrl+F` 聚焦搜尋框，下方展開的面板（按 `Tab` 進入）可切換範圍（**目前資料夾**、**子資料夾**或**此電腦**）與各式篩選條件。

在目前資料夾內會邊打字邊模糊比對（例如輸入 `rprt` 可找到 `report`）；子資料夾與全機搜尋則會優先列出直接符合的項目，並將模糊相符的結果歸於「相似結果」底下（若無直接相符項目則立即顯示）。在查詢開頭加上 `'`（例如 `'report`）可僅做精確比對。篩選語法可直接輸入並自由組合：

| 篩選條件 | 範例 | 說明 |
| --- | --- | --- |
| `type:` | `type:image;video`、`type:folder` | 檔案類型：`folder`、`document`、`image`、`audio`、`video`、`archive`、`code`、`app` |
| `ext:` 或 `*.` | `ext:pdf;docx`、`*.png` | 副檔名 |
| `size:` | `size:>10mb`、`size:1mb..10mb`、`size:large` | 檔案大小（`empty`、`tiny`、`small`、`medium`、`large`、`huge`、`gigantic`） |
| `dm:` | `dm:today`、`dm:7d`、`dm:2026-12`、`dm:>2026-01-01` | 修改日期：關鍵字、相對時間（`h`／`d`／`w`）或日期範圍 |
| `file:` / `folder:` | `folder: photos` | 僅限檔案或僅限資料夾 |
| `資料夾\名稱` | `docs\report` | 位於名稱符合 `docs` 之資料夾內的項目 |
| `content:` | `content:"截止日期"` | 搜尋檔案內文，包含 PDF 與 Office 文件（目前資料夾與子資料夾） |

僅輸入篩選條件而不指定檔名時（如 `ext:pdf dm:7d`），結果會依修改時間由新到舊排序。日期關鍵字也支援目前介面語言（例如 `今天`、`本週`）。

## 鍵盤快速鍵

<details>
<summary>常用快速鍵一覽</summary>

| 按鍵 | 功能 |
| --- | --- |
| `Ctrl+T` | 前往資料夾（最近位置、已開分頁與路徑） |
| `Ctrl+Shift+P` | 命令面板（搜尋並執行所有命令，快速鍵皆可在設定中自訂） |
| `Ctrl+N` | 於目前資料夾開啟新視窗 |
| `Ctrl+W` · `Ctrl+Shift+T` | 關閉分頁（分割檢視時關閉目前窗格）· 重新開啟剛關閉的分頁 |
| `Ctrl+Tab` · `Ctrl+Shift+Tab` · `Ctrl+1…9` | 切換分頁 |
| `Ctrl+Shift+S` · `Ctrl+Shift+D` | 雙窗格：切換同步瀏覽 · 比對資料夾 |
| `Alt+C` · `Alt+M` | 分割檢視：複製 · 移動選取項目至另一側窗格 |
| `Ctrl+F` · `Ctrl+Shift+F` · `Ctrl+K` | 搜尋目前資料夾 · 含子資料夾 · 整台電腦（按 `Tab` 進入範圍與篩選） |
| `Ctrl+L` · `Alt+D` | 編輯路徑列 |
| `F6` · `Shift+F6` | 切換主要區域：檔案清單、側邊欄、路徑列、工具列、搜尋框 |
| `Tab` · `Shift+Tab` | 依序移動焦點至各窗格、側邊欄、路徑列、工具列按鈕與搜尋框 |
| `Alt+←` · `Alt+→` · `Alt+↑` | 上一頁 · 下一頁 · 上一層 |
| `F5` · `Ctrl+R` | 重新整理 |
| `Space` | 快速預覽 |
| `Alt+Enter` | 內容 |
| `F2` | 重新命名（多選時批次重新命名） |
| `Shift+F10` | 開啟右鍵選單 |
| `Ctrl+Shift+N` | 新增資料夾 |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | 複製 · 剪下 · 貼上（與 Windows 剪貼簿共用） |
| `Ctrl+Shift+C` | 複製完整路徑 |
| `Ctrl+Z` · `Ctrl+Y`／`Ctrl+Shift+Z` | 復原 · 重做上一次檔案操作 |
| `Ctrl+Shift+A` | 加入暫存架 |
| `Delete` · `Shift+Delete` | 移至資源回收筒 · 永久刪除 |
| `Ctrl+H` | 顯示／隱藏隱藏項目 |
| `Ctrl+B` | 收合／展開側邊欄 |
| `Ctrl+Shift+1…4` · `Ctrl+Shift+6` | 圖示檢視（特大至小）· 詳細資料檢視 |
| `Ctrl+,` | 開啟設定 |

</details>

## 無障礙支援

Fylix 透過 Windows UI Automation 向螢幕報讀器（朗讀程式、NVDA、JAWS）公開完整介面結構，並已使用 NVDA 與 UI Automation 工具驗證。檔案清單、側邊欄、分頁、路徑列、工具列、搜尋、設定、右鍵選單與內容視窗皆可全程以鍵盤操作（`F6`／`Shift+F6` 切換各主要區域）。

完整分區快速鍵請參閱[鍵盤操作指南](docs/keyboard.md)。若發現任何介面元素無法抵達或語音朗讀異常，歡迎[提交 Issue](https://github.com/seanmars/fylix/issues)並註明所使用的報讀器與版本。

## 常見問題

<details>
<summary><b>在個人電腦或公司環境使用 Fylix，會受到 AGPL-3.0 限制嗎？</b></summary>

不會。AGPL-3.0 僅在散布修改版程式或透過網路對外提供服務時產生對應義務；單純在個人或企業內部日常使用沒有任何限制。

</details>

<details>
<summary><b>Fylix 會對我的系統做出哪些變更？</b></summary>

除非你明確啟用，否則不會改動系統設定。

- **設定與快取**：儲存於 `%APPDATA%\Fylix` 與 `%LOCALAPPDATA%\Fylix`（可攜模式則存於執行檔旁的 `data` 資料夾）。
- **選用的背景搜尋服務**：安裝時由 Windows 登錄 `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\FylixIndex`（需 UAC 同意）。
- **選用的「用 Fylix 開啟資料夾」**：僅於目前使用者帳戶下的 `HKEY_CURRENT_USER\Software\Classes` 登錄 `Folder` 的開啟動作，並將原始登錄值備份至 `%APPDATA%\Fylix\folder-handler-backup.json`，關閉設定或執行 `fylix --restore-explorer` 即完整復原。若需支援從系統管理員權限程式（如工作管理員「開啟檔案位置」）開啟，啟用時會請求一次 UAC 同意在 `HKEY_LOCAL_MACHINE\Software\Classes` 註冊以標準使用者身分啟動的 COM 類別（Fylix 本身永不以系統管理員權限執行）。在系統略過登錄表直接將 `Win+E` 導向檔案總管的 Windows 版本上，若啟用 `Win+E` 接管選項，背景執行期間會透過輕量鍵盤勾點僅偵測 `Win+E` 而不記錄任何按鍵。
- **捷徑與憑證**：「登入時啟動」與「加入開始功能表」僅建立標準 `.lnk` 捷徑；SFTP／WebDAV 密碼僅在勾選「記住」時寫入 Windows 認證管理員。

</details>

<details>
<summary><b>如何徹底移除 Fylix？</b></summary>

前往**設定 › 關於 › 從這台電腦移除 Fylix**（若是透過安裝程式安裝，亦可由「Windows 設定 › 應用程式」解除安裝）。此功能會自動移除選用的搜尋服務、還原資料夾開啟程式設定、刪除開始功能表與開機啟動捷徑、清除已儲存的遠端密碼與跳轉清單、刪除 `%LOCALAPPDATA%\Fylix` 與 `%APPDATA%\Fylix`（除非勾選「保留設定」），最後刪除執行檔本身。

亦可於終端機執行 `fylix --uninstall`（支援 `--keep-settings`、`--quiet`、`--dry-run`）。若手動刪除獨立執行檔，請務必先關閉「用 Fylix 開啟資料夾」或執行 `fylix --restore-explorer`。

</details>

<details>
<summary><b>為什麼 SmartScreen 或防毒軟體會跳出警告？</b></summary>

目前發行的執行檔尚未進行 Authenticode 程式碼簽章，未簽章的新執行檔在 SmartScreen 上尚無信譽紀錄。每個正式版本皆附帶 SHA-256 校驗碼、minisign 簽章、GitHub 建置證明（`gh attestation verify fylix-<version>.exe -R seanmars/fylix`）與 VirusTotal 掃描連結，你也可以隨時自行從原始碼建置。若防毒軟體在更新重啟時攔截新版執行檔，Fylix 會自動回復為原本可正常運作的版本並顯示提示。

</details>

<details>
<summary><b>未來會有 Linux 或 macOS 版本嗎？</b></summary>

目前暫無計畫。雖然 `crates/core` 與 `crates/formats` 大多不綁定作業系統，但 Fylix 最核心的速度優勢高度依賴 Windows 專屬機制（NTFS MFT／USN 日誌、Win32 殼層擴充行程隔離、快速資源回收筒）。若有特定需求，歡迎開 Issue 分享你的使用情境。

</details>

## 設計邊界

為了維持 Fylix 的速度、穩定度與長期可維護性，以下幾類常見需求明確列為不納入範圍：

- **行程內外掛或擴充系統**：檔案總管每天會被開啟上百次，任何載入至主行程的第三方程式碼只要發生卡頓或當機，就會拖累整個介面與後續架構演進；因此就連 Windows 系統本身的右鍵擴充也是在獨立行程中執行。**替代方案：** 請透過外部 JSON [整合 API](docs/integration.md) 搭配啟動器或腳本操作 Fylix。
- **注入其他程式（取代開啟／儲存對話框）**：Fylix 絕不進行 DLL 注入或替換系統元件來攔截其他應用程式的檔案對話框。
- **自動提權為系統管理員**：Fylix 始終以一般使用者權限執行，即使以系統管理員身分啟動也會主動降權。僅當單次檔案操作需要提權（例如貼上至 `Program Files`）時，才交由 Windows UAC 於外部行程處理該操作。
- **針對單一第三方軟體的特製程式碼**：不為特定啟動器或同步工具撰寫專屬程式碼，所有工具一律透過統一的整合 API 與標準 Windows 介面協作。
- **未經同意的網路連線**：零遙測，除了可關閉的簽章更新檢查與使用者自行開啟的遠端位置外，絕不主動對外連線。
- **內建網頁瀏覽器**：不內嵌瀏覽器引擎，不支援於路徑列開啟網頁或在預覽中執行動態 HTML。
- **過度堆疊設定與拖慢速度的功能**：任何會拖慢啟動、列目錄或右鍵開啟速度的功能，即使做成可關閉選項也不會合併。
- **暫不接受外部 Pull Request**：目前專案尚未開放外部 PR（見 [CONTRIBUTING.md](CONTRIBUTING.md)），非常歡迎透過 [Issues](https://github.com/seanmars/fylix/issues) 回報問題、分析根因或提出建議。

## 回報問題

最簡單的方式是在 Fylix 內點擊**設定 › 關於 › 回報問題 › 在 GitHub 開啟 Issue**。系統會自動填入 Fylix 與 Windows 版本、主要設定與近期日誌，並自動遮蔽帳號、電腦名稱、伺服器位址與檔案路徑；你也可選擇複製、匯出報告，或直接開啟 `%LOCALAPPDATA%\Fylix\fylix.log`。

## 從原始碼建置

環境需求：Windows 10 或 11、Visual Studio MSVC 建置工具與 `rustup`（`rust-toolchain.toml` 中指定的工具鏈版本會自動安裝）。

```bash
cargo fylix                                     # 建置並執行
cargo fylix -- "C:\Windows"                     # 開啟指定資料夾
cargo nextest run --workspace --test-threads 1  # 序列執行完整測試套件
cargo lint                                      # 執行與 CI 同等嚴格度的 clippy 檢查
```

| 路徑 | 說明 |
| --- | --- |
| `crates/core` | 跨平台核心模型：目錄列舉、排序、篩選、搜尋與索引 |
| `crates/formats` | 預覽與內容搜尋解析器：Office Open XML、Markdown、PDF 文字、EXIF、編碼偵測、語法高亮 |
| `crates/remote` | 遠端檔案系統後端（SFTP 與 WebDAV） |
| `crates/platform` | 與 UI 解耦的作業系統層：檔案操作、隔離殼層選單、磁碟與資源回收筒 |
| `crates/ui` | 設計系統與 GPUI 元件庫：主題、圖示、動畫、文字輸入與彈出視窗 |
| `crates/app` | GPUI 桌面應用程式與 Windows 整合層 |
| `crates/indexd` | 選用的 Windows 背景搜尋服務（NTFS MFT 與 USN 變更記錄） |
| `crates/notes` | 版本更新日誌解析器與多語系內嵌變更紀錄 |
| `tools/xtask` | 發行自動化工具：changeset、版號管理、授權打包、建置與發佈 |

開發規範、架構說明與發行流程請參閱 [CONTRIBUTING.md](CONTRIBUTING.md) 與 [docs/architecture.md](docs/architecture.md)。

## 驗證下載檔案

由於發行版本尚未具備 Authenticode 程式碼簽章，每次發行均提供兩種獨立驗證方式：

- **GitHub 建置證明**：執行 `gh attestation verify fylix-<version>.exe -R seanmars/fylix`，可確認該執行檔確由本儲存庫的 GitHub Actions 發行流程建置。
- **Minisign 簽章**：每個發行檔案均附帶 `.minisig` 簽章檔，可用 [minisign](https://jedisct1.github.io/minisign/) 驗證；Fylix 內建更新器亦會拒絕安裝任何未通過金鑰驗證的下載檔案。

## 程式碼簽章政策

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

簽章範圍、團隊角色與隱私說明請參閱 [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)。

## 隱私聲明

Fylix 不蒐集任何分析或遙測資料，也不會傳送任何與你或你的檔案相關的資訊。程式僅在以下情況連線：約每小時檢查一次 GitHub Releases 是否有新版本（可於「設定 › 關於」關閉）、在你選擇安裝時下載更新檔，以及連線至你自行開啟的 SMB、SFTP 或 WebDAV 位置。

若你所在的網路環境連線至 GitHub 較慢或受限，可在**設定 › 關於 › 更新 › 下載路由**指定自訂 HTTPS 鏡像前綴或 HTTP 代理（`host:port`）。Fylix 不內建任何鏡像伺服器，僅在你主動填入時才會使用；若自訂路由失敗，會自動回退為直接連線至 GitHub 並在設定中提示。無論透過何種路由，所有更新檔案皆須通過 Fylix 專用 minisign 金鑰簽章驗證。

## 致謝

Fylix 建構於 Zed 團隊開發的 [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 框架以及 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) 所列之開源套件之上。搜尋語法參考 [Everything](https://www.voidtools.com/)，視覺方向汲取自 [Files](https://files.community/)，直式分頁側邊欄則受到 Arc 瀏覽器啟發。

Fylix 最初分支自 Koimsurai 與其貢獻者開發的 [Arke](https://github.com/Koimsurai/Arke)，誠摯感謝其奠定的優秀基礎。

## 授權條款

採用 [AGPL-3.0](LICENSE) 授權。Fylix 為 [Arke](https://github.com/Koimsurai/Arke) 的修改衍生版本，分支自上游 commit `fff996f`（2026-12-05）並於 2026-12-06 更名為 Fylix；原有著作權聲明均完整保留。第三方授權聲明載於 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)，執行檔內所有相依套件之完整授權全文載於 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)（亦可於**設定 › 關於 › 授權條款**檢視）。
