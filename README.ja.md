<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Fylix ロゴ"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>決してフリーズしない、高速な GPU 描画 Windows ファイルエクスプローラー。</b><br>
Rust 製・GPUI ベース・単一のスタンドアロン実行ファイル。</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="最新リリース"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 および 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="プレビューペインを開いたダークモードの Fylix"></p>

## Fylix が選ばれる理由

**常に軽快な操作感。** ディレクトリ一覧の取得、並び替え、サムネイル生成、フォルダー容量の計算、検索、ファイル操作まですべて UI スレッドの外で実行されます。オフラインのネットワーク共有や 10 万件のファイルが入ったフォルダーを開いても、スクロール・入力・タブ切替が止まることはありません。

**瞬時に見つかる検索。** 現在のフォルダーを入力と同時にあいまい絞り込みでき、サブフォルダーもネイティブ速度で走査します。ローカルのファイル名インデックスによる PC 全体検索にも対応し、オプションのバックグラウンドサービスを導入すると NTFS マスターファイルテーブル（MFT）を直接読み取り、USN 変更ジャーナルを追従してインデックスを常に最新に保ちます。

**速くて安心なファイル操作。** ローカルドライブ上の大きなフォルダーもコンマ数秒で Windows のごみ箱へ移動でき、通常どおり復元できます。コピーや移動はリアルタイムの進捗表示、同一物理ドライブごとのキュー制御、一時停止、元に戻す／やり直しに対応し、ローカル SSD 間の大量の小ファイルは並列コピーで高速化します。

**複数フォルダーでの作業に最適。** 垂直サイドバーのタブはピン留めや名前付きワークスペースとしての保存が可能。どのタブも 2 ペインに分割して同期ブラウズやフォルダー比較ができ、タブ・お気に入り・パスバーの階層へ直接ドラッグ＆ドロップできます。

**システムとプライバシーへの配慮。** テレメトリは一切なく、許可のないバックグラウンド通信も行いません。レジストリへの書き込みは「Fylix でフォルダーを開く」を明示的に有効にした場合のみ行われ（元の設定をバックアップし、オフにすると完全に復元）、サードパーティ製のシェル拡張は別プロセスで隔離実行されるため、不具合のある拡張機能が Fylix をクラッシュさせることはありません。

Fylix が役に立ったら、GitHub で ⭐ を付けていただけると励みになります。

## 主な機能

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="左に詳細表示、右にアイコン表示を並べた Fylix の 2 ペイン分割ビュー"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Fylix の背景に設定やクイック操作を備えたネイティブコンテキストメニュー"></td>
  </tr>
  <tr>
    <td>どのタブも 2 ペインに分割でき、同期ブラウズ・フォルダー比較・独立した表示モードに対応。</td>
    <td>高速な独自コンテキストメニュー。よく使う Windows コマンドをピン留めでき、完全なシェルメニューもワンクリック。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="チェックリスト、表、コードブロックを含む Markdown ファイルのクイックルック表示"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="フォルダーの容量内訳を可視化する Fylix のプロパティウィンドウ"></td>
  </tr>
  <tr>
    <td>クイックルック（Space）で GitHub 風 Markdown、画像、PDF、Office 文書、シンタックスハイライト付きコードを即座に表示。</td>
    <td>独自のプロパティウィンドウ（Alt+Enter）で容量内訳、SHA-256 ハッシュ、ダウンロードファイルのブロック解除に対応。</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="ライトテーマでのアイコン表示とプレビューペイン"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="テーマ、背景マテリアル、アクセントカラーを選べる外観設定画面"></td>
  </tr>
  <tr>
    <td>詳細・アイコン（最大 256 px）・カラムの 3 種類の表示モードとサイズ調整可能なプレビューペイン。</td>
    <td>ライト／ダーク／ダークグレー／システム連動テーマ、Mica／Acrylic／ソリッド、カスタムアクセントカラーと背景画像に対応。</td>
  </tr>
</table>

### 閲覧と整理

- **3 つの表示モード**：詳細、アイコン（`Ctrl+マウスホイール` で最大 256 px まで自由に拡大縮小）、カラム表示。詳細表示ではフォルダーのインライン展開、複数列ソート、列の並べ替え、リンク先表示、折りたたみ可能なグループ化に対応し、フォルダーごとに表示とソート設定を記憶できます。
- **タブ・ワークスペース・2 ペイン**：タブのピン留め、ワークスペース保存、タブのドラッグによるウィンドウ分離、共有プレビュー付きの 2 ペイン分割（同期ブラウズ・フォルダー比較対応）。サイドバー・ホーム・アドレスバーで中クリックまたは `Ctrl+クリック` すると新しいタブで開きます（一覧では `Ctrl+ダブルクリック`、`Ctrl+中クリック` で開いて切り替え）。
- **デフォルトでシングルウィンドウ**：他アプリからのフォルダー起動、`Win+E`、再起動時はアクティブなウィンドウに新しいタブとして開きます。設定で「シングルウィンドウ」をオフにすれば別ウィンドウ運用も可能です。「新しいウィンドウで開く場所：前回のタブ」と組み合わせると、再起動後もウィンドウとタブを復元します。
- **お気に入り・ホーム・シェルフ**：サイドバーとホームにお気に入りをタイルまたはリスト表示でピン留めでき、ドラッグで並べ替え・削除や表示名のカスタマイズが可能。エクスプローラーの「クイックアクセス」も自動同期されます。複数フォルダーのファイルを一時収集できるシェルフや、ドラッグ中のスプリングロードフォルダーも備えています。
- **柔軟なレイアウトとジェスチャー**：サイドバーの幅調整・アイコン列への折りたたみ（`Ctrl+B`、ホバー展開オプション付き）、セクションの折りたたみ／非表示、パスバーの `›` からのクイックジャンプ、タッチパッドの 2 本指スワイプによる戻る／進む、Windows の DPI とは独立した 80%–150% の UI スケール調整に対応。
- **コマンドパレットとショートカット編集**：`Ctrl+Shift+P` ですべてのコマンドを検索・実行でき、全ショートカットを「設定 › キーボードショートカット」で自由に変更できます。

### プレビューとクイックルック

- 幅調整可能なプレビューペインと**クイックルック（`Space`）**で、画像（SVG 含む）、PDF、Word／Excel／PowerPoint、Markdown、シンタックスハイライト付きコードやテキスト、アーカイブ、`.gz` ファイル、フォルダーを素早く確認できます。
- 動画は実際のフレーム、PDF は 1 ページ目をサムネイル表示。クイックルックでは `Ctrl+ホイール` で拡大縮小でき、`Space` キーを QuickLook などの外部プレビューソフトに渡す設定も可能です。

### 検索

- 現在のフォルダーの即時あいまい絞り込み、サブフォルダーの高速再帰検索、PC 全体のインデックス検索に対応。種類・拡張子・サイズ・日付のフィルター構文を組み合わせられます（[検索構文](#検索構文)）。
- テキスト、ソースコード、PDF、Office 文書の中身を対象とした全文検索（現在のフォルダーとサブフォルダー）。
- PC 全体検索ではよく開くファイルやフォルダーを上位に表示（ローカルのみに保存、「設定 › 検索」で無効化・消去可能）。

### ファイル操作

- Windows シェルエンジンを基盤とし、進捗表示、一時停止、元に戻す／やり直しに対応。同一物理ドライブへの操作を自動キュー化して負荷を抑え、コピー後検証、ローカル SSD での小ファイル並列コピー、TeraCopy などの外部コピーツール連携*（実験的）*も備えています。
- 一括リネーム、「新しいフォルダーに移動」、右ドラッグ／`Alt` ドロップ時の移動・コピー・ショートカット作成メニューを搭載。
- 独自の**プロパティウィンドウ（`Alt+Enter`）**：サイズ、カテゴリ別・サブフォルダー別の容量内訳、属性、既定のアプリ、SHA-256 計算、ダウンロードのブロック解除に対応し、Windows 標準のプロパティもワンクリックで開けます。
- **高速ごみ箱**：ローカルドライブ上の大きなフォルダーを事前列挙せず数百ミリ秒で Windows のごみ箱へ移動でき、復元も通常どおり機能します。ネットワークドライブ、OneDrive、使用中ファイル、ポリシー制限下のパスは自動的に Windows エンジンへフォールバックします（設定で無効化可能）。

### ネットワーク・クラウド・デバイス・アーカイブ

- **ネットワークとリモート**：オフラインの SMB 共有は即座に応答して直前のキャッシュ内容を表示、`\\server` で共有フォルダー一覧を取得できます。SFTP および WebDAV に対応*（実験的。平文 HTTP は接続先ごとに明示的な許可が必要）*。ネットワークドライブやリモート接続先には Fylix 内だけの表示名を付けられます。
- **クラウドと USB デバイス**：OneDrive などの同期状態バッジを表示し、プレビュー時にオンライン専用ファイルを勝手にダウンロードしません。USB 接続のスマートフォンや MTP デバイスも「PC」配下に表示され、閲覧・開く・PC へのコピー（読み取り専用）が可能です。
- **アーカイブ**：ZIP・7z（パスワード付き含む）・tar（`.gz`・`.xz`・`.bz2`・`.zst`）・RAR の中身確認と展開、および ZIP 圧縮に対応。RAR と `.xz`／`.bz2`／`.zst` tar は Windows 内蔵の `libarchive` を利用します（Windows 11 23H2 以降で最も完全に対応）。

### Windows 統合と省電力設計

- **独立ポップアップメニュー**：コンテキストメニューを専用ポップアップウィンドウで開くため、画面端でも見切れません。「その他のオプション」から Git Bash、Windows Terminal、VS Code、7-Zip、NanaZip などのコマンドをメインメニューにピン留めでき、`Shift+右クリック` で拡張項目も表示します。
- **連携 API**：Listary、ALTRun、AutoHotkey、PowerShell などのランチャーやスクリプトから、統一された JSON インターフェース経由でウィンドウ・タブ・選択状態の取得や操作が可能です（[docs/integration.md](docs/integration.md)）。
- **アイドル時の低負荷**：画面に変化がない間は再描画ゼロ。インデックス構築やフォルダー容量計算は Windows の効率モードで実行され、トレイ常駐時はキャッシュを解放します。
- **フォルダーハンドラー登録*（実験的）***：ブラウザーの「フォルダーを開く」など他アプリからのフォルダー起動を Fylix で受け取る設定が可能（`Win+E` とタスクバーアイコンの切り替えも選択可）。オフにすれば完全に元に戻ります。
- **更新と多言語対応**：署名検証付きのバックグラウンド更新を次回再起動時に適用（ファイル転送中や従量制課金接続では実行しません）。x64／ARM64 ネイティブビルド、ジャンプリスト、USB の安全な取り外し、設定のバックアップ、スクリーンリーダー対応、7 言語 UI（英語・簡体字中国語・繁体字中国語・日本語・ドイツ語・スペイン語・ブラジルポルトガル語）。

*実験的*機能は自動テストで検証済みですが、実環境でのフィードバックを [Issues](https://github.com/seanmars/fylix/issues) で歓迎しています。

## パフォーマンス

<p align="center"><img src=".github/assets/responsive.gif" alt="10 万ファイル入りのフォルダーを開き、即座にスクロール・サイズ順ソート・リアルタイム絞り込みを行う Fylix（等倍速）"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="10 万ファイルとサブフォルダーから 1 つの文書を検索：Windows エクスプローラーと Fylix の比較（2 倍速・タイマーは実時間）"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="同じ 2 万ファイル（約 320 MB）を Windows のごみ箱へ移動：Fylix 0.1.0 は 0.19 秒、Windows エクスプローラーは 2.8 秒（等倍速）"></p>

| ベンチマーク | Fylix 0.1.0 | Windows エクスプローラー |
| --- | --- | --- |
| 10 万ファイル入りフォルダーを開く（コールドスタート） | **0.23 秒**で全件表示（初回フレーム 142 ms・一覧取得＋ソート 80 ms・ピークメモリ 31 MB） | — |
| 10 万ファイルとサブフォルダーから 1 ファイルを検索 | **1.2 秒未満**（入力中に結果が表示） | 8.5 秒 |
| 2 万ファイル（約 320 MB）をごみ箱へ移動 | **0.19 秒**（ごみ箱から通常どおり復元可能） | 2.8 秒 |

<details>
<summary>計測環境と手順</summary>

Windows 11 Pro（ビルド 26300）、AMD Ryzen 7 9800X3D、128 GB RAM、NVMe SSD の同一 PC 上で、標準の Windows Defender リアルタイム保護を有効・ファイルシステムキャッシュがウォームな状態で計測しました。

- **10 万ファイルフォルダー**：`cargo run --release -p genfiles -- 100000` で生成（サブフォルダーおよび日本語・中国語・ASCII 混在ファイル名を含む 100,001 件）。コールドスタートは `fylix <folder> --bench startup` を 3 回実行した中央値（`first_frame_ms`：141.9 ms、`first_listing_ms`：225.2 ms、読み込み中のフレーム時間 p95：17.0 ms）。ヘッドレスでの列挙・ソートは `fylix <folder> --bench list` で計測（`list_total_ms`：79.7 ms、ピークワーキングセット：30.7 MB）。
- **10 万ファイル検索**：Windows Search のインデックス対象外にある同一の 10 万ファイルツリーから、サブフォルダー内の対象 PDF を両アプリで検索し、開始から結果表示までを計測。
- **ごみ箱への移動**：同一 NVMe ドライブ上に 2 万ファイル（20 サブフォルダー × 1,000 ファイル、各約 320 MB）の同一フォルダーを 2 つ用意し連続実行。Fylix のデフォルト高速ごみ箱は `0.187 秒`、Windows エクスプローラーの標準シェル削除は `2.795 秒` で、いずれもごみ箱から正常に復元できました。

環境やストレージ、セキュリティソフトにより数値は異なります。Fylix の詳細な計測ログは `%LOCALAPPDATA%\Fylix\fylix.log` に出力され、次のコマンドでいつでも手元の環境を計測できます。

```bash
fylix --bench list     # 10 万件の列挙・ソートをヘッドレス計測
fylix --bench index    # 全ドライブの検索インデックス構築を計測
```

</details>

## インストール

[Releases](https://github.com/seanmars/fylix/releases) から最新版をダウンロードしてください。どちらの配布形式も中身と機能は同一です。

- **スタンドアロン exe**（`fylix-<version>.exe`）：ランタイム不要でどのフォルダーからでも起動できます。既定では設定を `%APPDATA%\Fylix`、キャッシュとログを `%LOCALAPPDATA%\Fylix` に保存します。**完全ポータブルモード**で使いたい場合は、`fylix.exe` と同じフォルダーに空の `portable` ファイル（または `data` フォルダー）を作成してください。
- **インストーラー**（`fylix-<version>-setup.exe`）：管理者権限なしで現在のユーザー向けにインストールできるほか、全ユーザー向けに Program Files へ導入することも可能で、スタートメニューおよび「設定 › アプリ」のアンインストール項目を登録します。

ARM64 環境では `-arm64` 版（`fylix-<version>-arm64.exe` または `fylix-<version>-arm64-setup.exe`）をご利用ください。

現時点では Authenticode コード署名がないため、初回起動時に Windows SmartScreen の警告が表示される場合があります。検証手順は[ダウンロードの検証](#ダウンロードの検証)をご覧ください。

Fylix は約 1 時間ごとに GitHub Releases で新バージョンを確認し（設定 › バージョン情報でオフ可能）、Fylix 独自の minisign 鍵で署名された更新のみをインストールします。GitHub への接続が遅い場合は「設定 › バージョン情報 › 更新 › ダウンロード経路」でミラーや HTTP プロキシを指定できます（[プライバシー](#プライバシー)を参照）。

<details>
<summary><b>オプションのバックグラウンド検索サービス</b></summary>

**設定 › 検索 › リアルタイム更新**を有効にすると軽量な Windows サービス（`FylixIndex`、初回のみ管理者承認が必要）がインストールされます。NTFS マスターファイルテーブルと USN 変更ジャーナルのみを参照し、ファイルの中身は一切読み取らず、他ユーザーのプロフィールフォルダー内も報告しません。同じ設定画面からいつでも削除できます。

</details>

## 検索構文

`Ctrl+F` で検索ボックスにフォーカスし、下に開くパネル（`Tab` で移動）から範囲（**このフォルダー**・**サブフォルダー**・**この PC**）とフィルターを選べます。

現在のフォルダーは入力と同時にあいまい絞り込み（`rprt` で `report` に一致）されます。サブフォルダーおよび PC 全体検索では直接一致を上位に表示し、あいまい一致は「類似の結果」にまとめます（直接一致がない場合は即座に表示）。先頭に `'`（`'report`）を付けると完全一致のみになります。フィルター構文は組み合わせて入力できます。

| フィルター | 例 | 意味 |
| --- | --- | --- |
| `type:` | `type:image;video`、`type:folder` | 種別：`folder`、`document`、`image`、`audio`、`video`、`archive`、`code`、`app` |
| `ext:` または `*.` | `ext:pdf;docx`、`*.png` | 拡張子 |
| `size:` | `size:>10mb`、`size:1mb..10mb`、`size:large` | ファイルサイズ（`empty`、`tiny`、`small`、`medium`、`large`、`huge`、`gigantic`） |
| `dm:` | `dm:today`、`dm:7d`、`dm:2026-12`、`dm:>2026-01-01` | 更新日時：キーワード、相対期間（`h`／`d`／`w`）、日付範囲 |
| `file:` / `folder:` | `folder: photos` | ファイルのみ、またはフォルダーのみ |
| `folder\name` | `docs\report` | `docs` に一致するフォルダー内の項目 |
| `content:` | `content:"期限"` | ファイル本文の検索（PDF や Office 文書を含む・現在フォルダーとサブフォルダー） |

フィルターのみを指定した場合（`ext:pdf dm:7d` など）は更新日時の新しい順に並びます。日付キーワードは表示言語でも利用できます。

## キーボード

<details>
<summary>ショートカット一覧</summary>

| キー | 操作 |
| --- | --- |
| `Ctrl+T` | フォルダーへ移動（最近の場所・開いているタブ・パス） |
| `Ctrl+Shift+P` | コマンドパレット（全コマンド検索・ショートカットは設定で変更可能） |
| `Ctrl+N` | 現在のフォルダーで新しいウィンドウを開く |
| `Ctrl+W` · `Ctrl+Shift+T` | タブを閉じる（分割時はアクティブ側）・閉じたタブを復元 |
| `Ctrl+Tab` · `Ctrl+Shift+Tab` · `Ctrl+1…9` | タブ切り替え |
| `Ctrl+Shift+S` · `Ctrl+Shift+D` | 2 ペイン：同期ブラウズ切替・フォルダー比較 |
| `Alt+C` · `Alt+M` | 分割ビュー：選択項目を反対側ペインへコピー・移動 |
| `Ctrl+F` · `Ctrl+Shift+F` · `Ctrl+K` | このフォルダー・サブフォルダー・PC 全体を検索（`Tab` で範囲とフィルターへ） |
| `Ctrl+L` · `Alt+D` | アドレスバーを編集 |
| `F6` · `Shift+F6` | 主要エリアを移動：ファイル一覧、サイドバー、パスバー、ツールバー、検索 |
| `Tab` · `Shift+Tab` | 各ペイン、サイドバー、パスバー、ツールバーボタン、検索間を移動 |
| `Alt+←` · `Alt+→` · `Alt+↑` | 戻る・進む・上の階層へ |
| `F5` · `Ctrl+R` | 更新 |
| `Space` | クイックルック |
| `Alt+Enter` | プロパティ |
| `F2` | 名前の変更（複数選択時は一括リネーム） |
| `Shift+F10` | コンテキストメニュー |
| `Ctrl+Shift+N` | 新しいフォルダー |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | コピー・切り取り・貼り付け（Windows クリップボード共有） |
| `Ctrl+Shift+C` | フルパスをコピー |
| `Ctrl+Z` · `Ctrl+Y`／`Ctrl+Shift+Z` | 直前のファイル操作を元に戻す・やり直す |
| `Ctrl+Shift+A` | シェルフに追加 |
| `Delete` · `Shift+Delete` | ごみ箱へ移動・完全に削除 |
| `Ctrl+H` | 隠しファイルの表示切替 |
| `Ctrl+B` | サイドバーの折りたたみ／展開 |
| `Ctrl+Shift+1…4` · `Ctrl+Shift+6` | アイコン表示（特大〜小）・詳細表示 |
| `Ctrl+,` | 設定を開く |

</details>

## アクセシビリティ

Fylix は Windows の UI Automation を通じてスクリーンリーダー（ナレーター、NVDA、JAWS）に対応しており、NVDA と UI Automation ツールで検証済みです。ファイル一覧、サイドバー、タブ、パスバー、ツールバー、検索、設定、コンテキストメニュー、プロパティウィンドウをキーボードだけで操作できます（`F6`／`Shift+F6` で領域移動）。

全ショートカットは[キーボードガイド](docs/keyboard.md)をご参照ください。操作できない箇所や読み上げの問題がある場合は、スクリーンリーダー名とバージョンを添えて [Issue を作成](https://github.com/seanmars/fylix/issues)してください。

## よくある質問

<details>
<summary><b>個人や職場で使うだけの場合、AGPL-3.0 の制限はありますか？</b></summary>

ありません。AGPL-3.0 の義務が発生するのは改変版を配布するかネットワークサービスとして提供する場合のみであり、個人・企業内での日常利用には制限がありません。

</details>

<details>
<summary><b>システムにどのような変更を加えますか？</b></summary>

ユーザーが明示的に有効にしない限り、システムを変更しません。

- **設定とキャッシュ**：`%APPDATA%\Fylix` と `%LOCALAPPDATA%\Fylix`（ポータブルモードでは実行ファイル横の `data` フォルダー）に保存されます。
- **オプションの検索サービス**：導入時のみ Windows サービス `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\FylixIndex` を登録します（UAC 承認が必要）。
- **オプションの「Fylix でフォルダーを開く」**：現在ユーザーの `HKEY_CURRENT_USER\Software\Classes` のみに `Folder` ハンドラーを登録し、元の値を `%APPDATA%\Fylix\folder-handler-backup.json` に退避します。設定をオフにするか `fylix --restore-explorer` を実行すれば完全に復元されます。管理者権限アプリ（タスクマネージャーの「ファイルの場所を開く」等）にも対応するため、有効化時に一度だけ標準ユーザー権限で起動する COM クラスを `HKEY_LOCAL_MACHINE\Software\Classes` に登録する確認が表示されます（Fylix 自体は管理者権限で動作しません）。`Win+E` 連動を有効にした場合、シェル登録を経由しない Windows 環境ではバックグラウンド稼働中のみ軽量なキーボードフックで `Win+E` だけを検知し、他の入力は記録しません。
- **ショートカットと認証情報**：自動起動・スタートメニュー登録は標準の `.lnk` のみ作成し、SFTP／WebDAV パスワードは「記憶する」をオンにした場合のみ Windows 資格情報マネージャーへ保存されます。

</details>

<details>
<summary><b>完全にアンインストールするには？</b></summary>

**設定 › バージョン情報 › この PC から Fylix を削除**を実行してください（インストーラー版は Windows の「設定 › アプリ」からも削除可能）。検索サービス、フォルダーハンドラー復元、ショートカット、保存済み認証情報、ジャンプリスト、`%LOCALAPPDATA%\Fylix`、`%APPDATA%\Fylix`（「設定を残す」オフ時）、実行ファイル本体まできれいに削除されます。

コマンドラインからは `fylix --uninstall`（`--keep-settings`、`--quiet`、`--dry-run` 対応）が使えます。手動で exe を削除する場合は、先に「Fylix でフォルダーを開く」をオフにするか `fylix --restore-explorer` を実行してください。

</details>

<details>
<summary><b>SmartScreen やウイルス対策ソフトが警告を出すのはなぜですか？</b></summary>

リリースバイナリには Authenticode コード署名がまだ付与されていないため、SmartScreen の評価が蓄積されていません。各リリースには SHA-256 チェックサム、minisign 署名、GitHub ビルド証明（`gh attestation verify fylix-<version>.exe -R seanmars/fylix`）、VirusTotal スキャン結果を添えており、ソースから自分でビルドすることも可能です。更新後の再起動時にセキュリティソフトが新バージョンをブロックした場合は、前のバージョンへ自動ロールバックして通知します。

</details>

<details>
<summary><b>Linux 版や macOS 版の予定はありますか？</b></summary>

現時点では予定していません。`crates/core` や `crates/formats` の多くは OS 非依存ですが、Fylix の核となる高速性は Windows 固有機能（NTFS MFT／USN ジャーナル、シェル拡張プロセス隔離、高速ごみ箱）に深く依存しています。ご要望があれば Issue でお知らせください。

</details>

## 設計方針（やらないこと）

高速性と信頼性を維持するため、以下の要望はスコープ外としています。

- **プロセス内プラグイン／拡張機能**：毎日何百回も開くファイルマネージャー内に外部コードを読み込むと、フリーズやクラッシュ、API 互換性維持の足かせになります。Windows 標準のシェル拡張ですら別プロセスに隔離しています。**代わりに：** 外部 JSON [連携 API](docs/integration.md) をご利用ください。
- **他プロセスへのコード注入（ファイルを開く／保存ダイアログの置き換え）**：DLL インジェクションやシステムコンポーネントの差し替えは行いません。
- **自動的な管理者権限昇格**：Fylix は常に通常権限で動作し、管理者起動時も一般権限へ降格します。昇格が必要な操作（`Program Files` への貼り付けなど）のみ Windows の UAC に委ねます。
- **特定アプリ専用の個別対応**：特定のランチャーや同期クライアント向けの個別コードは書かず、共通の連携 API と標準 Windows 機構で対応します。
- **意図しないネットワーク通信**：テレメトリはなく、署名付き更新確認（オフ可能）とユーザーが明示的に開いたリモート先以外には通信しません。
- **組み込み Web ブラウザー**：ブラウザーエンジンは搭載しません。
- **設定の肥大化と速度低下**：起動・一覧表示・右クリックを遅くする機能は、設定でオンオフできる場合でも採用しません。
- **プルリクエスト（現時点）**：現在は外部からの PR を受け付けていません（[CONTRIBUTING.md](CONTRIBUTING.md)）。不具合報告や原因分析、改善提案は [Issues](https://github.com/seanmars/fylix/issues) へお寄せください。

## 問題の報告

もっとも簡単なのは Fylix 内の **設定 › バージョン情報 › 問題を報告 › GitHub で Issue を開く** です。Fylix と Windows のバージョン、主要設定、直近のログをユーザー名・PC 名・サーバー名・ファイル名を自動マスクした状態で準備します。レポートのコピー・保存や `%LOCALAPPDATA%\Fylix\fylix.log` の直接表示も可能です。

## ソースからのビルド

必要環境：Windows 10 または 11、Visual Studio MSVC ビルドツール、`rustup`（`rust-toolchain.toml` で固定されたツールチェーンが自動導入されます）。

```bash
cargo fylix                                     # ビルドして起動
cargo fylix -- "C:\Windows"                     # 指定フォルダーを開く
cargo nextest run --workspace --test-threads 1  # 全テストを直列実行
cargo lint                                      # CI 相当の厳格な clippy チェック
```

| パス | 役割 |
| --- | --- |
| `crates/core` | OS 非依存のコアモデル：列挙、ソート、フィルター、検索、インデックス |
| `crates/formats` | プレビュー・本文検索用パーサー：Office Open XML、Markdown、PDF テキスト、EXIF、文字コード、ハイライト |
| `crates/remote` | リモートファイルシステム（SFTP および WebDAV） |
| `crates/platform` | UI 非依存の OS 連携層：ファイル操作、隔離シェルメニュー、ドライブ、ごみ箱 |
| `crates/ui` | デザインシステムと GPUI ウィジェット：テーマ、アイコン、モーション、入力、ポップアップ |
| `crates/app` | GPUI デスクトップアプリ本体と Windows 向け接着コード |
| `crates/indexd` | オプションの Windows バックグラウンドサービス（NTFS MFT・USN ジャーナル） |
| `crates/notes` | リリースノート解析と多言語変更履歴の埋め込み |
| `tools/xtask` | リリース自動化：changeset、バージョン管理、ライセンス生成、パッケージング、公開 |

開発ルール・アーキテクチャ・リリース手順は [CONTRIBUTING.md](CONTRIBUTING.md) と [docs/architecture.md](docs/architecture.md) をご覧ください。

## ダウンロードの検証

リリースバイナリには Authenticode 署名がまだないため、2 つの検証方法を用意しています。

- **GitHub ビルド証明**：`gh attestation verify fylix-<version>.exe -R seanmars/fylix` により、本リポジトリの GitHub Actions リリースワークフローでビルドされたことを確認できます。
- **Minisign 署名**：すべての配布ファイルに `.minisig` 署名が付属し、[minisign](https://jedisct1.github.io/minisign/) で検証できます。内蔵アップデータは Fylix の署名鍵と一致するファイルのみをインストールします。

## プライバシー

Fylix は利用状況やファイルに関するデータを一切収集・送信しません。通信を行うのは、GitHub Releases の更新確認（約 1 時間ごと・設定でオフ可能）、ユーザーが選択した更新のダウンロード、およびユーザーが明示的に開いた SMB・SFTP・WebDAV への接続のみです。

GitHub への接続が遅い環境では、**設定 › バージョン情報 › 更新 › ダウンロード経路**で独自の HTTPS ミラーや HTTP プロキシ（`host:port`）を指定できます。Fylix 自体はミラーを内蔵せず、指定された経路が失敗した場合は GitHub へ直接フォールバックします。どの経路を経由しても、更新は常に Fylix 独自の minisign 署名で検証されます。

## 謝辞

Fylix は Zed の [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) および [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) に記載されたオープンソースクレートの上に成り立っています。検索構文は [Everything](https://www.voidtools.com/)、ビジュアルデザインは [Files](https://files.community/)、垂直タブサイドバーは Arc ブラウザーから着想を得ています。

Fylix は Koimsurai 氏とコントリビューターによる [Arke](https://github.com/Koimsurai/Arke) を起点として派生しました。その土台に感謝いたします。

## ライセンス

[AGPL-3.0](LICENSE) のもとで公開されています。Fylix は [Arke](https://github.com/Koimsurai/Arke) の改変派生版であり、上流コミット `fff996f`（2026-12-05）から分岐し 2026-12-06 に Fylix へ改称されました。元の著作権表示はすべて保持しています。サードパーティ通知は [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)、同梱依存クレートのライセンス全文は [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)（**設定 › バージョン情報 › ライセンス**からも閲覧可能）に記載されています。
