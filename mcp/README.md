# MCP 調用說明 / MCP Invocation — taiwan-hillside-conservation

台灣山坡地查詢及水土保持平台 / Taiwan Hillside Land & Soil-and-Water Conservation Platform · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8923`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_hillside_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_hillside_get_api_sources` | GET `/api/sources` | 來源與串接狀態 |
| `taiwan_hillside_get_api_summary` | GET `/api/summary` | 總覽計數 |
| `taiwan_hillside_get_api_alerts` | GET `/api/alerts` | 即時警戒 |
| `taiwan_hillside_get_api_debris` | GET `/api/debris` | 土石流潛勢溪流 |
| `taiwan_hillside_get_api_landslide` | GET `/api/landslide` | 大規模崩塌潛勢區 |
| `taiwan_hillside_get_api_alert_values` | GET `/api/alert-values` | 鄉鎮警戒基準值 |
| `taiwan_hillside_get_api_events` | GET `/api/events` | 歷年應變開設 |
| `taiwan_hillside_get_api_directory` | GET `/api/directory` | 縣市申請窗口 |
| `taiwan_hillside_get_api_laws` | GET `/api/laws` | 法規查詢 |
| `taiwan_hillside_get_api_layers` | GET `/api/layers` | GIS 圖層目錄 |
| `taiwan_hillside_get_api_export_csv` | GET `/api/export.csv` | CSV 匯出 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8923`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 本服務全為唯讀 GET，無寫入端點。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-hillside-conservation": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8923"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8923/api/health
curl http://127.0.0.1:8923/api/alerts
curl "http://127.0.0.1:8923/api/debris?county=<縣市名稱>&sort=ratio&limit=20"
curl "http://127.0.0.1:8923/api/directory?q=桃園"
```

## 限制 / Limitations

- 山坡地範圍圖磚不含六都；地號查定分類未串接（官方查詢系統連結見 README）。
- 警戒與疏散避難以官方通知為準；雨量比值僅供參考。
- 縣市窗口電話 2026-12-25 核實，未查得者明標，送件前請再確認。
- 資料著作權歸原提供機關所有；僅供查詢參考，行政決策請以主管機關最新公告為準並經專業判斷。
