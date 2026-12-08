
## 2026-12-08 19:02 下班交接（用户关机，明天继续）

- 目标已用 create_goal 固化（`goal-9f48d42d-d1e2-49f1-ac2f-483976fec053`，400 轮）：把所有 `status=todo` 的功能在上游新版上逐项重写并验收，不许停下来问确认。
- 今晚最后状态：`cc2d17625` 已提交 A2 的五控件（Previous/Next/Replace with/Replace Selected/Replace All + 列表 reveal 接线），`cargo check` 通过；因 `text.captions.findPrev` 等 automation id 没注册，刚把 `app.auto.add` 换成 `app.auto.add_response`，release 构建在 `/tmp/build_a2b.log` 跑着（约 11 分钟）。
- 明天开机先做：① 看 `/tmp/build_a2b.log` 是否 Finished，没有就重跑 `CRAFT_FONTS_DIR=/Volumes/T7/AITools/craft-fonts cargo build --release -p filmcraft`；② 重启 9877：`FILMCRAFT_CONTROL_TOKEN=$(cat /tmp/fc_token3.txt) ./target/release/filmcraft --control 9877 --demo`，打开 Text ▸ 字幕页，用 `text.captions.*` 的 id 点验证（别再用估算坐标，上次误点右侧面板）；③ 通了就 `scripts/backlog.py done A2`，接 A3（时间线点字幕块 → `app.ui.caption_reveal`，列表侧已接好，只缺点击侧）、A4、B5–B10、C12–C14、C19–C20，按 conflicts 升序。
- `G1`（拖入时间线片段无法自由移动）四组实测均能拖动，未复现；等等用户给具体轨/条件，代码侧先按「无回归」处理。
