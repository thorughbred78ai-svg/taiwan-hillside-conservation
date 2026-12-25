#!/usr/bin/env python3
"""Unit tests for telegram/bot.py with mock API (no network, no token)."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "111,222"
import bot  # noqa: E402

NONE_ALERTS = {"none": True, "alerts": [], "count": 0, "red": 0, "yellow": 0}
RED_ALERTS = {
    "none": False, "count": 1, "red": 1, "yellow": 0,
    "alerts": [{
        "level": "r", "level_zh": "紅色警戒", "debris_no": "嘉縣DF077",
        "landslide_id": None, "county_zh": "嘉義縣", "town": "阿里山鄉",
        "vill": "山美村", "updated": "2026-01-01 00:00",
    }],
}


class BotTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        bot.STATE_PATH = Path(self.tmp.name) / "state.json"

    def tearDown(self):
        self.tmp.cleanup()

    def test_allowlist(self):
        self.assertTrue(bot.is_authorized(111))
        self.assertFalse(bot.is_authorized(999))
        self.assertIn("未授權", bot.handle_command("/alerts", 999))
        self.assertIn("chat id: 999", bot.handle_command("/id", 999))

    def test_alerts_none_and_red(self):
        self.assertIn("目前無", bot.handle_command("/alerts", 111, fetch=lambda p, q=None: NONE_ALERTS))
        out = bot.handle_command("警戒", 111, fetch=lambda p, q=None: RED_ALERTS)
        self.assertIn("紅色警戒", out)
        self.assertIn("嘉縣DF077", out)

    def test_push_dedup_mock(self):
        # subscribe at baseline (no alerts), then red alert appears -> one push
        bot.handle_command("/subscribe", 111, fetch=lambda p, q=None: NONE_ALERTS)
        pushes = bot.check_pushes(fetch=lambda p, q=None: RED_ALERTS)
        self.assertEqual(len(pushes), 1)
        self.assertIn("紅色警戒", pushes[0][1])
        # same state again -> dedup, no push
        self.assertEqual(bot.check_pushes(fetch=lambda p, q=None: RED_ALERTS), [])
        # state file contains no token-like secret
        state = json.loads(bot.STATE_PATH.read_text(encoding="utf-8"))
        self.assertNotIn("token", json.dumps(state).lower())

    def test_directory_format(self):
        d = {"rows": [{"county_zh": "桃園市", "authority_zh": "桃園市政府水務局坡地管理科",
                       "phone": "03-303-3688 ext. 3770", "form_url": "https://example.invalid/"}]}
        out = bot.handle_command("/directory 桃園", 111, fetch=lambda p, q=None: d)
        self.assertIn("坡地管理科", out)


if __name__ == "__main__":
    unittest.main()
