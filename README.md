# Taiwan Hillside Conservation — Check slope-land risk before you build

> **Pain point:** Slope-land rules and debris-flow alerts are hard to check per parcel. This GIS layers conservation zones, realtime alerts, laws and county application contacts.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation && cd taiwan-hillside-conservation && cargo run --release → http://127.0.0.1:8923`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣山坡地查詢及水土保持平台（taiwan-hillside-conservation）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-hillside-conservation)](https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![Port](https://img.shields.io/badge/port-8923-2e7d32)](#)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation.git && cd taiwan-hillside-conservation && cargo run --release`，然後開啟 <http://127.0.0.1:8923>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

Rust axum 單一服務，彙整農業部農村發展及水土保持署與各縣市政府公開資訊：GIS 圖台（山坡地範圍、土石流潛勢溪流及影響範圍、大規模崩塌潛勢區及影響範圍、特定水土保持區等 9 圖層 MVT 向量圖磚）、即時警戒範圍（土石流／大規模崩塌紅黃警戒）、公告範圍清單（潛勢溪流 1,753 條、大規模崩塌 94 處、鄉鎮警戒基準值 175 鄉鎮）、水土保持法規查詢（14 部）、各縣市申請對應機關聯繫方式與申請表格連結（中央＋22 縣市）。免金鑰實測可得者才串接；無法串接者誠實標示官方連結，不假造。

## 資料來源（實測）

以下來源於 2026-12-25 實測，免金鑰可取得且品質足夠才串接；未串接者明標原因，不假造資料：

| 來源 | 上游 | 金鑰 | 實測結果（2026-12-25） | 本服務 API |
|---|---|---|---|---|
| 土石流及大規模崩塌警戒資料 | `ls.ardswc.gov.tw/api/LandslideAlertOpenData` | 免 | 200，目前無警戒回 `{"errorMessage":"目前無警戒"}` | `GET /api/alerts` |
| 土石流警戒資料 | `246.ardswc.gov.tw/webService/GetAlertData.ashx` | 免 | 200，目前無警戒（交叉核對） | `GET /api/alerts` |
| 土石流潛勢溪流參考雨量站雨量資料 | `246.ardswc.gov.tw/webService/GetDebrisRainData.ashx` | 免 | 200，1,753 條（編號/縣市鄉鎮村里/警戒值/參考雨量站與雨量比值） | `GET /api/debris` |
| 土石流潛勢溪流縣市鄉鎮警戒值清單 | `246.ardswc.gov.tw/WebService/GetCountyTownAlertValueList.ashx` | 免 | 200，175 鄉鎮警戒基準值 | `GET /api/alert-values` |
| 大規模崩塌潛勢區警戒值 | `246.ardswc.gov.tw/WebService/GetLSCountyTownAlertValueList.ashx` | 免 | 200，94 處（編號/名稱/縣市鄉鎮/警戒值） | `GET /api/landslide` |
| 應變小組開設資料 | `246.ardswc.gov.tw/webService/GetIDisasterInfo.ashx` | 免 | 200，230 筆歷年開設紀錄 | `GET /api/events` |
| GIS 向量圖磚（9 圖層） | `gis.ardswc.gov.tw/api/ardswc/vectortiles/shp/{layer}/{z}/{y}/{x}.pbf` | 免 | 200，z8 圖磚實測皆可得、CORS 反射 Origin；山坡地範圍（不含六都）/土石流潛勢溪流/影響範圍/集水區/大規模崩塌潛勢區/影響範圍/特定水土保持區（114 年度 54 區）/全臺崩塌地/子集水區 | `GET /api/layers`＋圖台 |
| 山坡地範圍/特定水土保持區查定分類地號查詢 | [serv.ardswc.gov.tw/B/](https://serv.ardswc.gov.tw/B/) | 官方系統 | **未串接**：地號查定屬官方查詢系統，本平台僅提供官方連結，不代查、不作正式證明 | — |
| 六都山坡地範圍 | 各直轄市政府查詢系統 | 官方系統 | **未串接**：中央圖磚不含六都，縣市窗口頁附各市機關連結 | `GET /api/directory` |
| 山坡地 KR 值/環境資料查詢 | 資料平台標示「依申請提供」 | 依申請 | **未串接**：非免金鑰開放資料 | — |
| 縣市申請窗口與表格 | 各縣市政府機關官網 | — | 2026-12-25 逐一依官網核實機關/電話/申請入口；嘉義縣、臺東縣表格直連未查得、澎湖/連江未查得山坡地公告，皆明標不假造 | `GET /api/directory` |
| 水土保持法規 | 全國法規資料庫/農業部主管法規共用系統 | 免 | 14 部法規清單與官方連結；摘要為本平台整理 | `GET /api/laws` |

上游資料由服務端快取（警戒 5 分鐘、清單 6 小時）；抓取失敗回舊快取並標示 `stale`，無快取回 502 說明。

### 判讀邊界（重要）

- **圖台僅供查詢參考**：山坡地範圍圖不含六都；是否屬山坡地、查定分類與特定水土保持區之正式認定，以主管機關公告及地號查詢結果為準。
- **警戒**：黃色＝預測雨量大於警戒基準值；紅色＝實際降雨大於警戒基準值，地方政府應勸告或強制撤離。疏散避難請依官方通知，本平台不取代災防告警。
- **雨量比值**為參考雨量站有效累積雨量相對警戒基準之比值（上游 STRT），僅供參考。
- **法規摘要非法律意見**；申請書件原則由目的事業主管機關受理後轉送水土保持主管機關審核，送件前請先向縣市窗口確認最新表格與分工。

## 功能

- 總覽與 GIS 圖台：即時警戒橫幅、資料量統計、9 圖層開關（山坡地範圍/土石流/大規模崩塌/特定水土保持區等）、國土測繪中心底圖
- 即時警戒：紅/黃警戒清單（無警戒明示）、歷年應變小組開設紀錄 230 筆
- 土石流潛勢溪流：縣市/關鍵字篩選、雨量比值排序、警戒基準值與參考雨量站；各鄉鎮警戒基準值表
- 大規模崩塌：94 處潛勢區清單與警戒基準值搜尋
- 法規查詢：14 部水土保持相關法規搜尋與官方全文連結
- 縣市窗口：中央＋22 縣市對應機關、電話、申請表格/入口連結與核實備註
- 資料來源頁：串接狀態、實測筆數、未串接原因
- CSV 下載：土石流/大規模崩塌/警戒值/縣市窗口/法規（UTF-8 BOM，含來源註記列）
- Telegram 範例：指令查詢與警戒訂閱推播（白名單、去重、mock 測試，見 `telegram/`）

## 語言切換

頁首有 **繁中 / EN** 按鈕，可即時切換繁體中文/English：介面字串、表格、placeholder 與動態摘要雙語，偏好存 localStorage（`taiwan-hillside-conservation-lang`）。縣市有英文對照；鄉鎮、村里、潛勢區名稱為專有名詞，英文介面維持原文（專名允許清單）。

## REST API

完整說明見 [docs/API.md](docs/API.md)；Agent 技能說明見 [SKILL.md](SKILL.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（誠實標示：本 repo 未內建 MCP server）。

```bash
curl http://127.0.0.1:8923/api/health
curl http://127.0.0.1:8923/api/alerts
curl "http://127.0.0.1:8923/api/debris?county=<縣市名稱>&sort=ratio&limit=20"
curl "http://127.0.0.1:8923/api/directory?q=桃園"
```

## 部署（systemd socket activation）

```bash
cargo build --release
cp systemd/taiwan-hillside-conservation.{socket,service} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-hillside-conservation.socket
curl http://127.0.0.1:8923/api/health   # 喚醒服務
```

服務僅綁 `127.0.0.1:8923`、閒置 600 秒自動停（`IDLE_TIMEOUT_SECS`，0 停用）；直接執行 binary 亦同。mimalloc 為預設 feature（`--no-default-features` 可停用）；建議環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0`。

## 開發與測試

```bash
cargo test
python3 telegram/bot.py --self-test
python3 -m unittest discover -s telegram -v
python3 examples/python.py
```

## 授權與資料著作權

程式碼 MIT（HHHuang）。上游資料著作權歸農業部農村發展及水土保持署及各縣市政府所有；本平台僅供查詢參考，行政決策請以主管機關最新公告為準並經專業判斷。

---

## English

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-hillside-conservation)](https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation.git && cd taiwan-hillside-conservation && cargo run --release`, then open <http://127.0.0.1:8923>. Prebuilt Linux x86_64 binary: [Releases](https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation/releases).

Creator: HHHuang. License: MIT (see LICENSE).

A single Rust axum service aggregating public information from the Agency of Rural Development and Soil and Water Conservation (ARDSWC), Ministry of Agriculture, and county/city governments: a GIS map (9 MVT vector-tile layers — hillside boundary, debris-flow streams and impact zones, large-landslide areas and impact zones, designated conservation areas, and more), realtime alert areas (debris-flow / large-landslide yellow and red alerts), designated-area lists (1,753 debris-flow streams, 94 large-landslide sites, 175 township thresholds), soil-and-water-conservation law lookup (14 laws), and the application authority, phone and form links for the central government plus all 22 counties/cities. Only key-free sources verified live are integrated; the rest are honestly marked with official links — nothing is fabricated.

### Data sources (verified 2026-12-25, key-free)

| Source | Upstream | Verified result | API |
|---|---|---|---|
| Debris-flow & large-landslide alerts | `ls.ardswc.gov.tw/api/LandslideAlertOpenData` | 200, no active alert at verification | `GET /api/alerts` |
| Debris-flow streams & reference rainfall | `246.ardswc.gov.tw/webService/GetDebrisRainData.ashx` | 200, 1,753 streams | `GET /api/debris` |
| Township alert thresholds | `GetCountyTownAlertValueList.ashx` | 200, 175 townships | `GET /api/alert-values` |
| Large-landslide sites & thresholds | `GetLSCountyTownAlertValueList.ashx` | 200, 94 sites | `GET /api/landslide` |
| Emergency-response activations | `GetIDisasterInfo.ashx` | 200, 230 records | `GET /api/events` |
| GIS vector tiles (9 layers) | `gis.ardswc.gov.tw/api/ardswc/vectortiles/shp/{layer}/{z}/{y}/{x}.pbf` | 200 at z8, CORS open; hillside layer excludes six special municipalities | `GET /api/layers` + map |
| Parcel-level classification lookup | [serv.ardswc.gov.tw/B/](https://serv.ardswc.gov.tw/B/) | **Not integrated** — official link only | — |
| County directory & forms | County/city agency websites | Verified one by one 2026-12-25; unverified items marked | `GET /api/directory` |
| SWC laws | MOJ Laws & Regulations Database | 14 laws with official links | `GET /api/laws` |

Cached server-side (alerts 5 min, lists 6 h); stale cache is flagged, otherwise HTTP 502 with an explanation.

### Interpretation limits

- The map is reference only; the hillside layer excludes the six special municipalities. Official designation and parcel lookup prevail.
- Yellow alert = forecast rainfall above threshold; red = observed rainfall above threshold. Follow official evacuation notices.
- Rainfall ratio is reference-gauge effective rainfall relative to the threshold (upstream STRT), for reference only.
- Law summaries are not legal advice; confirm current forms and desk assignments with the county authority before filing.

### Features

- Overview & GIS map with alert banner, counts and 9 toggleable layers on an NLSC basemap
- Realtime alerts plus 230 historical activations
- Debris-flow streams with county/keyword filters and rainfall-ratio sorting; township thresholds
- 94 large-landslide sites; 14 SWC laws; central + 22 county application directory
- CSV downloads; Telegram query/push example (allow-list, dedup, mock tests)
- Bilingual zh-TW/English UI (header toggle, localStorage); proper names stay in the original

### API & deployment

See [docs/API.md](docs/API.md), [SKILL.md](SKILL.md) and [mcp/README.md](mcp/README.md) (honest note: no built-in MCP server).

```bash
cargo build --release
cp systemd/taiwan-hillside-conservation.{socket,service} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-hillside-conservation.socket
curl http://127.0.0.1:8923/api/health
```

Binds `127.0.0.1:8923` only, exits after 600 s idle (`IDLE_TIMEOUT_SECS`, 0 disables). mimalloc is the default feature (`--no-default-features` to opt out).

### License & data copyright

Code: MIT (HHHuang). Upstream data copyright belongs to ARDSWC and the county/city governments. Reference only; official announcements and professional judgement prevail.

## 地圖引擎 / Map engine

- 繁體中文：互動地圖使用 MapLibre GL JS 4.7.1 與 OpenFreeMap 向量圖磚（OpenStreetMap 資料）；NLSC 臺灣通用電子地圖與 WMS 疊圖仍可切換。縮放、拖曳、popup 與搜尋行為維持不變；無資料或無法判讀時不標示安全。
- English: Interactive maps use MapLibre GL JS 4.7.1 with OpenFreeMap vector tiles (OpenStreetMap data); NLSC e-Map raster and WMS overlays remain switchable. Zoom, pan, popups and search are preserved; missing or cannot-judge data is never shown as safe.

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## STAC 目錄 / STAC catalog

- `GET /stac` — STAC 1.0.0 Catalog（core + collections，不宣稱 item-search）
- `GET /stac/collections`、`GET /stac/collections/{id}`、`GET /stac/collections/{id}/items`
- Collections：9 個 GIS MVT 圖層（山坡地範圍、土石流潛勢溪流/影響範圍/集水區、大規模崩塌潛勢區/影響範圍、特定水土保持區、全臺崩塌地、子集水區）＋土石流警戒、參考雨量、應變事件。時間範圍上游未知，標 `cannot_judge`、item `datetime: null`，不假造、不代表安全。空間範圍為台灣概略目錄範圍，非資料精度邊界。

STAC 1.0.0 catalog (core + collections only, no item-search claim) over the 9 GIS MVT layers plus alerts, reference rainfall and response events. Unknown temporal extent is `cannot_judge` with `datetime: null` — never fabricated, never means safe; spatial extent is the approximate Taiwan catalog extent.

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
