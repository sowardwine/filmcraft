# 我们独有功能的现状与重写清单（2026-12-08）

基线：`feature/project-batch-ops`（合并上游 v0.21 后的 `c35437087`）。
对照：`541b55540`（合并前我们自己的工作线）。

判定方法：对 54 个含代码的独有提交，逐条取「该提交新增的代码行」（长度 > 12，`.rs`），
在合并后的同一个文件里查找是否仍存在；命中率 < 60% 记为丢失。**这是测得的数字，不是估计。**

结论：**31 / 54 个提交丢失**（命中率 0%–58%）。其余 23 个完整保留。

## 已确认丢失（按用户优先级排序）

### P0 — 用户已点名

| 提交 | 功能 | 存活率 | 旧位置 | 新框架落点 |
|---|---|---|---|---|
| `56e9585c6` | 字幕字重/偏移/描边/**阴影**/实时样式拖动 | 58% | `panels/text.rs` `style_strip` | `panels/text/captions.rs` `style_strip`（需按新组件重写） |
| `93f1a81cd` | 点时间线字幕块→字幕列表滚动到它 | 1% | `panels/timeline_captions.rs` | `panels/text/captions.rs` 的 `List::reveal` |
| `3b3773116` | 遮罩框选工具（拖动出一个矩形遮罩） | 12% | `panels/masks.rs` `box_overlay` | 同文件（`mask_box`/`MaskBoxDraft` 全丢） |
| `b2af47c92`·`799e7d6c3` | 字幕查找/替换 + 上一个/下一个 | 见下 | `panels/timeline_captions.rs` | `panels/text/captions.rs` 的搜索栏（现只有过滤，无上一个/下一个、无替换） |

### P1 — 时间线与播放

| 提交 | 功能 | 存活率 |
|---|---|---|
| `76f19b94d` | Option 绕过吸附 / 拖动结束粘住 | 0% |
| `ea379e1c1` | 从源面板拖一段范围到时间线 | 0% |
| `0db9a65b3` | 合拢间隙保留字幕 + 拖动时磁吸轴线 | 44% |
| `95513fc15` | 拖入文件前先问要不要落到时间线 | 16% |
| `789024bcd` | 空格跟随画面所在监视器 | 12% |
| `43b57d2af` | 空格播放当前在屏监视器 | 8% |
| `a4bcbc451` | 空格试听 Project 素材并停下另一条 | 5% |
| `ebc417b94` | 空格在 Project 面板试听 | 4% |
| `f17f19c7c` | 空格把画面带到它播放的监视器 | 0% |
| `53230728b` | 双击后空格仍在源监视器（测试） | 14% |
| `2dbcb284a` | 跟随 v0.21 的 dock/close/click 行为（测试） | 8% |

### P2 — 菜单、图形、UI 基础设施

| 提交 | 功能 | 存活率 |
|---|---|---|
| `09ecb59f6` | 菜单勾选框与色块单独成列 | 0% |
| `21e8e286f` | 菜单行吃满宽度、快捷键靠右 | 12% |
| `4a590a9db` | 菜单适度宽度 + 勾选列 | 29% |
| `751ea09c7` | 面板菜单开在窗口内、放不下时向上开 | 28% |
| `7078cd9dc` | 文本模板重做为广播数据图形 | 6% |
| `0cb1eac4a` | 再添八个文本模板 | 10% |
| `9f729a6db` | Type 工具编辑后保留选区 | 17% |
| `12cd693c6` | 每个颜色控件都有吸管 | 18% |
| `58e6c2e06` | 吸管经系统放大镜取全屏 | 58% |
| `2ea2482c7` | 主题：把 craft 套件表面钉到应用调色板 | 0% |
| `6c0d3453c` | 窗口菜单里把窗口移到另一显示器 | 0% |
| `31045ed9b` | macOS 文件对话框移出 winit 事件处理器 | 0% |
| `85bf98188` | 控制通道抓取 raw RGBA 帧 | 0% |
| `d1f136cf4` | 框选能选中字幕、混合选择一起拖 | 28% |
| `8db03c57b` | 拖入因设置关闭而跳过询问时给提示 | 0% |
| `3b1ef52dc` | mpeg2v clippy 改写（上游已另有写法） | 0%（无关紧要） |

## 合并遗留的 lint 债（2026-12-08 16:45 实测）

`cargo clippy -p filmcraft-engine --all-targets -- -D warnings` 在合并分支上就有三处失败，与本轮改动无关：
- `crates/engine/src/commands.rs:1966` 认知复杂度 32/30
- `crates/engine/src/raw_settings.rs:138` `if` 可折叠进外层 `match`
- `crates/engine/src/raw_settings.rs:184` 布尔表达式可简化
这三条要在 `cargo xtask ci` 放行前清掉。

## 亟待解决（用户 2026-12-08 16:31 点名）

1. **参数面板文字不是纯白**：新版本的数字输入框/参数标签用的是次级灰（`Ink::Muted` 一类），在深色面板上看着发灰、不干净。要求参数文字用纯白（`#FFFFFF` 或主题里等同 `text.primary` 的 ink），只有提示/单位这类辅助信息才允许降级。
2. **点击数字输入框不自动全选**：点进去光标落在字符串里，直接敲数字会拼在原值后面（如 `54.0` 变 `54.03`），提交后不生效或得到荒谬值。正确行为：进入编辑即全选原值，首次键入替换。
7. **新建文字（Text）没有动效预设**（2026-12-08 16:51 用户报）：新建文字后只剩基础参数，原来那套入场/出场动效预设（motion presets）没了。
8. **字体收藏失效**（2026-12-08 16:51 用户报）：收藏的字体在字体选择器里不再置顶/不回显。
9. **字体列表没有中文**（2026-12-08 16:51 用户报）：字体选择器只列西文，系统里的中文字体（思源黑体、PingFang、翩翩体等）不出现。
10. **不按系统界面语言给候选**（2026-12-08 16:51 用户报）：界面是中文时，字体候选应优先中文可用的字体（按 locale 排序/过滤），现在没有这个逻辑。

**根因（2026-12-08 16:55 查证）**：字体整块换了来源。旧版文字面板用 `filmcraft_text::families()`（我们自己的枚举，含系统中文与收藏），合并后全部改成 `craft::font_catalog::Catalog::global()` + `craft::font_manager::picker::FontPicker`（`panels/text/captions.rs:21`、`panels/graphics/properties.rs:644`、`graphics_templates.rs:381`）。`Catalog::global()` 只按 `FontEnv::from_process()` 与字体服务扫描，我们原来的中文表与收藏存储没有喂进去，所以中文不出现、收藏不回显、也没有按界面语言排序的候选。修复方向：把 `filmcraft_text` 的字体表注册进 Catalog（或让 FontPicker 多一个来源清单），再补 locale 排序与收藏持久化。
另外「动效预设」两版代码里都没有独立的文字动效预设（`git grep motionPreset/textPreset` 在 `backup/pre-merge-2026-12-08` 与当前 HEAD 都为空）；新版文字面板里的 preset 是**字幕样式预设**（`captions.rs` 出现 30 次），不是入场/出场动画。这一条需要用户指明是哪个面板的哪套预设，再决定是补功能还是修入口。
11. **时间轴缩放统一到 Alt+滚轮，禁止再按「指针下有没有 clip」分流**（2026-12-08 16:52 用户令）：Alt+滚轮在时间轴任何位置都只做缩放，不要因为指针压在片段上就改成上下滚动或别的动作；判定只看「指针在时间轴面板内 + Alt 按下」，不看下面有没有 clip。
12. **图片素材拖到时间线后无法拖长**（2026-12-08 16:52 用户报）：静帧 clip 只有默认时长，拖右边缘不再延伸。
    - 已修 `02409523a`：根因是 `crates/ui-egui/src/panels/timeline/model.rs` 的 `media_span` 对所有素材都用 `item.duration()`，静帧因此拿到 5 s 的有限 `ClipInfo.source`，trim 到此为止；改用引擎的 `media_duration()`（Still/Synthetic 返回 None = 无上限）。
    - 验收（9877 实机）：`/tmp/still_test.png` 放上 V2 起 5.005 s，拖右边缘 → 5.964 s → 再拖 → **15.265 s**，越过默认 5 s 继续延伸。
    已查：引擎层没有卡住它 —— `crates/engine/src/lib.rs:1557 media_duration()` 对 `MediaKind::Still` 与 `Synthetic` 返回 `None`（无上限），导入时按 `still` 默认时长落在时间线（`crates/engine/src/clip_ops/file.rs:81-82`）；`ui-egui` 里已没有自己的 trim 限幅（旧的 `panels/timeline/interact.rs` 在合并中消失），所以限制在新 craft 时间轴组件里。
    待查：组件是否用 `item.info.duration`（静帧的默认 5 s）当 trim 上限，而不是问 `media_duration` 要 `None` 的语义。
3. **建议把这些参数控件并进「属性」面板**，而不是平铺在字幕面板底部——同一个对象的参数集中在一处，面板本身只留列表与操作。

## 进度

- [x] **P0-a 字幕样式条：阴影 + 位置微调控件**（2026-12-08 15:15）
  - `crates/ui-egui/src/panels/text/captions.rs` 新增 `shadow_controls`（开关/阴影 X/Y/柔化/颜色）、`offset_controls`（X/Y 偏移 %）、`group`（折叠组）。
  - 默认只露一行（字体/字重/字号/颜色/背景/对齐/锚点）；描边、阴影、位置偏移各自折叠。
  - 验收证据：9877 实机新实例，demo 工程建字幕轨 `900011`、字幕 `900012`；`text.captions.style.{shadow,shadowX,shadowY,shadowSoftness,shadowColor,offsetX,offsetY}` 全部出现在元素表；帧 `1462052592000` 上红阴影 A/B 的像素差 bbox `(755,900,1173,993)` —— 阴影确实渲染（此前"无阴影"是拿 time=0 的空帧在比）。
- [x] **P0-a 补充：折叠面板** —— *未做，已回退*（2026-12-08 16:30）
  - 试了两版（`craft::ui::controls::disclosure::Disclosure`、`egui::selectable_label` 自管状态），都在 9877 上复现同一条：一旦把描边/阴影/偏移包进可折叠组，**整个样式条一个控件都不染**（`text.captions.style.*` 从 22 个变 0 个），日志无 panic，`catch_unwind` 吞了 UI pass。
  - 结论：折叠本身能写，但要先弄清新组件在 `Stack::footer` + `Bar` 里的失败模式；单独作为一项排，不再和控件恢复混在一个改动里。
  - 当前样式条仍是一行平铺（字体/字重/字号/色/背景/描边/阴影/偏移/对齐/锚点），已提交 `8f29a1acc`。
- [x] **P1-a 复制效果参数 → 批量粘贴（按轨道类型过滤）**（2026-12-08 16:40）
  - 上游本来就有 `edit.pasteAttributes`（Edit 菜单、右键菜单、`Cmd+Alt+V`），实测已能多选批量、且按目标轨道类型取源（视频 clip 拿视频源、音频 clip 拿音频源，视频效果不会落到纯音频 clip）。
  - 缺的是「只贴效果、不弹对话框」这个动作，所以新增 `edit.pasteEffects`（**Paste Effects / 粘贴效果**）：复制源的**效果栈与参数值**，Motion / Opacity / Time Remapping / 音量等属性一律不动，一次贴到所有选中 clip。
  - 注册进 Edit 菜单与剪辑右键菜单（紧跟 Paste Attributes），`attr_sel` 复用 `{"effects":true, 其余 false}` 的既有语义，轨道类型过滤走 `paste_attributes` 原有的 `TrackKind` 分派。
  - 测试：`clip_ops_tests::paste_effects_takes_the_stack_and_skips_sound_clips`（blurriness 12 过去、Motion rotation 留 0、音频 clip 完全不变）、菜单顺序断言同步更新。
- [ ] **P0-b 字幕查找上下 + 替换**
- [ ] **P0-c 遮罩框选（box 工具）**
- [ ] **P0-d 字幕列表滚动到点击块**
- [ ] P1 时间线与播放（11 项）
- [ ] P2 菜单/图形/基础设施（16 项）



每一批：**改完 → `cargo build --release -p filmcraft` → 9876 实机截图 → 提交 → 报告**。

- **P0-a 字幕样式条**（`text/captions.rs`）：字号、X/Y 偏移、填充色、背景块、对齐、锚点、描边宽度/颜色、阴影开关/距离/角度/柔化；automation id 沿用 `text.captions.style.*`。
- **P0-b 字幕查找上下 + 替换**（`text/captions.rs` 搜索栏）：上一个/下一个命中、替换当前/全部，命中计数。
- **P0-c 遮罩框选**（`panels/masks.rs`）：作用区加第四个工具 `box`，`MaskBoxDraft` + `box_overlay` 拖动建矩形遮罩。
- **P0-d 字幕列表滚动到点击块**：时间线点字幕块 → 列表 reveal。

## 不能做的事

- 不许再整体采用上游文件版本来「解决冲突」。
- 不许把「功能在旧 commit 里」当成「功能还在」。
- 每次合并后，必须重跑本文件的存活率脚本，并把结果贴给用户。
