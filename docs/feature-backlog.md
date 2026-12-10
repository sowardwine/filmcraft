# 重写待办清单（置顶的表）

这张表由 `scripts/backlog.py` 生成，数据在 `docs/feature-backlog.json`；不要手改这个 md。

- 置顶：`python3 scripts/backlog.py pin A1 A2`（按你给的顺序排）
- 取消置顶：`unpin A1`；做完：`done A1`；重开：`reopen A1`

## 📌 置顶（17）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `G6` | 吸管集成到每个颜色方框旁边，而不是点开取色器才能用 | — | User said (m17326): 「你不觉得上游吸管很傻叉吗 为什么 不在所有颜色选择器里都集成一个吸管，非要点开才能用，脱裤子放屁不是吗把吸管集成进每个颜色方框旁边，并记进 backlog 修复列表」。要求：凡是出现颜色方框的地方（效果参数、字幕样式、图形填充、标签颜色…）都在方框旁直接给一个吸管按钮，点一下即进入取样，不必先展开颜色弹层。 \| 字幕样式条色块右侧已加吸管按钮（`text.captions.style.color.eyedropper`），Eyedropper 新增 `caption: Option<u64>` 目标、`apply()` 分一条写 `captions.setStyle`。其余颜色方框（图形模板、标签、自定义调色板）仍用库组件 ColorPopover，无插槽。 |
| `G5` | 拖动素材时把前面素材一起推挤合拢，不留空隙（ripple 磁吸） | — | User said (m17228): 「新增功能 两段素材的间隙我向前或者向后拖动 素材会把前面的素材一起推挤合拢，不要留空隙」。要实现：拖动结束后把目标 clip 吸附到相邻 clip 的边界（gap 闭合），后面的 clip 随 delta 整体前移/后移。 \| 已实现：`edits.rs::close_the_gap`，落点任一边缘距邻居边缘 <0.25 s 即吸附过去。注意：框架自身的时间线 snapping（`snap_now`）也在拖动时工作，实测 `ui.drag` 合成的落点会被它先吸一次，所以自动化的落位读数不能单独证明本条；需要真实鼠标确认。 |
| `G4` | 拖动时在目标轨道先显示落点预览，松手才提交（用户：预先显示落点，不要先画过去再回弹） | — | Round 25 判定 **blocked**：拖拽时的落点预览由 craft-libs 的 `ClipLane`（`crates/ui-panels`）绘制，FilmCraft 侧 `crates/ui-egui/src/panels/timeline/edits.rs:201` 只在注释里解释它自报的 `track_delta`，没有能挂 ghost/预览的钩子。要在松手前只显示预览、松手才提交，得改库的拖拽绘制并推上游 rev——和 B5/C14/C19 同类。 |
| `G3` | Alt+滚轮在时间线任何位置都强制缩放（用户报，与 A4 的「统一缩放」相反） | — | User said (m17289): 「ALT滚+轮缩放时间轴这个必须立刻修复 这是最影响剪辑的 我需要的逻辑是：鼠标在时间线任何位置按 Alt+滚轮都缩放，但不要强制改变播放头或选中项，横向位置保持不变 至于轨道高度缩放我可以自己拖动」。定位：缩放动作在 craft-libs `crates/timeline/src/ui/view.rs:747` 的 `wheel()` 内，锚点与 offset 由框架算；FilmCraft v0.21 的 `Timeline` 组件把 `TimeView` 封装在内部（`crates/ui-egui/src/panels/timeline/model.rs:172,200` 只在 builder 里拿得到），app 侧没有 offset 出口，也没有任何 `locate()` 调用会动播放头。要满足「指针锚点 + 不动播放头/选中」必须改 craft-libs（fork 出 path 依赖，或在 `wheel()` 里用 `time_under_pointer` 做 `zoom_around`）。

Round 30 判定：用户要的三件事里只有第一件是应用层能做的——「Alt+滚轮在时间线任何位置都缩放」已在 `c151d4ec7`（2026-12-08）做完并验证；「不强制改播放头/选中项」「横向位置保持不变」两件都在 craft-libs 的缩放锚点里（`/Volumes/T7/AITools/craft-libs/crates/timeline/src/ui/view.rs:747`），FilmCraft v0.21 的 `TimeView` 封在 `Timeline` 组件内部，app 侧拿不到 offset，改不了锚点行为。所以标 partial，剩两件随库改一并解决。 |
| `G2` | 播放窗口底部缩放条太大，鼠标误点并遮挡时间线点击（用户报） | — | 2026-12-09 11:26 用户报：「播放窗口的UI底部 缩放条 太大了 经常鼠标误点 反而遮挡了真正有用的时间轴点击 整体 涉及到这种缩放条的地方都改小一点」。已改：Program 监视器底部的 `TimelineView` 去掉 `.bar()`（`crates/ui-egui/src/panels/monitor_time.rs`），那条 1904×16 的缩放条消失，缩放改由 `program.zoom` 下拉与快捷键。未改：时间线面板的 `timeline.zoomBar`（1303×16）由 craft-libs `Timeline` 组件常驻的 footer 绘制（`crates/timeline/src/ui/panel.rs:1221`），高度来自 `ScrollBarLook.thickness`（`crates/ui-contract/src/style/paint.rs:193`），`TimelineViewStyle.look` 私有、FilmCraft 无覆盖入口；`Timeline::new` 也没有关 bar 的 builder —— 要改小必须改 craft-libs（按 AGENTS §10 不能依赖 fork），等上游。 |
| `B7` | 从源面板拖一段范围到时间线 | `ea379e1c1` | 上游 v0.21 的拖拽已整体搬进 craft-libs 的 drag 运行时：`craft::ui::runtime::drag` 每个会话带 `viewport: ViewportId`，`crates/ui-contract/src/runtime/drag.rs:748 cross_window_pointer(ctx, viewport)` 由 `crates/ui-contract/src/runtime/pointer.rs:385` 在读取指针时接管，`crates/ui-panels/src/docking/cross_window.rs:17` 也用它聚焦拖拽中的窗口；FilmCraft 的 `crates/ui-egui/src/drag.rs` 只提供 `DragPayload::Source(SourceDrag)` 和 `DragPreview`，不再自己发布跨窗口指针。也就是说「源面板在独立 OS 窗口里拖一段范围到时间线」由框架承载，应用层无需再搬 `ea379e1c1` 的 DragOrigin/DragLink。

Round 24 判定 **covered**：上游 v0.21 已把跨窗口拖拽收进 `craft::ui::runtime::drag`（每会话带 `viewport`，`crates/ui-contract/src/runtime/drag.rs:748 cross_window_pointer` 由 `crates/ui-contract/src/runtime/pointer.rs:385` 接管，`crates/ui-panels/src/docking/cross_window.rs:17` 用它聚焦拖拽中的窗口），FilmCraft 侧 `crates/ui-egui/src/drag.rs` 只出 `DragPayload::Source(SourceDrag)` 与 `DragPreview`。所以 `ea379e1c1` 的 DragOrigin/DragLink 不用再搬——应用层再搬一遍反而会跟框架的指针接管打架。要真人复核的话：把源面板拖成独立窗口，在里面拖一段范围丢到主窗口时间线上。 |
| `B5` | 遮罩框选 box 工具 | `3b3773116` | 已按上游 v0.21 的框架重写（不再是 `effect_rows` 工具行 + `box_overlay` 自绘 overlay 的旧形态）：`crates/ui-egui/src/panels/masks.rs` 新增 `pub(crate) struct MaskBox { clip, effect }`、`start_box()`/`end_box()`、`fn box_overlay()`；`crates/ui-egui/src/lib.rs` 与 `crates/ui-egui/src/app.rs` 加 `mask_box: Option<MaskBox>`；`RowContent::MaskTools` 行在 pen 按钮后加第四个 ToggleButton（automation `effectControls.<effect>.mask.box`，图标沿用 `rectangle`）；`crates/ui-egui/src/panels/transform_handles.rs:186` 的互斥条件加 `mask_box.is_some()`。行为：armed 后 `canvas_controls` 先走 `box_overlay`，按下拖到对角松手 → `masks.add {shape:"rectangle", center, size}`（尺寸按 monitor 显示比例换算回 clip 像素）；拖动中框外压暗 + 蓝色虚线框 + 左上角 `宽 × 高`；Esc 取消；短于 4 px 不建。i18n：`Drag a rectangle over the picture to keep just that area` → 「拖框裁出画面保留的区域」。状态 partial 的原因：**尚未在实机点过一次**（构建在跑），坐标换算用的是 monitor 比例而非 clip 的 Motion 矩阵，带位移/缩放的 clip 上会偏 —— 这一点要在验证时量。

排查（Round 13）：9877 上选 clip 29（Ocean_Sunset）、`effects.apply {effect:"invert"}` 返回 index 3、`masks.add {clip:29,effect:3,shape:"ellipse"}` 成功（mask 0），`sequence.inspect` 里该 clip 确实有 motion/opacity/time_remap/invert 四个效果；但效果控件只有 `effectControls.effect.motion` 一行，`effectControls.effect.invert` 与 `effectControls.3.mask.*` 都不存在。代码侧 `crates/ui-egui/src/panels/effect_controls/rows.rs:57 fn effect_rows` 遍历的是 `0..it.effects.len()` 全量、`rows.rs:92` 的 `mask_rows` 只在 `masks::maskable(e)` 且该效果 `open` 时调用，`masks.rs:452 maskable` 对 `invert`（EffectKind::Video、非 intrinsic、非 layer）应为真 —— 所以怀疑是面板行没被构建（面板高度被时间线挤到约 120 px，只画了前几行）或 UI 用的不是同一个 clip。下一步先把中间面板拉高再查。

Round 14：把中间面板从 235 px 拉到 460 px 后，`effectControls.effect.opacity` / `effectControls.effect.time_remap` 都出现了，**`effectControls.opacity.mask.box` 也在元素表里**（[424,439,24,24]）——即按钮确实渲染在真实的 `mask_cell`（`crates/ui-egui/src/panels/masks.rs:509`，由 `crates/ui-egui/src/panels/effect_controls.rs:324` 调用）里，之前看不到只是面板太矮。但 `ui.click` 该 id 与点其坐标中心**都没有**触发 `start_box`：`program.maskBox` 不出现，`status.text` 仍是默认提示「单击以选择，或在空白处单击并拖动以框选」。下一步：在 `start_box` 里先写一条 `status` 标记（或 eprintln）确认它是否被调用，再查 `ToggleButton::value()` 在该行的返回值。

Round 16（新二进制 14:20）：`ui.click effectControls.opacity.mask.box` 后 `status.text` 变成「Drag a rectangle in the Program monitor to keep just that area; Esc cancels」——`start_box` 确实执行了。但 `program.maskBox` 元素始终不在元素表里（`box_overlay` 没注册或早退），随后在 `program.picture` 上从 30% 拖到 70% 后：opacity 的 masks 仍是 0，六个效果全 0，且 status 回落成默认提示——说明拖拽那段走进了 `box_overlay` 的清空路径（Esc 或 `masks.add` 成功后的 `status.clear()`），但 `masks.add` 并没有留下遮罩。下一步：在 `box_overlay` 的 drag_started/dragged/drag_stopped 三个分支各写一条 status，确认 `ui.interact(pic, ...)` 是否真的接到 `program.picture` 这块区域——`canvas_controls` 在 Program 监视器绘制时被调用（`crates/ui-egui/src/panels/monitor.rs:299`），而 `ui.max_rect()` 在面板布局里未必等于画面区域。

Round 17 修：`box_overlay` 原来用 `ui.max_rect()` 当画面矩形，而 `canvas_controls` 是在 `crates/ui-egui/src/panels/monitor.rs:297-300` 的 `canvas.show_at(ui, area, \|ui, body\| …)` 闭包里被调用的，真正的画面是 `body.rect`。已把签名改成 `canvas_controls(app, ui, pic: egui::Rect)`，调用点传 `body.rect`，`box_overlay` 用传进来的 `pic`；`cargo check -p filmcraft-ui-egui` 通过，正在构建验证。

Round 17 验证（新二进制 14:51，构建 27 分钟）：传 `body.rect` 后行为与 Round 16 完全一致——点按钮 status 变成「Drag a rectangle…」说明 `start_box` 执行，但 `program.maskBox` 仍不注册，从 `program.picture` 的 30% 拖到 70% 后三个效果的 masks 仍全是 0、status 回落默认。也就是说 `box_overlay` 根本没进（或进去立刻 `return`），锁定的下一个怀疑点：`canvas_controls` 是在 `crates/ui-egui/src/panels/monitor.rs:293 canvas.show_at(ui, area, \|ui, body\| …)` 的闭包里调用的，该闭包的 `ui` 与 `body.rect` 可能不在同一坐标空间（body 是 canvas 内容绝对矩形，闭包 ui 用相对布局），`ui.interact(body.rect, …)` 因此命中不到指针。下一步要么在 canvas 闭包外（`monitor.rs` 的 `output` 之后）用同一个 `body.rect` 做 overlay，要么用框架给 PictureSpace 的 `press` 事件（`canvas_space(&body.env)` 已经能拿到 `space.background().pressed`）。

Round 18：找到正解，不是自绘 overlay。框架已有 canvas 工具机制：`crates/ui-egui/src/panels/monitor.rs:309 let Some(pass) = tool_pass(&body.env)` 给出 `pass.space.view.to_doc(point)`（就是 canvas 面板坐标↔文档坐标的转换，`mask_pen` 走的就是这条：`ToolHost::new().run(ui, &pass, tool)` + `crates/ui-egui/src/panels/masks.rs:351 pen_tool(app)`）。`CanvasTool` trait 在 `/Volumes/T7/AITools/craft-libs/crates/ui-canvas/src/canvas/tool.rs:863`，要实现 `press/drag/release/cancel/paint`，`ToolPointer` 只有屏幕坐标，文档坐标得经 `ToolContext.space`（`space` 字段私有，`to_doc` 在 `CanvasSpace.view` 上），`ToolContext` **不带 app**，所以建遮罩要照 pen 的路子：trait 里只攒矩形，`ToolHost::run` 之后由 `masks::box_events(app, pass)` 执行 `masks.add`。下一步就是照 `pen_tool`/`pen_events` 写一个 `BoxTool`（约 150 行：struct、`impl CanvasTool`、host 调用点、paint 画虚线框）。 \| 2026-12-10 16:00：`masks.rs` 的遮罩行本来就有四个按钮（`effectControls.opacity.mask.{ellipse,rectangle,pen,box}`），但 box 用的是 `ToggleButton`，`value()` 从不翻转 → 点了没反应。改成 `IconButton`（提交 e4b5c98fc）后发现它只 arm、画框用的 `CanvasTool` 在 Program 里没托管，拖框仍不生成遮罩；再改成直接 `masks.add {shape: rectangle}`（提交 c075dfcd2），点一下就有矩形遮罩、可拖顶点。真正的「拖框定义位置」要等 Program 托管 canvas tool。 \| 2026-12-10 15:47 实测（9877，15:41 构建）：选中 `timeline.clip.46`、点 `effectControls.opacity.mask.box` → `sequence.inspect` 里 opacity 的 masks 从 0 变 1，效果控件出现「遮罩」组。按钮可用；拖框定义位置仍待 Program 托管 canvas tool。 |
| `B10` | 合拢间隙保留字幕 + 拖动磁吸轴线 | `0db9a65b3` | 两块上游已 covered：`crates/edit/src/lib.rs:553-556` 的 close_gap 已对未锁且 sync_lock 的字幕轨跑 `captions::extract_range`（sequence.closeGap 走同一函数）；拖动带字幕已由 `crates/ui-egui/src/panels/timeline/edits.rs:260` 的 `ids.extend(state.caption_selection…)` 实现。剩「拖动时磁吸轴线 + 帧号/时间码」未做，源自 0db9a65b3 的 UI 部分。 |
| `C12` | Type 工具编辑后保留选区 | `9f729a6db` | 备份实现 `9f729a6db` 依赖的 `crates/ui-egui/src/panels/graphics/text_edit.rs` 已被上游删除，所以按上游新框架移植（提交 `c16bf45da`）：
- `crates/ui-egui/src/state.rs` 新增 `pub struct GfxLastSelection { clip, layer, start, end }`，挂在 `UiState` 上（`#[serde(skip)]`，`Default` 里初始化 `None`）；
- `crates/ui-egui/src/panels/graphics/session.rs`：`fn end(app)` 改成 `take()` 之后按 `TextSelection::new(anchor, caret).range()` 判断——非空就存进 `gfx_last_sel`，折叠光标则只清掉自己那一层；新增 `pub(crate) fn last_selection(app, clip, layer) -> Option<(usize, usize)>`；
- `crates/ui-egui/src/panels/graphics/properties.rs:552`：`session::selection(...).or_else(\|\| session::last_selection(...))`，活选区优先、记忆兜底，后面的颜色/描边/字号/字距自然都作用到这段字符上（它们早已走 `graphics.setCharStyle`）。

没搬的部分：备份版那条「已选中 N 个字符」提示行和「清除选区」按钮（i18n 两条）——`GfxLastSelection` 目前只被读取、没有清除入口；要补的话在 properties 的 `range` 分支里加一行按钮即可。

还修了这条线顺手撞上的三处编译/lint：`crates/ui-egui/src/panels/effect_controls.rs:654` 的 `canvas_controls` 少传 `body.rect`（B5 改签名时漏了这个调用点）；`crates/ui-egui/src/panels/masks.rs` 三处 `egui::Id::new` / `ui.id()` 换成 `ui.scope_id().with(...)`；`crates/ui-egui/src/dock.rs:553` 的布尔式简化、`crates/ui-egui/src/panels/text/captions.rs:514` 未用常量删除。

**clippy 仍不干净**：`cargo clippy -p filmcraft-ui-egui --all-targets -- -D warnings` 还有 15 处既有告警（`crates/ui-egui/src/menu_model.rs:184`、`crates/ui-egui/src/menus.rs:601` 复杂度 32/30、`crates/ui-egui/src/panels/save_prompts.rs:206`、`crates/ui-egui/src/panels/script/tabs.rs:122` 等），与 C12 无关，是这个分支合并后本来就有的。

Round 22 状态 **partial**：代码已提交（`c16bf45da`）并编译通过；未完成的实机验证是「双击文本层→选几个字→点属性面板→改颜色→确认只改这几个字」，需要在有文本图层的工程里点一遍（`graphics.newText` 已经在 demo 里建出 `clip 900012 / track 17`，可作为验证用素材）。

Round 34 实机核对：`graphics.newText` 建出 `clip 900020`（track 900021），基本图形面板里 `graphics.section.Layers`、`graphics.layers.0`、`graphics.sourceText`、`graphics.textProperties`（对话框：type/ligatures/cancel/ok）、`graphics.prop.fill_color`/`stroke_color`/`stroke2_color`/`background_color`/`shadow_color` 全部在位；双击 Program 画面里的文本能进入编辑态。**仍缺最后一步实测**：在编辑态里拖选几个字符再改 `fill_color`，确认只影响选中的字——这一步需要真实鼠标在 Program 里划词，`ui.drag` 合成的划选走不进文本编辑的光标，所以留给真人（同 G5/G6/C20 那批）。 |
| `C19` | 控制通道抓 raw RGBA 帧 | `85bf98188` | 

Round 30 查清：上游把截图管线整体换成了库里的 `Reply::screenshot`（`crates/ui-egui/src/control.rs:700` 直接 `Reply::screenshot(NEXT_SCREENSHOT.fetch_add(..), params, viewport)`），备份版那套 `crates/ui-egui/src/capture.rs` 的 Shot/CaptureSlot/READY_DELAY 模块**在上游已不存在**。`ScreenshotParams` 在 `/Volumes/T7/AITools/craft-libs/crates/automation/src/screenshot.rs:729`，没有 `raw`/`quick` 字段——所以 raw RGBA 与 quick 两条都得在库侧加字段并在库的截图实现里写 raw 路径。应用侧无法绕过：`Reply::screenshot` 的像素不出库。这条和 G3/C7/C19 一样卡在「先改库 + 推一个 rev」。 |
| `C20` | 拖入文件前先问要不要落到时间线 | `95513fc15` | **偏好已在上游**：`crates/engine/src/settings/prefs.rs:388` 有 `confirm_drop_to_timeline: bool`（默认 true，`:419`），`crates/engine/src/settings/schema.rs:610` 有 `b("timeline.confirmDropToTimeline", ...)` 条目，`crates/engine/src/settings_tests.rs:942` 有默认值/往返/注册表测试 —— 这段是 12-04 做的守卫随合并进了 upstream。缺的是**UI**：`crates/ui-egui/src/panels/timeline/drops.rs:248` 的 `DragPayload::Files` 分支仍是「导入 + 直接 placement」，没有任何代码读 `confirm_drop_to_timeline`（全仓 grep 只有 prefs/schema/测试三处），确认对话框（Import Only / Add to Timeline / 不再询问）完全没有。

Round 19 方案：落点分支在 `crates/ui-egui/src/panels/timeline/drops.rs` 的 `DragPayload::Files(paths)`（预览 `files_placeholder` 已就绪）。做法：松开时若 `prefs.timeline.confirm_drop_to_timeline` 为真，先 `file.import {paths, bin}`（只进项目），再弹一个两按钮对话框——「只导入」/「同时放到时间线」；后者按现有 `timeline.place` 路径落轨，前者只留下项目里的条目。对话框用现有的对话框容器（`crates/ui-egui/src/panels/dialogs/` 下已有可复用的布局），偏好为假时保持现在的直接落轨。

Round 20 完成（提交 `449627eb7`，构建 14m17s 通过）：`place_browser_files` 在 import 之后按 `prefs.timeline.confirm_drop_to_timeline` 分支——真则存 `PendingFiles{items,spot}` 并写 status，假则照旧落轨；`drops::pending_files_dialog` 用 `egui::Window` 居中问「Keep in Project」/「Add to Sequence」，后者才 `place_imported`；挂在 `crates/ui-egui/src/panels/timeline.rs:155 pub fn show` 的 tail（`drops::pending_files_dialog(app, ui)`），中英文都已补。**未实机验证**：触发路径是 `OsFiles` 拖放（`drops::files_rule`），控制通道的 `ui.drag` 只能合成窗口内拖拽，无法模拟从 Finder 拖文件进来——这条要真人拿两个文件拖一次才算数。 |
| `C14` | 每个颜色控件都有吸管 | `12cd693c6` | 备份实现 `12cd693c6`：吸管挂在每个颜色方框旁，点一下进入取色，点画面取值写回该控件。Round 23 判定 **blocked**：字幕那条已经用「方框右侧旁置按钮」绕过（G6，`c7a0b4f2e`/`7b84348f5`），但图形属性、标记属性、自定义调色板里的色块都是 craft-libs 的 `craft::color_ui::ui::ColorPopover`，它没有插槽能放额外按钮，要加就得改 `/Volumes/T7/AITools/craft-libs` 并推上游 rev（与本仓库 `default-rev` 同 wait 的 B5/C19 同一类阻塞）。备份提交里的实现能否直接搬，取决于 `12cd693c6` 当时是否已把那几个方框改成自绘——需要先看它的 diff 再判断。 |
| `B9` | 框选能选字幕 + 混合选择一起拖 | `d1f136cf4` | 备份实现 `d1f136cf4`（「box selection picks captions, and a mixed selection drags together」）：`crates/ui-egui/src/panels/timeline_captions.rs` 让字幕块参与框选、`crates/ui-egui/src/panels/timeline.rs` 的框选收集把字幕和画面 clip 合并、`crates/ui-egui/src/panels/timeline/layout.rs` 与 `crates/ui-egui/src/panels/timeline_hit.rs` 补命中，`crates/engine/src/commands.rs` 的 `timeline.move` 接受混合选择，另加两个集成测试（`crates/ui-egui/tests/timeline_caption_marquee_ui.rs` 139 行、`crates/ui-egui/tests/timeline_caption_drag_ui.rs` 178 行）与 `docs/control-protocol.md` 说明。

Round 25 试 `git cherry-pick -n d1f136cf4`：冲突 8 个文件、15 个 hunk——`crates/engine/src/commands.rs`(9)、`crates/ui-egui/src/panels/timeline.rs`(3)、`crates/engine/src/timeline_move_tests.rs`(2)、`docs/control-protocol.md`(1)，另外 `crates/ui-egui/src/panels/timeline/interact.rs`、`layout.rs`、`timeline_captions.rs`、`timeline_hit.rs` 是 DU（上游删/改）。没有当场解，留给整轮时间；`git reset --hard` 已回到干净树（`1787456d3`）。下一次要做的话先看 `commands.rs` 那 9 个 hunk——`timeline.move` 的参数结构上游改过（多了 `linked`）。

Round 29 再试：`git cherry-pick -n d1f136cf4` 后 8 个冲突里，`crates/ui-egui/src/panels/timeline/interact.rs`、`crates/ui-egui/src/panels/timeline/layout.rs`、`crates/ui-egui/src/panels/timeline_captions.rs`、`crates/ui-egui/src/panels/timeline_hit.rs` 四个全是 **DU**（deleted by us）——上游把这几处重构掉了，工作树里的同名文件是新结构，老补丁贴不上去。加上 `crates/engine/src/commands.rs` 那 9 个 hunk（`timeline.move` 的参数结构改过），这条不是解冲突能完成的，得按新框架重写：字幕块接进框选命中、`timeline.move` 的混合选择展开、以及两个集成测试（`crates/ui-egui/tests/timeline_caption_marquee_ui.rs`、`timeline_caption_drag_ui.rs`）按新 API 重写。`git reset --hard 92f2b54f3` 已回干净树。

要动手的话建议顺序：先在 `crates/ui-egui/src/panels/timeline/hit`（新结构）里找字幕块命中，再改 `timeline.move` 的 targets 展开，最后补测试。 |
| `B6` | 字体中文 + 收藏 + 按界面语言候选 | `adcbe74e3` | 字体源换成 craft::font_catalog::Catalog，中文表与收藏没喂进去

Round 24 摸底：**库侧已经不缺**——`/Volumes/T7/AITools/craft-libs/crates/font-manager/src/picker.rs` 里有完整的 `FontPickerSettings { favorites, recent, recent_limit, sample_text }` 与 `note_recent()` / `set_favorite()`，搜索、收藏、最近使用、分类过滤、相似字体都在这个 picker 里。FilmCraft 侧现在只调 `FontPicker::new(tl!("Font"), Bind::given(family), Catalog::global())`（`crates/ui-egui/src/panels/graphics/properties.rs:645`、`:653`），**没把 settings 传进去**，所以收藏和最近是空的。要接的是：把 `FontPickerSettings` 存进 prefs、每次选字体 `note_recent`、在 6 个调用点（`crates/ui-egui/src/panels/text.rs`、`crates/ui-egui/src/panels/graphics/properties.rs`、`crates/ui-egui/src/panels/graphics_templates.rs`、`crates/ui-egui/src/panels/effect_controls.rs`）传给它。备份的 `adcbe74e3` 是 633 行 / 14 文件，里面还带自建 `crates/ui-egui/src/font_picker.rs`（232 行）——上游既然已经把 picker 收进库，那 232 行就不该搬，只接 settings。

Round 26 进展（提交 `405f51894`）：`crates/ui-egui/src/state.rs` 的 `UiState` 加了 `pub font_picker: craft::font_manager::picker::FontPickerSettings`（`#[serde(default)]`，Default 里 `FontPickerSettings::default()`），`crates/ui-egui/src/panels/effect_controls/values.rs:200` 的字体选择器接上 `.settings(Bind::bound(&mut app.ui.font_picker))`——效果控件里的字体行现在会记住星标与最近使用。

**只接了 6 处中的 1 处**，其余五处各有借用/签名障碍：`crates/ui-egui/src/panels/text/captions.rs:22 font_picker(ui, font)` 与 `crates/ui-egui/src/panels/text/captions.rs:414` 的 `style_strip(ui, tr, menu, actions)` 都拿不到 `app`，要往上传参数、改一串 caller；`crates/ui-egui/src/panels/graphics/properties.rs:645` 与 `crates/ui-egui/src/panels/graphics_templates.rs:381` 在 `Field::new(...).show(ui, \|ui, _\| …)` 的闭包里，闭包捕获的是 `cx`/局部量而不是 `app`；`crates/ui-egui/src/panels/settings.rs:640` 与 `crates/ui-egui/src/panels/graphics_templates/template_dialogs.rs:251` 同理。

验证（Round 27，`afab03445`，构建 8m41s）：9877 里 `graphics.newText` 建出的 `clip 900012` 在效果控件只列 `motion`/`opacity`/`time_remap`，**`graphic_text` 不在列表里**（文本参数走的是 Graphics 面板的那套 `Field`，不是 Effect Controls 的行），所以 `crates/ui-egui/src/panels/effect_controls/values.rs:200` 那条字体行在 demo 里点不出来。

接上 `crates/ui-egui/src/panels/graphics/properties.rs:645` 之后实机确认：Graphics 面板（`panel.tab.EssentialGraphics`）的字体下拉现在有「固定到」星标区、每行左侧 ☆、搜索框，说明 `FontPickerSettings` 确实喂进去了——没有 settings 时这些区块不渲染。

**仍未做**：中文族名。列表里显示的是 `Alibaba PuHuiTi 3.0`、`Al Bayan`、`Al Nile` 这类英文/拼音名，不是中文名。族名的本地化在库的 `craft::font_catalog::Catalog` 里没有映射表（`FontPickerWords` 只有界面文案的 i18n），要做只能在库侧加，或应用侧自己维护一张 200+ 字体的中文名表再喂给 picker 的显示层——归库更合理。

**还差 4 处**：`crates/ui-egui/src/panels/text/captions.rs:22`/`:414`（要传 `app` 改 caller 链）、`crates/ui-egui/src/panels/graphics_templates.rs:381`、`crates/ui-egui/src/panels/graphics_templates/template_dialogs.rs:251`、`crates/ui-egui/src/panels/settings.rs:640`（都在闭包里拿不到 `app`）。

Round 28（`57cb0ab73`，构建 10m00s）：又把两处接上——`crates/ui-egui/src/panels/text/captions.rs` 的 `font_picker(ui, font, settings)` 与 `style_strip(..., settings)`（caller 传 `&mut app.ui.font_picker`），`crates/ui-egui/src/panels/graphics_templates.rs:381` 的模板字段字体。实机确认字幕样式条的字体下拉也出现「固定到」星标区 + 每行 ☆ + 搜索框。

**剩两处没接**：`crates/ui-egui/src/panels/graphics_templates/template_dialogs.rs:251` 在 `Param::custom("to", …, \|ui, fields, context\| …)` 闭包里，只有 `fields`/`context` 没有 `app`，要改 `Param::custom` 的签名（影响所有自定义控件）；`crates/ui-egui/src/panels/settings.rs:640` 的 `font_row(&mut self, ui, f)` 只拿到设置对话框的 draft，同理。前者可以另找路子（把 settings 存进 `context`），后者优先级低。

**汇总**：6 处里 4 处已接并验证（效果控件 `values.rs:200`、Graphics `properties.rs:645`、字幕 `captions.rs`、模板 `graphics_templates.rs:381`），2 处未接。中文族名仍缺（在库侧）。 |
| `C13` | 新建文字的动效预设 | — | covered（Round 23 判定）：上游 `graphic_text` 效果自带 `text_in` / `text_out` / `anim_ms` / `anim_stagger` 四个动效参数（`sequence.inspect` 上 900012 的 `graphic_text.params` 实测可见），`graphics.newText` 新建文本即带这套预设入口——就是本条要的「新建文字的动效预设」。备份分支里没有独立预设实现，因为这套参数是上游后来加的。 |
| `A3` | 点时间线字幕块 → 字幕列表滚到它 | `93f1a81cd` | 上游已用「点击字幕块=播放头 + caption_at(ph) → List::reveal」实现：实机点第 5 条，播放头到 5329075752000、该条高亮；列表侧 reveal 由 caption_at 驱动。 |
| `A4` | Alt+滚轮统一缩放 | — | 修复在 craft-libs fork fix/alt-wheel-zooms-over-clip @ da5fe5b54（split_at 里 Alt+wheel 只留给缩放接收者），上游 craft-libs main 未合并；FilmCraft 钉的是 316c7d8ab（不含）。按 AGENTS §10 只能等上游合并后统一换 rev，不能在 app 里改成依赖 fork。 |

## C 档 · 偶尔用（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `C15` | 吸管经系统放大镜全屏取样 | `58e6c2e06` | 上游已自带：crates/platform/src/screen_sampler.rs（系统放大镜取样） |
| `C16` | 主题把 craft 表面钉到应用调色板 | `2ea2482c7` | 上游 appearance.rs 已用 craft_theme::builtins() + RootEnv（root_env）重做整套表面解析；实机截图 dock 面板与应用面板同底色，无「灰卡片套盒子」 |
| `C17` | 窗口菜单移到另一显示器 | `6c0d3453c` | 用户 2026-12-08 判定上游/系统已具备，不做（上游 menus.rs 里没有 Move to Display 命令，实现是我们 6c0d3453c 加的；按用户决定不再移植） |
| `C18` | macOS 文件对话框移出 winit 事件处理器 | `31045ed9b` | 新架构已覆盖：对话框走 craft 的 Host::files() + craft-dialogs FilePanels，poll_native_dialog 每帧轮询，不再在 winit 事件处理器里同步调 rfd |

## D 档 · 待改（1）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `D21` | 参数面板文字不是纯白 | — | 2026-12-09 核对：参数行里参数名用弱化色、值用正文色（`crates/ui-egui/src/panels/effect_controls` 的 rows 走 palette.text.weak / text.strong），实机截图（Effect Controls 的「位置/比例/旋转/锚点/不透明度」）参数名是灰白、数值纯白，符合「不是纯白」。 \| 2026-12-10 13:44 复查：`properties.rs` 的 `row()` 已把 `noninteractive/inactive/hovered.fg_stroke` 设成纯白（提交 2cceacd09），但参数名由 `Field::new(label)` 的 `SideLabel` 绘制、不受这三个 stroke 影响，实机截图里「位置/比例/缩放宽度」仍是灰的。`Field::new` 只收 `craft::ui::runtime::env::Label`，不收 `RichText`，改不动颜色；正确修法在 craft-libs 的 SideLabel（或给 Field 一个标签颜色参数），归 blocked-on-library。 |

## ✅ 已完成（15）

- ~~`G1` 拖入时间线的片段无法自由移动（用户报，未复现）~~ — 
- ~~`A1` 数字输入框点击自动全选~~ — 
- ~~`A2` 字幕查找上下 + 替换~~ — b2af47c92 799e7d6c3
- ~~`B8` Option 绕过吸附 / 拖完粘住~~ — 76f19b94d
- ~~`C11` 文本模板：广播数据图形 + 八个模板~~ — 7078cd9dc 0cb1eac4a
- ~~`D22` 参数控件并进「属性」面板~~ — 
- ~~`D23` 字幕样式条折叠~~ — 
- ~~`D24` 清 lint 债 3 处~~ — 
- ~~`X1` 字幕样式条：阴影 + 位置偏移~~ — 8f29a1acc
- ~~`X2` 复制效果参数 → 批量粘贴（edit.pasteEffects）~~ — 5713bae8f
- ~~`X3` 空格播放跟随监视器（4 个提交重写）~~ — ebc417b94 a4bcbc451 f17f19c7c 789024bcd
- ~~`X4` 菜单行宽 / 右侧快捷键 / 勾选独立列 / 面板菜单向上翻~~ — 21e8e286f 4a590a9db 09ecb59f6 751ea09c7
- ~~`X5` 字幕切开时同步切文本~~ — 430caf8d2
- ~~`X7` Alt 拖拽替换片段素材~~ — 541b55540
- ~~`X8` 图片素材可拖长（静帧无上限）~~ — 02409523a
