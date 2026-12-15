# 合并上游评估（2026-12-15）

结论：**不能直接 `git merge upstream/main`**——23 个文件真冲突、83 个文件两边都改；直接合会覆盖我们领先的 200+ 提交（2026-12-08 已经丢过 28 个）。
必须先分批合：先合「上游改、我们没改」的 569 个文件，再逐块解 23 个冲突，最后跑构建 + BUGS 回归。

## 数量

| 类别 | 文件数 | 处理 |
|---|---|---|
| 上游改、我们没改（纯上游新增/改动） | 569 | 可直接合，零冲突 |
| 两边都改（含真冲突） | 83 | 逐块看，禁止 `git checkout --theirs` |
| 其中 `git merge-tree` 报真正冲突 | 23 | 手工解 |
| 我们改、上游没改（我们独有） | 50 | 永远保留 |

## 23 个真冲突文件

```
Cargo.lock
crates/engine/src/autosave.rs
crates/engine/src/autosave_tests.rs
crates/engine/src/captions/tests.rs
crates/engine/src/clip_ops_tests.rs
crates/engine/src/commands.rs
crates/engine/src/file_tests.rs
crates/engine/src/graphics/tests.rs
crates/engine/src/history_tests.rs
crates/engine/src/lib.rs
crates/engine/src/media_browser.rs
crates/engine/src/media_browser_tests.rs
crates/engine/src/media_pool.rs
crates/text/src/fonts.rs
crates/ui-egui/src/appearance.rs
crates/ui-egui/src/panels/masks.rs
crates/ui-egui/src/panels/project_views.rs
crates/ui-egui/src/panels/timeline/model.rs
crates/ui-egui/src/source_playback.rs
crates/ui-egui/tests/it/main.rs
docs/codec-parity.md
docs/gaps.md
docs/ui-parity.md
```

## 83 个两边都改的文件

```
AGENTS.md
Cargo.lock
Cargo.toml
crates/captions/src/burn.rs
crates/codecs/Cargo.toml
crates/codecs/src/lib.rs
crates/codecs/src/mp4.rs
crates/codecs/tests/it/main.rs
crates/edit/src/lib.rs
crates/edit/src/tests.rs
crates/engine/src/autosave.rs
crates/engine/src/autosave_tests.rs
crates/engine/src/captions.rs
crates/engine/src/captions/tests.rs
crates/engine/src/clip_ops.rs
crates/engine/src/clip_ops/replace.rs
crates/engine/src/clip_ops_tests.rs
crates/engine/src/commands.rs
crates/engine/src/file_tests.rs
crates/engine/src/graphic_templates.rs
crates/engine/src/graphic_templates/tests.rs
crates/engine/src/graphics.rs
crates/engine/src/graphics/tests.rs
crates/engine/src/history_tests.rs
crates/engine/src/lib.rs
crates/engine/src/media_browser.rs
crates/engine/src/media_browser_tests.rs
crates/engine/src/media_pool.rs
crates/engine/src/sequence_extras.rs
crates/engine/src/settings/prefs.rs
crates/engine/src/settings/schema.rs
crates/engine/src/settings_tests.rs
crates/engine/src/trim_tests.rs
crates/interchange/src/timeline_model.rs
crates/platform/Cargo.toml
crates/platform/src/lib.rs
crates/project/src/graphic.rs
crates/project/src/keyframe.rs
crates/project/src/lib.rs
crates/render/src/graphic_clip.rs
crates/render/src/tests.rs
crates/render/src/vfx/tests.rs
crates/text/src/fonts.rs
crates/text/src/render.rs
crates/ui-egui/src/app.rs
crates/ui-egui/src/app/files.rs
crates/ui-egui/src/app/frame.rs
crates/ui-egui/src/app/playback.rs
crates/ui-egui/src/appearance.rs
crates/ui-egui/src/control_holds.rs
crates/ui-egui/src/dock.rs
crates/ui-egui/src/i18n/zh-cn.tsv
crates/ui-egui/src/lib.rs
crates/ui-egui/src/menus.rs
crates/ui-egui/src/panels/effect_controls.rs
crates/ui-egui/src/panels/effect_controls/properties.rs
crates/ui-egui/src/panels/effect_controls/values.rs
crates/ui-egui/src/panels/export_mode/preview.rs
crates/ui-egui/src/panels/export_mode/settings.rs
crates/ui-egui/src/panels/masks.rs
crates/ui-egui/src/panels/monitor.rs
crates/ui-egui/src/panels/monitor_time.rs
crates/ui-egui/src/panels/project.rs
crates/ui-egui/src/panels/project_views.rs
crates/ui-egui/src/panels/script/toolbar.rs
crates/ui-egui/src/panels/timeline.rs
crates/ui-egui/src/panels/timeline/drops.rs
crates/ui-egui/src/panels/timeline/edits.rs
crates/ui-egui/src/panels/timeline/menus.rs
crates/ui-egui/src/panels/timeline/model.rs
crates/ui-egui/src/panels/transform_handles.rs
crates/ui-egui/src/source_playback.rs
crates/ui-egui/src/state.rs
crates/ui-egui/tests/it/main.rs
crates/ui-egui/tests/it/masks_ui.rs
docs/captions.md
docs/codec-parity.md
docs/control-protocol.md
docs/gaps.md
docs/graphics.md
docs/keyboard.md
docs/project-files.md
docs/ui-parity.md
```

## 50 个我们必须保留的文件（上游没动过）

```
crates/codecs/README.md
crates/codecs/src/png_mov.rs
crates/codecs/tests/it/png_mov_oracle.rs
crates/edit/src/captions.rs
crates/engine/src/clip_ops/edit_menu.rs
crates/engine/src/gap_selection_tests.rs
crates/engine/src/history_file.rs
crates/engine/src/keyframe_curve_tests.rs
crates/engine/src/prfpset.rs
crates/engine/src/project_clipboard_tests.rs
crates/engine/src/raw_settings.rs
crates/engine/src/select_range_tests.rs
crates/engine/src/timeline_move_tests.rs
crates/engine/src/trim_overwrite_tests.rs
crates/platform/src/screen_sampler.rs
crates/project/src/caption.rs
crates/project/src/graphic_design.rs
crates/render/src/graphic_clip/tests.rs
crates/render/src/offline.rs
crates/text/src/lib.rs
crates/text/src/name_zh.rs
crates/text/tests/picker_families.rs
crates/ui-egui/src/dock_ui.rs
crates/ui-egui/src/font_picker.rs
crates/ui-egui/src/keyframe_curve.rs
crates/ui-egui/src/legacy_dropdown.rs
crates/ui-egui/src/panels/essential_sound.rs
crates/ui-egui/src/panels/eyedropper.rs
crates/ui-egui/src/panels/graphics/properties.rs
crates/ui-egui/src/panels/graphics/session.rs
crates/ui-egui/src/panels/graphics_templates.rs
crates/ui-egui/src/panels/text/captions.rs
crates/ui-egui/src/widgets/eyedropper.rs
crates/ui-egui/tests/it/alt_replace_ui.rs
crates/ui-egui/tests/it/caption_razor_ui.rs
crates/ui-egui/tests/it/captions_replace_ui.rs
crates/ui-egui/tests/it/menu_layout_ui.rs
crates/ui-egui/tests/it/project_clipboard_ui.rs
crates/ui-egui/tests/timeline_trim_overwrite_ui.rs
docs/BUGS-2026-12-11.md
docs/HANDOFF-2026-12-10.md
docs/feature-backlog.html
docs/feature-backlog.json
docs/feature-backlog.md
docs/merge-2026-12-08.md
docs/merge-upstream-plan-2026-12-08.md
docs/rewrite-log.md
docs/rewrite-our-features-2026-12-08.md
docs/upstream-ahead-71-2026-12-08.md
scripts/backlog.py
```
