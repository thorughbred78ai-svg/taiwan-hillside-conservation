---
name: taiwan-hillside-conservation
description: "台灣山坡地查詢及水土保持：GIS山坡地範圍/土石流潛勢溪流/大規模崩塌/特定水土保持區圖層、即時警戒、警戒基準值、水土保持法規查詢、各縣市申請窗口與表格連結。資料即時抓取農業部農村水保署開放資料並快取。Taiwan hillside GIS layers, realtime debris-flow/large-landslide alerts, thresholds, SWC laws and county application directory; upstream open data fetched live with cache. 使用者要查山坡地範圍、土石流/大規模崩塌警戒、潛勢溪流、水土保持法規或縣市申請窗口時。Use for hillside boundaries, debris-flow/landslide alerts, SWC laws and county application contacts."
---

# 台灣山坡地查詢及水土保持平台（taiwan-hillside-conservation）

**Taiwan Hillside Land & Soil-and-Water Conservation Platform** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation

## 用途與觸發時機 / Purpose & when to use

GIS 山坡地範圍／土石流潛勢溪流／大規模崩塌／特定水土保持區圖層、即時警戒、警戒基準值、水土保持法規查詢、各縣市申請窗口與表格連結。資料即時抓取農業部農村水保署開放資料並快取。

觸發：使用者要查山坡地範圍、土石流／大規模崩塌警戒、潛勢溪流、水土保持法規或縣市申請窗口時。Use for hillside boundaries, debris-flow/landslide alerts, SWC laws and county application contacts.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation.git
cd taiwan-hillside-conservation
cargo run --release   # http://127.0.0.1:8923（binary 名稱 taiwan-hillside-conservation）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行
curl http://127.0.0.1:8923/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設 8923）、`IDLE_TIMEOUT_SECS`（預設 600，0 停用）。
另有 `systemd/` socket activation 單位（127.0.0.1:8923、閒置 600 秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8923`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON {status,service,version} |
| GET | `/api/sources` | 來源與串接狀態 | - | JSON sources 清單 |
| GET | `/api/summary` | 總覽計數 | - | JSON 計數（失敗欄位 null） |
| GET | `/api/alerts` | 即時警戒 | - | JSON 警戒清單與紅/黃計數 |
| GET | `/api/debris` | 土石流潛勢溪流 | query county?,q?,sort?=ratio,limit? | JSON 溪流清單與雨量比值 |
| GET | `/api/landslide` | 大規模崩塌潛勢區 | query county?,q?,limit? | JSON 潛勢區清單與警戒值 |
| GET | `/api/alert-values` | 鄉鎮警戒基準值 | query county?,q?,limit? | JSON 鄉鎮警戒值 |
| GET | `/api/events` | 歷年應變開設 | query q?,limit? | JSON 事件清單 |
| GET | `/api/directory` | 縣市申請窗口 | query county?,q? | JSON 機關/電話/表格連結 |
| GET | `/api/laws` | 法規查詢 | query q? | JSON 法規清單與官方連結 |
| GET | `/api/layers` | GIS 圖層目錄 | - | JSON MVT 圖磚 URL |
| GET | `/api/export.csv` | CSV 匯出 | query type= | CSV |

## 判讀邊界 / Interpretation limits

- 山坡地範圍圖磚**不含六都**；地號查定分類未串接，正式認定至行動水保服務網（serv.ardswc.gov.tw/B/）與各縣市查詢系統，不要宣稱本平台可作正式證明。
- 警戒紅/黃與疏散避難以官方通知為準；雨量比值僅供參考。
- 縣市窗口電話 2026-12-25 核實，未查得者明標；回答時附備註提醒再確認。
- 法規摘要非法律意見；全文以全國法規資料庫為準。
