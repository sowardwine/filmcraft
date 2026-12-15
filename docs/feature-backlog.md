# 重写待办清单（置顶的表）

这张表由 `scripts/backlog.py` 生成，数据在 `docs/feature-backlog.json`；不要手改这个 md。

- 置顶：`python3 scripts/backlog.py pin A1 A2`（按你给的顺序排）
- 取消置顶：`unpin A1`；做完：`done A1`；重开：`reopen A1`

## 📌 置顶（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `B7` | 从源面板拖一段范围到时间线 | `ea379e1c1` | 上游 v0.21 的拖拽已整体搬进 craft-libs 的 drag 运行时：`craft::ui::runtime::drag` 每个会话带 `viewport: ViewportId`，`crates/ui-contract/src/runtime/drag.rs:748 cross_window_pointer(ctx, viewport)` 由 `crates/ui-contract/src/runtime/pointer.rs:385` 在读取指针时接管，`crates/ui-panels/src/docking/cross_window.rs:17` 也用它聚焦拖拽中的窗口；FilmCraft 的 `crates/ui-egui/src/drag.rs` 只提供 `DragPayload::Source(SourceDrag)` 和 `DragPreview`，不再自己发布跨窗口指针。也就是说「源面板在独立 OS 窗口里拖一段范围到时间线」由框架承载，应用层无需再搬 `ea379e1c1` 的 DragOrigin/DragLink。

Round 24 判定 **covered**：上游 v0.21 已把跨窗口拖拽收进 `craft::ui::runtime::drag`（每会话带 `viewport`，`crates/ui-contract/src/runtime/drag.rs:748 cross_window_pointer` 由 `crates/ui-contract/src/runtime/pointer.rs:385` 接管，`crates/ui-panels/src/docking/cross_window.rs:17` 用它聚焦拖拽中的窗口），FilmCraft 侧 `crates/ui-egui/src/drag.rs` 只出 `DragPayload::Source(SourceDrag)` 与 `DragPreview`。所以 `ea379e1c1` 的 DragOrigin/DragLink 不用再搬——应用层再搬一遍反而会跟框架的指针接管打架。要真人复核的话：把源面板拖成独立窗口，在里面拖一段范围丢到主窗口时间线上。 |
| `C13` | 新建文字的动效预设 | — | covered（Round 23 判定）：上游 `graphic_text` 效果自带 `text_in` / `text_out` / `anim_ms` / `anim_stagger` 四个动效参数（`sequence.inspect` 上 900012 的 `graphic_text.params` 实测可见），`graphics.newText` 新建文本即带这套预设入口——就是本条要的「新建文字的动效预设」。备份分支里没有独立预设实现，因为这套参数是上游后来加的。 |
| `A3` | 点时间线字幕块 → 字幕列表滚到它 | `93f1a81cd` | 上游已用「点击字幕块=播放头 + caption_at(ph) → List::reveal」实现：实机点第 5 条，播放头到 5329075752000、该条高亮；列表侧 reveal 由 caption_at 驱动。 |
| `A4` | Alt+滚轮统一缩放 | — | craft-libs filmcraft/alt-wheel-zoom (31c860fc0) + G3 (ed5e2e831) 已覆盖 Alt+滚轮统一缩放 |

## C 档 · 偶尔用（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `C15` | 吸管经系统放大镜全屏取样 | `58e6c2e06` | 上游已自带：crates/platform/src/screen_sampler.rs（系统放大镜取样） |
| `C16` | 主题把 craft 表面钉到应用调色板 | `2ea2482c7` | 上游 appearance.rs 已用 craft_theme::builtins() + RootEnv（root_env）重做整套表面解析；实机截图 dock 面板与应用面板同底色，无「灰卡片套盒子」 |
| `C17` | 窗口菜单移到另一显示器 | `6c0d3453c` | 用户 2026-12-08 判定上游/系统已具备，不做（上游 menus.rs 里没有 Move to Display 命令，实现是我们 6c0d3453c 加的；按用户决定不再移植） |
| `C18` | macOS 文件对话框移出 winit 事件处理器 | `31045ed9b` | 新架构已覆盖：对话框走 craft 的 Host::files() + craft-dialogs FilePanels，poll_native_dialog 每帧轮询，不再在 winit 事件处理器里同步调 rfd |

## ✅ 已完成（30）

- ~~`G1` 拖入时间线的片段无法自由移动（用户报，未复现）~~ — 
- ~~`A1` 数字输入框点击自动全选~~ — 
- ~~`A2` 字幕查找上下 + 替换~~ — b2af47c92 799e7d6c3
- ~~`B5` 遮罩框选 box 工具~~ — 3b3773116
- ~~`B6` 字体中文 + 收藏 + 按界面语言候选~~ — adcbe74e3
- ~~`B8` Option 绕过吸附 / 拖完粘住~~ — 76f19b94d
- ~~`B9` 框选能选字幕 + 混合选择一起拖~~ — d1f136cf4
- ~~`B10` 合拢间隙保留字幕 + 拖动磁吸轴线~~ — 0db9a65b3
- ~~`C11` 文本模板：广播数据图形 + 八个模板~~ — 7078cd9dc 0cb1eac4a
- ~~`C12` Type 工具编辑后保留选区~~ — 9f729a6db
- ~~`C14` 每个颜色控件都有吸管~~ — 12cd693c6
- ~~`C19` 控制通道抓 raw RGBA 帧~~ — 85bf98188
- ~~`C20` 拖入文件前先问要不要落到时间线~~ — 95513fc15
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
- ~~`G2` 播放窗口底部缩放条太大，鼠标误点并遮挡时间线点击（用户报）~~ — 
- ~~`G3` Alt+滚轮在时间线任何位置都强制缩放（用户报，与 A4 的「统一缩放」相反）~~ — 
- ~~`G4` 拖动时在目标轨道先显示落点预览，松手才提交（用户：预先显示落点，不要先画过去再回弹）~~ — 
- ~~`G5` 拖动素材时把前面素材一起推挤合拢，不留空隙（ripple 磁吸）~~ — 
- ~~`G6` 吸管集成到每个颜色方框旁边，而不是点开取色器才能用~~ — 
