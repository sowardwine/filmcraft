#!/usr/bin/env python3
"""Keep the rewrite backlog, with the items you want to watch pinned to the top.

    python3 scripts/backlog.py render            # rewrite docs/feature-backlog.md
    python3 scripts/backlog.py pin A1 A3         # pin (in that order) and render
    python3 scripts/backlog.py unpin A1          # take it off the pinned list
    python3 scripts/backlog.py done A1           # move it to "done" and render
    python3 scripts/backlog.py reopen A1         # back to its tier
    python3 scripts/backlog.py list              # ids, tiers and status

The source of truth is docs/feature-backlog.json; the markdown is generated, so
never edit docs/feature-backlog.md by hand.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JSON_PATH = ROOT / "docs" / "feature-backlog.json"
MD_PATH = ROOT / "docs" / "feature-backlog.md"
TIERS = [("A", "A 档 · 每天都在碰"), ("B", "B 档 · 每期都用"), ("C", "C 档 · 偶尔用"), ("D", "D 档 · 待改")]


def load() -> dict:
    return json.loads(JSON_PATH.read_text(encoding="utf-8"))


def save(data: dict) -> None:
    JSON_PATH.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def find(data: dict, ident: str) -> dict | None:
    for item in data["items"]:
        if item["id"].lower() == ident.lower():
            return item
    return None


def row(item: dict) -> str:
    commits = " ".join(f"`{c}`" for c in item.get("commits") or [])
    cells = [f"`{item['id']}`", item["title"], commits or "—", item.get("note") or ""]
    return "| " + " | ".join(cell.replace("|", "\\|") for cell in cells) + " |"


def render(data: dict) -> None:
    pinned = [find(data, i) for i in data.get("pinned", [])]
    pinned = [p for p in pinned if p and p["status"] != "done"]
    lines = [
        "# 重写待办清单（置顶的表）",
        "",
        "这张表由 `scripts/backlog.py` 生成，数据在 `docs/feature-backlog.json`；不要手改这个 md。",
        "",
        "- 置顶：`python3 scripts/backlog.py pin A1 A2`（按你给的顺序排）",
        "- 取消置顶：`unpin A1`；做完：`done A1`；重开：`reopen A1`",
        "",
        f"## 📌 置顶（{len(pinned)}）",
        "",
    ]
    if pinned:
        lines += ["| id | 项 | 提交 | 备注 |", "|---|---|---|---|"]
        lines += [row(p) for p in pinned]
    else:
        lines.append("_还没有置顶项。_")

    for tier, title in TIERS:
        group = [i for i in data["items"] if i["tier"] == tier and i["status"] != "done" and i["id"] not in data.get("pinned", [])]
        if not group:
            continue
        lines += ["", f"## {title}（{len(group)}）", "", "| id | 项 | 提交 | 备注 |", "|---|---|---|---|"]
        lines += [row(i) for i in group]

    done = [i for i in data["items"] if i["status"] == "done"]
    if done:
        lines += ["", f"## ✅ 已完成（{len(done)}）", ""]
        lines += [f"- ~~`{i['id']}` {i['title']}~~ — {' '.join(i.get('commits') or [])}" for i in done]

    MD_PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {MD_PATH.relative_to(ROOT)} — pinned {len(pinned)}")


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    cmd, args = argv[0], argv[1:]
    data = load()
    if cmd == "list":
        for item in data["items"]:
            pin = "*" if item["id"] in data.get("pinned", []) else " "
            print(f"{pin} {item['id']:4} {item['tier']:4} {item['status']:6} {item['title']}")
        return 0
    if cmd == "render":
        render(data)
        return 0
    if cmd == "pin":
        keep = [i for i in data.get("pinned", []) if find(data, i) and find(data, i)["id"] not in args]
        data["pinned"] = keep + [find(data, a)["id"] for a in args if find(data, a)]
        save(data)
        render(data)
        return 0
    if cmd in {"unpin", "done", "reopen"}:
        for a in args:
            item = find(data, a)
            if not item:
                print(f"no such id: {a}", file=sys.stderr)
                return 1
            if cmd == "unpin":
                data["pinned"] = [i for i in data.get("pinned", []) if i.lower() != item["id"].lower()]
            elif cmd == "done":
                item["status"] = "done"
                data["pinned"] = [i for i in data.get("pinned", []) if i.lower() != item["id"].lower()]
            else:
                item["status"] = "todo"
        save(data)
        render(data)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
