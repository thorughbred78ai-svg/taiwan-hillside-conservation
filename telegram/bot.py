#!/usr/bin/env python3
"""Telegram query/push example for taiwan-hillside-conservation.

Standard library only. The bot token is read from the environment and is
never stored in this repository. Only chat IDs listed in
TELEGRAM_ALLOWED_CHAT_IDS may query data or subscribe to pushes;
unauthorized chats can only use /id.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("HILLSIDE_API_BASE", "http://127.0.0.1:8923").rstrip("/")
STATE_PATH = Path(os.environ.get(
    "TELEGRAM_STATE_PATH",
    str(Path(__file__).resolve().parent / "telegram_subscriptions.json"),
))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "900"))
MAX_MESSAGE = 3900
PUSH_HEADING = "🔔 土石流／大規模崩塌警戒更新（{scope}）"

HELP = (
    "台灣山坡地查詢及水土保持 / Taiwan hillside & SWC\n"
    "/status - 平台狀態與資料量\n"
    "/alerts - 即時警戒（土石流／大規模崩塌）\n"
    "/debris [縣市或關鍵字] - 土石流潛勢溪流\n"
    "/landslide [關鍵字] - 大規模崩塌潛勢區\n"
    "/directory [縣市] - 縣市申請窗口\n"
    "/subscribe - 訂閱警戒推播（新增／變更去重）\n"
    "/unsubscribe、/subscriptions - 取消／查看訂閱\n"
    "/id - 顯示 chat id（設定白名單用）\n"
    "也可直接輸入：狀態、警戒、土石流、崩塌、窗口\n"
    "警戒與疏散避難以官方通知為準。"
)
ALIASES = {"狀態": "/status", "警戒": "/alerts", "土石流": "/debris", "崩塌": "/landslide", "窗口": "/directory"}


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.loads(resp.read().decode("utf-8"))


def fmt_status(s: dict[str, Any]) -> str:
    return (
        "台灣山坡地查詢及水土保持平台\n"
        f"即時警戒：{s.get('alerts')} 處\n"
        f"土石流潛勢溪流：{s.get('debris_streams')} 條\n"
        f"大規模崩塌潛勢區：{s.get('landslide_sites')} 處\n"
        f"警戒值鄉鎮：{s.get('alert_value_towns')}；歷年應變開設：{s.get('events')}\n"
        f"GIS 圖層：{s.get('layers')}；法規：{s.get('laws')}；縣市窗口：{s.get('directory_entries')}"
    )


def fmt_alerts(d: dict[str, Any]) -> str:
    if d.get("none") or not d.get("alerts"):
        return "目前無土石流／大規模崩塌警戒。\n警戒發布以農業部農村水保署與地方政府通知為準。"
    lines = [f"警戒發布中：共 {d.get('count')} 處（紅色 {d.get('red')}／黃色 {d.get('yellow')}）"]
    for a in d["alerts"][:20]:
        code = a.get("debris_no") or a.get("landslide_id") or ""
        lines.append(
            f"{a.get('level_zh')}｜{a.get('county_zh')}{a.get('town') or ''}{a.get('vill') or ''}｜{code}｜{a.get('updated') or ''}"
        )
    lines.append("疏散避難請依地方政府通知。")
    return "\n".join(lines)[:MAX_MESSAGE]


def fmt_debris(d: dict[str, Any]) -> str:
    rows = d.get("rows") or []
    if not rows:
        return "查無土石流潛勢溪流。"
    lines = [f"土石流潛勢溪流（符合 {d.get('matched')}／總計 {d.get('total')}，顯示前 {min(len(rows),15)}）"]
    for r in rows[:15]:
        lines.append(
            f"{r.get('debris_no')}｜{r.get('county_zh')}{r.get('town')}{r.get('vill')}｜警戒值 {r.get('alert_value_mm')}mm｜雨量比值 {r.get('ratio_max')}"
        )
    return "\n".join(lines)[:MAX_MESSAGE]


def fmt_landslide(d: dict[str, Any]) -> str:
    rows = d.get("rows") or []
    if not rows:
        return "查無大規模崩塌潛勢區。"
    lines = [f"大規模崩塌潛勢區（符合 {d.get('matched')}／總計 {d.get('total')}）"]
    for r in rows[:15]:
        lines.append(f"{r.get('ls_no')}｜{r.get('name')}｜警戒值 {r.get('alert_value_mm')}mm")
    return "\n".join(lines)[:MAX_MESSAGE]


def fmt_directory(d: dict[str, Any]) -> str:
    rows = d.get("rows") or []
    if not rows:
        return "查無縣市窗口。"
    lines = []
    for r in rows[:8]:
        lines.append(f"{r.get('county_zh')}｜{r.get('authority_zh')}\n電話：{r.get('phone')}")
        if r.get("form_url"):
            lines.append(f"申請入口：{r['form_url']}")
    return "\n".join(lines)[:MAX_MESSAGE]


def handle_command(text: str, chat_id: Any, fetch=api_get) -> str:
    text = (text or "").strip()
    if text in ALIASES:
        text = ALIASES[text]
    parts = text.split(maxsplit=1)
    cmd = parts[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    if cmd == "/id":
        return f"chat id: {chat_id}"
    if not is_authorized(chat_id):
        return "未授權。請先以 /id 取得 chat id，加入 TELEGRAM_ALLOWED_CHAT_IDS 白名單後重新啟動。"
    try:
        if cmd in ("/start", "/help"):
            return HELP
        if cmd == "/status":
            return fmt_status(fetch("/api/summary"))
        if cmd == "/alerts":
            return fmt_alerts(fetch("/api/alerts"))
        if cmd == "/debris":
            params: dict[str, Any] = {"limit": 15, "sort": "ratio"}
            if arg:
                params["q"] = arg
            return fmt_debris(fetch("/api/debris", params))
        if cmd == "/landslide":
            params = {"limit": 15}
            if arg:
                params["q"] = arg
            return fmt_landslide(fetch("/api/landslide", params))
        if cmd == "/directory":
            params = {}
            if arg:
                params["q"] = arg
            return fmt_directory(fetch("/api/directory", params))
        if cmd == "/subscribe":
            state = load_state()
            state.setdefault("subscriptions", {})[str(chat_id)] = {"scope": "alerts", "seen": alert_fingerprint(fetch("/api/alerts"))}
            save_state(state)
            return "已訂閱警戒推播（以目前狀態為基準，不補推舊資料；新增／變更才推播）。"
        if cmd == "/unsubscribe":
            state = load_state()
            state.get("subscriptions", {}).pop(str(chat_id), None)
            save_state(state)
            return "已取消訂閱。"
        if cmd == "/subscriptions":
            state = load_state()
            return "已訂閱：警戒推播" if str(chat_id) in state.get("subscriptions", {}) else "尚無訂閱。"
        return HELP
    except Exception as e:  # noqa: BLE001 - report, never fabricate
        return f"查詢失敗：{e}\n請確認平台已啟動（{API_BASE}），不要以舊資料判讀。"


def alert_fingerprint(d: dict[str, Any]) -> str:
    items = sorted(
        f"{a.get('level')}|{a.get('debris_no') or a.get('landslide_id')}|{a.get('county_zh')}|{a.get('town')}|{a.get('vill')}"
        for a in (d.get("alerts") or [])
    )
    return hashlib.sha256("\n".join(items).encode("utf-8")).hexdigest()


def load_state() -> dict[str, Any]:
    try:
        return json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except Exception:
        return {"subscriptions": {}}


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def check_pushes(fetch=api_get, send=None) -> list[tuple[str, str]]:
    """Return (chat_id, message) pushes for new/changed alerts; dedup by fingerprint."""
    state = load_state()
    subs = state.get("subscriptions", {})
    if not subs:
        return []
    current = fetch("/api/alerts")
    fp = alert_fingerprint(current)
    pushes: list[tuple[str, str]] = []
    for chat_id, sub in subs.items():
        if sub.get("seen") != fp:
            msg = PUSH_HEADING.format(scope="土石流／大規模崩塌") + "\n" + fmt_alerts(current)
            pushes.append((chat_id, msg))
            sub["seen"] = fp
    if pushes:
        save_state(state)
        if send:
            for chat_id, msg in pushes:
                send(chat_id, msg)
    return pushes


def telegram_call(token: str, method: str, payload: dict[str, Any]) -> dict[str, Any]:
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/{method}",
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.loads(resp.read().decode("utf-8"))


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is not set", file=sys.stderr)
        return 2
    offset = 0
    last_push = 0.0
    print("bot running; allow-list:", sorted(allowed_chat_ids()) or "(empty, /id only)")
    while True:
        try:
            updates = telegram_call(token, "getUpdates", {"offset": offset, "timeout": 30})
            for u in updates.get("result", []):
                offset = u["update_id"] + 1
                msg = u.get("message") or {}
                chat_id = (msg.get("chat") or {}).get("id")
                text = msg.get("text") or ""
                if chat_id is not None and text:
                    reply = handle_command(text, chat_id)
                    telegram_call(token, "sendMessage", {"chat_id": chat_id, "text": reply})
            if time.time() - last_push >= PUSH_INTERVAL_SECS:
                last_push = time.time()
                check_pushes(send=lambda cid, m: telegram_call(token, "sendMessage", {"chat_id": cid, "text": m}))
        except KeyboardInterrupt:
            return 0
        except Exception as e:  # noqa: BLE001
            print("error:", e, file=sys.stderr)
            time.sleep(5)


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "111"
    assert is_authorized(111) and not is_authorized(222)
    assert "chat id: 222" in handle_command("/id", 222)
    assert "未授權" in handle_command("/alerts", 222)
    mock = lambda path, params=None: {"none": True, "alerts": [], "count": 0, "red": 0, "yellow": 0}  # noqa: E731
    assert "目前無" in handle_command("/alerts", 111, fetch=mock)
    print("self-test ok")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--dry-run", action="store_true", help="query local API and print, no Telegram")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(fmt_status(api_get("/api/summary")))
        print(fmt_alerts(api_get("/api/alerts")))
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
