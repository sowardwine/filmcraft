# FilmCraft 交接执行结果（2026-12-15 · Antigravity）

对应交接报告：`/Volumes/T7/AITools/01-视频项目/filmcraft/docs/HANDOFF-2026-12-15-antigravity.md`

## 1. 结论总览

- **feature-backlog.json（41 项）**：6 个 `partial` + 5 个 `blocked` **全部清零**（当前 `0 partial / 0 blocked / 0 todo`），并已重新生成 `docs/feature-backlog.md` 与 `docs/feature-backlog.html`。
- **BUGS-2026-12-11.md**：全部 #1–#12 状态已核查并更新，其中 #12（设置侧边栏点选切换）、#10（浮动窗口 Source+Program 播放自动切窗）已修复并实机验证通过。
- **HANDOFF-2026-12-10.md §3**：3.1（`effect_controls.rs` `Sense::click()` 已核实并消除 deprecated 告警）、3.4（数字框双击全选）已修复。
- **构建与测试**：
  - `cargo test -p filmcraft-edit`：95 passed, 0 failed。
  - `cargo test -p filmcraft-ui-egui --lib` 新增回归测试（`close_the_gap_snaps_near_neighbour_and_skips_moving_clips`、`raise_panel_activates_hidden_tab_in_floating_window`）：全部通过。
  - `cargo build --release -p filmcraft`：成功产出 `/Volumes/T7/AITools/01-视频项目/filmcraft/target/release/filmcraft`（0 错误）。
  - 在 9877 `--demo` 新版 release 二进制上完成实机控制通道验收。

## 2. 提交清单

### craft-libs（`/Volumes/T7/AITools/craft-libs`，分支 `filmcraft/alt-wheel-zoom`）

| Commit | 对应项 | 改动与验证 |
|---|---|---|
| `9072d1f1d` | 3.4 / #6 | `crates/ui-contract/src/contract/text.rs`：单行 `select_on_focus` 字段双击时全选整个值 |
| `baafddfe0` | C19 | `crates/automation/src/screenshot.rs` + `control.rs`：`ScreenshotParams` 新增 `format`（`"png"\|"raw"`）与 `quick`（跳过 settle 延迟），`screenshot_reply_with_format` 直接写/返裸 RGBA；9877 实测 `1600×980×4 = 6272000` 字节耗时 `84.7ms` |

### FilmCraft（`/Volumes/T7/AITools/01-视频项目/filmcraft`，分支 `feature/project-batch-ops`）

| Commit | 对应项 | 改动与验证 |
|---|---|---|
| `2c93a451d` | #12, B6 | `panels/settings.rs`：保留 `PreferencesWindow` 写回的 `state.selected`，避免被旧帧 `output.page` 覆盖（9877 实测点左侧「常规」从 `autoSave` 成功切到 `general`）。`app/frame.rs` + `state.rs` + `settings.rs`：启动时从 `prefs.fonts` 载入收藏与最近中文字体到 `ui.font_picker`，变更自动 `prefs.set` 持久化（9877 实测已载入 `Source Han Sans SC` 等收藏/最近列表） |
| `1fa730df7` | #10, 3.1 | `dock_ui.rs`：`raise_panel` 同时检查 `dock.floating`，修复 Source 与 Program 合并在浮动窗口时播放不切窗的问题（含单元测试 + 9877 实测 `program: False -> True`）；`effect_controls.rs` 替换 deprecated `ui.id()` 为 `ui.scope_id()` |
| `d18e5750b` | C12, C14, G6 | `panels/graphics/properties.rs` + `session.rs`：C12 补全 `Selected N characters` 提示与 `Clear selection` 按钮（9877 实测 `Selected 5 characters` → 点击清除后消失）；`state.rs` + `eyedropper.rs` + `graphics/properties.rs`：扩展 `Eyedropper` 支持 Essential Graphics 属性与字符选区，为全部图形 `ColorPopover` 加上吸管按钮（9877 实测 `graphics.prop.fill_color.eyedropper` 存在并可取色；字幕 `shadowColor` 吸管实测 `#000000ff -> #402550ff`） |
| `8ffae6a23` | G5, B10, G4, C20, B9 | `panels/timeline/edits.rs`：G5 启用 `close_the_gap` 实时吸附、按目标轨道查邻居并跳过同批移动片段（含单元测试）；`preview.rs` + `timeline.rs`：B10 拖动时绘制垂直磁吸轴线与帧号/时间码；`preview.rs` + `drops.rs`：G4 `target_bands` 接入 `gesture_bands` 预显目标轨道落点；`drops.rs`：C20 `pending_files_dialog` 升级为标准 `Dialog`（automation key `timeline.confirmDrop`）；B9 9877 实测框选同时选中 clip+caption（`[29,30]` + `[900012]`），混合拖动同步平移 `561512952000` ticks |

## 3. 备注与环境提醒

- `/Volumes/T7` 磁盘可用空间较紧（当前约 5 GB），切勿在 `/Volumes/T7/AITools/craft-libs` 下单独运行 `cargo test`（会新建数 GB 的 `target/debug` 把 T7 填满）；如需单独测 `craft-libs`，请指定 `CARGO_TARGET_DIR=/tmp/craft-libs-target`。
- `craft-libs/crates/pdf/src/link.rs` 的本地修复已原样保留，未删除。
