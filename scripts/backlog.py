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
        write_html(data)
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




HTML_PATH = ROOT / "docs" / "feature-backlog.html"

HTML_TEMPLATE = """<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8">
<title>FilmCraft 重写待办</title>
<style>
:root{--bg:#11151c;--panel:#1a2029;--line:#2a333f;--ink:#e8edf3;--dim:#8b98a8;--accent:#4fb3d9;--ok:#5fbf7f}
*{box-sizing:border-box}
body{margin:0;padding:28px 32px 80px;background:var(--bg);color:var(--ink);font:14px/1.55 -apple-system,"PingFang SC","Helvetica Neue",sans-serif}
h1{font-size:19px;margin:0 0 4px}
.sub{color:var(--dim);font-size:12px;margin-bottom:18px}
.bar{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:20px}
button{background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:7px;padding:7px 12px;font-size:13px;cursor:pointer}
button:hover{border-color:var(--accent);color:#fff}
button.primary{background:#1d4d63;border-color:#2f7d9e}
h2{font-size:13px;letter-spacing:.12em;color:var(--dim);margin:22px 0 8px;font-weight:600}
.row{display:flex;align-items:center;gap:10px;background:var(--panel);border:1px solid var(--line);border-radius:8px;padding:9px 12px;margin-bottom:6px}
.row.pinned{border-color:#2f7d9e;background:#16222c}
.row.done{opacity:.45}
.row.dragging{opacity:.35}
.id{font:12px ui-monospace,Menlo,monospace;color:var(--dim);min-width:30px}
.t{flex:1}
.note{color:var(--dim);font-size:12px;margin-top:2px}
.chips{display:flex;gap:5px;flex-wrap:wrap}
.chip{font:11px ui-monospace,Menlo,monospace;color:#9fb4c7;background:#0f151c;border:1px solid var(--line);border-radius:5px;padding:1px 5px}
.act{display:flex;gap:6px}
.act button{padding:4px 8px;font-size:12px}
.grab{cursor:grab;color:var(--dim);user-select:none}
.ok{color:var(--ok)}
#toast{position:fixed;left:50%;bottom:26px;transform:translateX(-50%);background:#1d4d63;border:1px solid #2f7d9e;color:#fff;padding:9px 16px;border-radius:8px;opacity:0;transition:opacity .25s}
#toast.show{opacity:1}
</style></head><body>
<h1>FilmCraft 重写待办</h1>
<div class="sub">点 <b>置顶</b> 把它排到最上面；置顶区可以直接拖拽排序；点 <b>做完</b> 沉底。改完点「复制 JSON」粘给我，或「下载」覆盖 <code>docs/feature-backlog.json</code>。</div>
<div class="bar">
  <button class="primary" onclick="addItem()">＋ 新增一条</button>
  <button onclick="copyJSON()">复制 JSON</button>
  <button onclick="downloadJSON()">下载 JSON</button>
  <button onclick="reset()">还原成文件里的状态</button>
  <span style="color:var(--dim);font-size:12px;align-self:center" id="count"></span>
</div>
<div id="app"></div>
<div id="toast"></div>
<script>
const BASE = __DATA__;
const KEY = "filmcraft-backlog-v1";
let state = load();

function load(){ try{ const s = JSON.parse(localStorage.getItem(KEY)); if(s && s.items) return s; }catch(e){} return structuredClone(BASE); }
function save(){ localStorage.setItem(KEY, JSON.stringify(state)); }
function reset(){ state = structuredClone(BASE); save(); render(); toast("已还原"); }
function byId(id){ return state.items.find(i=>i.id===id); }

function pin(id){ state.pinned = [id].concat(state.pinned.filter(x=>x!==id)); save(); render(); }
function unpin(id){ state.pinned = state.pinned.filter(x=>x!==id); save(); render(); }
function done(id){ const i=byId(id); i.status = i.status==="done"?"todo":"done"; if(i.status==="done") unpin(id); save(); render(); }

function nextId(){
  const used = new Set(state.items.map(i=>i.id));
  let n = 1; while(used.has("U"+n)) n++;
  return "U"+n;
}
function addItem(){
  const title = prompt("要记的问题 / 功能（一句话）：");
  if(!title) return;
  const note = prompt("补充说明（可留空）：", "") || "";
  const id = nextId();
  state.items.push({id, tier:"A", title:title.trim(), impact:"", commits:[], note:note.trim(), status:"todo"});
  state.pinned = [id].concat(state.pinned);
  save(); render(); toast("已新增并置顶："+id);
}
function editItem(id){
  const i = byId(id); if(!i) return;
  const title = prompt("标题：", i.title); if(title===null) return;
  const note = prompt("备注：", i.note || ""); if(note===null) return;
  i.title = title.trim() || i.title;
  i.note = note.trim();
  save(); render();
}
function delItem(id){
  const i = byId(id); if(!i) return;
  if(!confirm("删除 "+id+" 「"+i.title+"」？")) return;
  state.items = state.items.filter(x=>x.id!==id);
  state.pinned = state.pinned.filter(x=>x!==id);
  save(); render(); toast("已删除 "+id);
}

function makeRow(item, pinned){
  const el = document.createElement("div");
  el.className = "row" + (pinned?" pinned":"") + (item.status==="done"?" done":"");
  el.draggable = pinned;
  el.dataset.id = item.id;
  if(pinned){
    el.addEventListener("dragstart", e=>{ e.dataTransfer.setData("text/plain", item.id); el.classList.add("dragging"); });
    el.addEventListener("dragend", ()=> el.classList.remove("dragging"));
    el.addEventListener("dragover", e=> e.preventDefault());
    el.addEventListener("drop", e=>{
      e.preventDefault(); const from = e.dataTransfer.getData("text/plain");
      if(!from || from===item.id) return;
      const p = state.pinned.filter(x=>x!==from);
      const at = p.indexOf(item.id);
      p.splice(at, 0, from);
      state.pinned = p; save(); render();
    });
  }
  const grab = document.createElement("span"); grab.className="grab"; grab.textContent = pinned?"⋮⋮":"";
  const id = document.createElement("span"); id.className="id"; id.textContent = item.id;
  const t = document.createElement("div"); t.className="t";
  const name = document.createElement("div"); name.textContent = item.title; t.appendChild(name);
  if(item.note){ const n=document.createElement("div"); n.className="note"; n.textContent=item.note; t.appendChild(n); }
  if((item.commits||[]).length){ const c=document.createElement("div"); c.className="chips"; (item.commits||[]).forEach(x=>{ const s=document.createElement("span"); s.className="chip"; s.textContent=x; c.appendChild(s); }); t.appendChild(c); }
  const act = document.createElement("div"); act.className="act";
  if(item.status!=="done"){
    const b = document.createElement("button");
    b.textContent = pinned ? "取消置顶" : "置顶";
    b.onclick = ()=> pinned ? unpin(item.id) : pin(item.id);
    act.appendChild(b);
  }
  const d = document.createElement("button");
  d.textContent = item.status==="done" ? "重开" : "做完";
  d.onclick = ()=> done(item.id);
  act.appendChild(d);
  const e = document.createElement("button");
  e.textContent = "改";
  e.onclick = ()=> editItem(item.id);
  act.appendChild(e);
  const x = document.createElement("button");
  x.textContent = "删";
  x.onclick = ()=> delItem(item.id);
  act.appendChild(x);
  el.append(grab,id,t,act);
  return el;
}

const TIERS = [["A","A 档 · 每天都在碰"],["B","B 档 · 每期都用"],["C","C 档 · 偶尔用"],["D","D 档 · 待改"]];

function render(){
  const app = document.getElementById("app"); app.innerHTML="";
  const pinned = state.pinned.map(byId).filter(x=>x && x.status!=="done");
  const h1 = document.createElement("h2"); h1.textContent = `📌 置顶（${pinned.length}）`; app.appendChild(h1);
  if(!pinned.length){ const p=document.createElement("div"); p.className="sub"; p.textContent="还没有置顶项，点下面的「置顶」。"; app.appendChild(p); }
  pinned.forEach(i=> app.appendChild(makeRow(i,true)));
  TIERS.forEach(([tier,label])=>{
    const group = state.items.filter(i=>i.tier===tier && i.status!=="done" && !state.pinned.includes(i.id));
    if(!group.length) return;
    const h = document.createElement("h2"); h.textContent = `${label}（${group.length}）`; app.appendChild(h);
    group.forEach(i=> app.appendChild(makeRow(i,false)));
  });
  const doneItems = state.items.filter(i=>i.status==="done");
  const h = document.createElement("h2"); h.textContent = `✅ 已完成（${doneItems.length}）`; app.appendChild(h);
  doneItems.forEach(i=> app.appendChild(makeRow(i,false)));
  document.getElementById("count").textContent = `置顶 ${pinned.length} · 待做 ${state.items.filter(i=>i.status!=="done").length} · 完成 ${doneItems.length}`;
}

function copyJSON(){
  const text = JSON.stringify(state,null,2);
  navigator.clipboard.writeText(text).then(()=>toast("已复制 JSON，粘给我就行")).catch(()=>{
    const ta=document.createElement("textarea"); ta.value=text; document.body.appendChild(ta); ta.select();
    document.execCommand("copy"); ta.remove(); toast("已复制 JSON");
  });
}
function downloadJSON(){
  const blob = new Blob([JSON.stringify(state,null,2)], {type:"application/json"});
  const a = document.createElement("a"); a.href = URL.createObjectURL(blob); a.download = "feature-backlog.json"; a.click();
  URL.revokeObjectURL(a.href); toast("已下载，覆盖 docs/feature-backlog.json");
}
let timer;
function toast(msg){ const t=document.getElementById("toast"); t.textContent=msg; t.classList.add("show"); clearTimeout(timer); timer=setTimeout(()=>t.classList.remove("show"),1800); }
render();
</script></body></html>
"""


def write_html(data: dict) -> None:
    import json as _json
    HTML_PATH.write_text(HTML_TEMPLATE.replace("__DATA__", _json.dumps(data, ensure_ascii=False)), encoding="utf-8")
    print(f"wrote {HTML_PATH.relative_to(ROOT)}")

if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
