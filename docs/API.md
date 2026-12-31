# API 說明 / API Reference — taiwan-hillside-conservation

台灣山坡地查詢及水土保持平台 / Taiwan Hillside Land & Soil-and-Water Conservation Platform
Creator: HHHuang · MIT · Base URL: `http://127.0.0.1:8923`（僅綁 localhost、無登入、免金鑰）

上游資料即時抓取並快取：警戒 5 分鐘、清單 6 小時；抓取失敗回舊快取並標 `stale:true`，無快取回 HTTP 502 並說明，不假造資料。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI（雙語） | - | HTML |
| GET | `/api/health` | 健康檢查 | - | `{status,service,version}` |
| GET | `/api/sources` | 來源與串接狀態 | - | `{service,version,verified,sources[{id,name_zh,name_en,auth,api,status,records,upstream}]}` |
| GET | `/api/summary` | 總覽計數 | - | `{alerts,debris_streams,landslide_sites,alert_value_towns,events,directory_entries,laws,layers}`（上游失敗該欄為 null） |
| GET | `/api/alerts` | 即時警戒（土石流／大規模崩塌） | - | `{alerts[{type,debris_no,landslide_id,county_zh,county_en,town,vill,level,level_zh,level_en,updated,report_id}],count,red,yellow,none,message_zh,message_en,stale,cache_age_secs,source}` |
| GET | `/api/debris` | 土石流潛勢溪流清單與參考雨量 | query `county?`（中文縣市名）、`q?`、`sort?=ratio`、`limit?`（預設 200，上限 2000） | `{rows[{debris_no,county_zh,county_en,town,vill,alert_value_mm,station1,ratio1,station2,ratio2,ratio_max}],total,matched,counties,stale,source,note_zh,note_en}` |
| GET | `/api/landslide` | 大規模崩塌潛勢區與警戒值 | query `county?`、`q?`、`limit?` | `{rows[{ls_no,name,county_zh,county_en,town,alert_value_mm,lng,lat}],total,matched,stale,source}` |
| GET | `/api/alert-values` | 各鄉鎮土石流警戒基準值 | query `county?`、`q?`、`limit?` | `{rows[{county_zh,county_en,town,alert_value_mm}],total,matched,stale,source}` |
| GET | `/api/events` | 歷年應變小組開設紀錄 | query `q?`、`limit?`（預設 50） | `{rows[{id,year_roc,name,type,open_time,close_time}],total,matched,stale,source}` |
| GET | `/api/directory` | 各縣市申請對應機關與聯繫方式 | query `county?`、`q?` | `{rows[{county_zh,county_en,authority_zh,authority_en,phone,website,form_url,form_label_zh,form_label_en,note_zh,note_en}],total,note_zh,note_en}` |
| GET | `/api/laws` | 水土保持法規查詢 | query `q?` | `{rows[{name_zh,name_en,category_zh,category_en,summary_zh,summary_en,url}],total,note_zh,note_en}` |
| GET | `/api/layers` | GIS 圖層目錄（MVT 圖磚） | - | `{layers[{id,name_zh,name_en,tile_url,kind,color,note_zh,note_en}],basemaps,note_zh,note_en}` |
| GET | `/api/export.csv` | CSV 下載 | query `type=debris\|landslide\|alert-values\|directory\|laws` | CSV（UTF-8 BOM，首列來源註記） |

## 範例 / Examples

```bash
curl http://127.0.0.1:8923/api/health
curl http://127.0.0.1:8923/api/alerts
curl "http://127.0.0.1:8923/api/debris?county=桃園市&sort=ratio&limit=20"
curl "http://127.0.0.1:8923/api/landslide?q=復興"
curl "http://127.0.0.1:8923/api/directory?q=桃園"
curl "http://127.0.0.1:8923/api/laws?q=簡易"
curl -o debris.csv "http://127.0.0.1:8923/api/export.csv?type=debris"
```

## 判讀邊界 / Interpretation limits

- 警戒 `level`：`y` 黃色（預測雨量 > 基準值）、`r` 紅色（實際降雨 > 基準值）；疏散避難依地方政府通知。
- `ratio_max` 為參考雨量站有效累積雨量相對警戒基準之比值（上游 STRT），僅供參考，非警戒發布依據之完整呈現。
- 山坡地範圍圖磚不含六都；地號查定分類、正式認定請至行動水保服務網與各縣市政府查詢系統。
- 縣市窗口聯繫方式 2026-12-25 依各機關官網核實，未查得者於 `note_zh` 明標；送件前請再確認。

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
