# 重写待办清单（置顶的表）

这张表由 `scripts/backlog.py` 生成，数据在 `docs/feature-backlog.json`；不要手改这个 md。

- 置顶：`python3 scripts/backlog.py pin A1 A2`（按你给的顺序排）
- 取消置顶：`unpin A1`；做完：`done A1`；重开：`reopen A1`

## 📌 置顶（17）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `G5` | 拖动素材时把前面素材一起推挤合拢，不留空隙（ripple 磁吸） | — | User said (m17228): 「新增功能 两段素材的间隙我向前或者向后拖动 素材会把前面的素材一起推挤合拢，不要留空隙」。要实现：拖动结束后把目标 clip 吸附到相邻 clip 的边界（gap 闭合），后面的 clip 随 delta 整体前移/后移。 |
| `G4` | 拖动时在目标轨道先显示落点预览，松手才提交（用户：预先显示落点，不要先画过去再回弹） | — | User said (m17228): 「优化显示：我要拖动的位置 预先显示出来 也就是拖动时在目标轨道上先显示落点预览，松手才提交」。框架已经画 preview，但提交走 `crates/ui-egui/src/panels/timeline/edits.rs` 的 `ClipEdit::Move`；`track_delta == 0 && delta == 0` 时直接 return，于是预览画到新行、松手回弹——这就是 G1 的回弹现象。修法：Commit 时用 `EditEvent::Commit.after.y` 自己按轨道几何反推目标轨，不依赖框架的 `track_delta`。 |
| `G3` | Alt+滚轮在时间线任何位置都强制缩放（用户报，与 A4 的「统一缩放」相反） | — | 2026-12-09 11:54 用户报：「bug：ALT缩放时间线 逻辑强制执行 不管鼠标在时间线什么位置 只要我按住了嗯嗯 alt + 滚轮 that is fuking wanna scale my timeline」。当前实现：craft-libs `crates/timeline/src/ui/view.rs:747` 的 `wheel()` 里 `(wheel.zooms \|\| wheel.mods.alt) && wheel.scroll.y != 0` 就缩放，指针在时间线视图内（含 clip、轨道区、标尺）都会命中；FilmCraft 侧只在 `crates/ui-egui/src/panels/timeline.rs:180` 选 `WheelScroll::Time\|Tracks`，没有按区域区分 Alt 行为。A4（12-04）当时要求的是「各处都能缩放」，与本次诉求相反 —— 需要按区域收敛：候选一：Alt+滚轮只在时间标尺/时间轴条上缩放，轨道区改纵向滚动；候选二：轨道区 Alt+滚轮改做「轨道高度」，缩放留给标尺；候选三：保持现状并把 Cmd+滚轮设为唯一的缩放入口。 |
| `G2` | 播放窗口底部缩放条太大，鼠标误点并遮挡时间线点击（用户报） | — | 2026-12-09 11:26 用户报：「播放窗口的UI底部 缩放条 太大了 经常鼠标误点 反而遮挡了真正有用的时间轴点击 整体 涉及到这种缩放条的地方都改小一点」。已改：Program 监视器底部的 `TimelineView` 去掉 `.bar()`（`crates/ui-egui/src/panels/monitor_time.rs`），那条 1904×16 的缩放条消失，缩放改由 `program.zoom` 下拉与快捷键。未改：时间线面板的 `timeline.zoomBar`（1303×16）由 craft-libs `Timeline` 组件常驻的 footer 绘制（`crates/timeline/src/ui/panel.rs:1221`），高度来自 `ScrollBarLook.thickness`（`crates/ui-contract/src/style/paint.rs:193`），`TimelineViewStyle.look` 私有、FilmCraft 无覆盖入口；`Timeline::new` 也没有关 bar 的 builder —— 要改小必须改 craft-libs（按 AGENTS §10 不能依赖 fork），等上游。 |
| `B7` | 从源面板拖一段范围到时间线 | `ea379e1c1` |  |
| `B5` | 遮罩框选 box 工具 | `3b3773116` | panels/masks.rs 的 MaskBoxDraft/box_overlay 全丢 |
| `B10` | 合拢间隙保留字幕 + 拖动磁吸轴线 | `0db9a65b3` | 两块上游已 covered：`crates/edit/src/lib.rs:553-556` 的 close_gap 已对未锁且 sync_lock 的字幕轨跑 `captions::extract_range`（sequence.closeGap 走同一函数）；拖动带字幕已由 `crates/ui-egui/src/panels/timeline/edits.rs:260` 的 `ids.extend(state.caption_selection…)` 实现。剩「拖动时磁吸轴线 + 帧号/时间码」未做，源自 0db9a65b3 的 UI 部分。 |
| `C12` | Type 工具编辑后保留选区 | `9f729a6db` |  |
| `C19` | 控制通道抓 raw RGBA 帧 | `85bf98188` |  |
| `C20` | 拖入文件前先问要不要落到时间线 | `95513fc15` |  |
| `C14` | 每个颜色控件都有吸管 | `12cd693c6` | 上游只有 effect_controls/values.rs 一处挂接；其余颜色控件（字幕/图形/标记）还没有 |
| `B9` | 框选能选字幕 + 混合选择一起拖 | `d1f136cf4` |  |
| `B6` | 字体中文 + 收藏 + 按界面语言候选 | `adcbe74e3` | 字体源换成 craft::font_catalog::Catalog，中文表与收藏没喂进去 |
| `C13` | 新建文字的动效预设 | — | 两版代码都没有独立预设；要指认是哪个面板 |
| `G1` | 拖入时间线的片段无法自由移动（用户报，未复现） | — | 2026-12-08 18:44 用户报；2026-12-09 11:52 补条件「拖入某条轨道的素材 无法移动到另一条轨道 移动会强制回弹到原来位置」。2026-12-09 12:00 复现（9877 demo）：引擎没问题（手调 `timeline.move {"moves":[{"clip":29,"track":16,"time":0}]}` 成功，track 15→16）；**UI 拖拽有问题**：从 V2 行把 `timeline.clip.29` 拖到 V1 行，松开后 clip 的 rect 停在 V1 行（y=750），但 `sequence.inspect` 里它仍在 track 16 —— 视觉与数据分离，等于没提交/被回弹。首次一次跨轨拖动（15→16）成功过，之后连续多次都不再提交。待查：`crates/ui-egui/src/panels/timeline/edits.rs:206` 的 `clip()` 是否拿到 `EditEvent::Commit`、`moves.is_empty()` 是否提前 return；框架 `resolve_move`（craft-libs `crates/timeline/src/ui/stack.rs:1510`）用 rows 的 `kind_index` 算 track_delta，而 `preview.rs:53 shift_track` 用 `seq.video_tracks` 的索引，两边顺序可能相反。 |
| `A3` | 点时间线字幕块 → 字幕列表滚到它 | `93f1a81cd` | 上游已用「点击字幕块=播放头 + caption_at(ph) → List::reveal」实现：实机点第 5 条，播放头到 5329075752000、该条高亮；列表侧 reveal 由 caption_at 驱动。 |
| `A4` | Alt+滚轮统一缩放 | — | 修复在 craft-libs fork fix/alt-wheel-zooms-over-clip @ da5fe5b54（split_at 里 Alt+wheel 只留给缩放接收者），上游 craft-libs main 未合并；FilmCraft 钉的是 316c7d8ab（不含）。按 AGENTS §10 只能等上游合并后统一换 rev，不能在 app 里改成依赖 fork。 |

## C 档 · 偶尔用（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `C15` | 吸管经系统放大镜全屏取样 | `58e6c2e06` | 上游已自带：crates/platform/src/screen_sampler.rs（系统放大镜取样） |
| `C16` | 主题把 craft 表面钉到应用调色板 | `2ea2482c7` | 上游 appearance.rs 已用 craft_theme::builtins() + RootEnv（root_env）重做整套表面解析；实机截图 dock 面板与应用面板同底色，无「灰卡片套盒子」 |
| `C17` | 窗口菜单移到另一显示器 | `6c0d3453c` | 用户 2026-12-08 判定上游/系统已具备，不做（上游 menus.rs 里没有 Move to Display 命令，实现是我们 6c0d3453c 加的；按用户决定不再移植） |
| `C18` | macOS 文件对话框移出 winit 事件处理器 | `31045ed9b` | 新架构已覆盖：对话框走 craft 的 Host::files() + craft-dialogs FilePanels，poll_native_dialog 每帧轮询，不再在 winit 事件处理器里同步调 rfd |

## ✅ 已完成（16）

- ~~`A1` 数字输入框点击自动全选~~ — 
- ~~`A2` 字幕查找上下 + 替换~~ — b2af47c92 799e7d6c3
- ~~`B8` Option 绕过吸附 / 拖完粘住~~ — 76f19b94d
- ~~`C11` 文本模板：广播数据图形 + 八个模板~~ — 7078cd9dc 0cb1eac4a
- ~~`D21` 参数面板文字不是纯白~~ — 
- ~~`D22` 参数控件并进「属性」面板~~ — 
- ~~`D23` 字幕样式条折叠~~ — 
- ~~`D24` 清 lint 债 3 处~~ — 
- ~~`X1` 字幕样式条：阴影 + 位置偏移~~ — 8f29a1acc
- ~~`X2` 复制效果参数 → 批量粘贴（edit.pasteEffects）~~ — 5713bae8f
- ~~`X3` 空格播放跟随监视器（4 个提交重写）~~ — ebc417b94 a4bcbc451 f17f19c7c 789024bcd
- ~~`X4` 菜单行宽 / 右侧快捷键 / 勾选独立列 / 面板菜单向上翻~~ — 21e8e286f 4a590a9db 09ecb59f6 751ea09c7
- ~~`X5` 字幕切开时同步切文本~~ — 430caf8d2
- ~~`X6` 导入去重 + 跳到已有素材~~ — 979fb5f6a a1e6c8815
- ~~`X7` Alt 拖拽替换片段素材~~ — 541b55540
- ~~`X8` 图片素材可拖长（静帧无上限）~~ — 02409523a
