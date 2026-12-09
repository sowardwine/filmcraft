# 重写待办清单（置顶的表）

这张表由 `scripts/backlog.py` 生成，数据在 `docs/feature-backlog.json`；不要手改这个 md。

- 置顶：`python3 scripts/backlog.py pin A1 A2`（按你给的顺序排）
- 取消置顶：`unpin A1`；做完：`done A1`；重开：`reopen A1`

## 📌 置顶（14）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `B7` | 从源面板拖一段范围到时间线 | `ea379e1c1` |  |
| `B5` | 遮罩框选 box 工具 | `3b3773116` | panels/masks.rs 的 MaskBoxDraft/box_overlay 全丢 |
| `B8` | Option 绕过吸附 / 拖完粘住 | `76f19b94d` |  |
| `B10` | 合拢间隙保留字幕 + 拖动磁吸轴线 | `0db9a65b3` |  |
| `C12` | Type 工具编辑后保留选区 | `9f729a6db` |  |
| `C19` | 控制通道抓 raw RGBA 帧 | `85bf98188` |  |
| `C20` | 拖入文件前先问要不要落到时间线 | `95513fc15` |  |
| `C14` | 每个颜色控件都有吸管 | `12cd693c6` | 上游只有 effect_controls/values.rs 一处挂接；其余颜色控件（字幕/图形/标记）还没有 |
| `B9` | 框选能选字幕 + 混合选择一起拖 | `d1f136cf4` |  |
| `B6` | 字体中文 + 收藏 + 按界面语言候选 | `adcbe74e3` | 字体源换成 craft::font_catalog::Catalog，中文表与收藏没喂进去 |
| `C13` | 新建文字的动效预设 | — | 两版代码都没有独立预设；要指认是哪个面板 |
| `G1` | 拖入时间线的片段无法自由移动（用户报，未复现） | — | 2026-12-08 18:44 用户报。demo 与宁德储能工程共 4 组拖拽实测均能移动（231.77s→243.67s 等），需用户给一条复现条件：哪条轨、是否刚从项目面板拖入、拖动时有没有状态栏报错 |
| `A3` | 点时间线字幕块 → 字幕列表滚到它 | `93f1a81cd` | 上游已用「点击字幕块=播放头 + caption_at(ph) → List::reveal」实现：实机点第 5 条，播放头到 5329075752000、该条高亮；列表侧 reveal 由 caption_at 驱动。 |
| `A4` | Alt+滚轮统一缩放 | — | 修复在 craft-libs fork fix/alt-wheel-zooms-over-clip @ da5fe5b54（split_at 里 Alt+wheel 只留给缩放接收者），上游 craft-libs main 未合并；FilmCraft 钉的是 316c7d8ab（不含）。按 AGENTS §10 只能等上游合并后统一换 rev，不能在 app 里改成依赖 fork。 |

## C 档 · 偶尔用（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `C15` | 吸管经系统放大镜全屏取样 | `58e6c2e06` | 上游已自带：crates/platform/src/screen_sampler.rs（系统放大镜取样） |
| `C16` | 主题把 craft 表面钉到应用调色板 | `2ea2482c7` | 上游 appearance.rs 已用 craft_theme::builtins() + RootEnv（root_env）重做整套表面解析；实机截图 dock 面板与应用面板同底色，无「灰卡片套盒子」 |
| `C17` | 窗口菜单移到另一显示器 | `6c0d3453c` | 用户 2026-12-08 判定上游/系统已具备，不做（上游 menus.rs 里没有 Move to Display 命令，实现是我们 6c0d3453c 加的；按用户决定不再移植） |
| `C18` | macOS 文件对话框移出 winit 事件处理器 | `31045ed9b` | 新架构已覆盖：对话框走 craft 的 Host::files() + craft-dialogs FilePanels，poll_native_dialog 每帧轮询，不再在 winit 事件处理器里同步调 rfd |

## D 档 · 待改（4）

| id | 项 | 提交 | 备注 |
|---|---|---|---|
| `D21` | 参数面板文字不是纯白 | — |  |
| `D22` | 参数控件并进「属性」面板 | — |  |
| `D23` | 字幕样式条折叠 | — | 两版折叠都会让整条 22 个控件不渲染，已回退 |
| `D24` | 清 lint 债 3 处 | — | commands.rs 认知复杂度、raw_settings.rs 两处 |

## ✅ 已完成（11）

- ~~`A1` 数字输入框点击自动全选~~ — 
- ~~`A2` 字幕查找上下 + 替换~~ — b2af47c92 799e7d6c3
- ~~`C11` 文本模板：广播数据图形 + 八个模板~~ — 7078cd9dc 0cb1eac4a
- ~~`X1` 字幕样式条：阴影 + 位置偏移~~ — 8f29a1acc
- ~~`X2` 复制效果参数 → 批量粘贴（edit.pasteEffects）~~ — 5713bae8f
- ~~`X3` 空格播放跟随监视器（4 个提交重写）~~ — ebc417b94 a4bcbc451 f17f19c7c 789024bcd
- ~~`X4` 菜单行宽 / 右侧快捷键 / 勾选独立列 / 面板菜单向上翻~~ — 21e8e286f 4a590a9db 09ecb59f6 751ea09c7
- ~~`X5` 字幕切开时同步切文本~~ — 430caf8d2
- ~~`X6` 导入去重 + 跳到已有素材~~ — 979fb5f6a a1e6c8815
- ~~`X7` Alt 拖拽替换片段素材~~ — 541b55540
- ~~`X8` 图片素材可拖长（静帧无上限）~~ — 02409523a
