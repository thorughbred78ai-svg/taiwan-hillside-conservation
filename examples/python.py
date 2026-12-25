#!/usr/bin/env python3
"""Query the local taiwan-hillside-conservation API (standard library only)."""
import json
import urllib.parse
import urllib.request

BASE = "http://127.0.0.1:8923"


def get(path, **params):
    url = BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    with urllib.request.urlopen(url, timeout=60) as resp:
        return json.loads(resp.read().decode("utf-8"))


if __name__ == "__main__":
    print(get("/api/health"))
    print(get("/api/summary"))
    print(get("/api/alerts"))
    print(get("/api/debris", county="桃園市", limit=5, sort="ratio"))
    print(get("/api/landslide", limit=5))
    print(get("/api/directory", q="桃園"))
    print(get("/api/laws", q="簡易"))
