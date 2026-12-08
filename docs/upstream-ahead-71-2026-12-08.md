# 领先上游的 71 个提交 × 合并版现状（2026-12-08 17:12 盘点）

判定口径：`符号命中` = 该提交新增的命令 id / 函数名 / 文案在合并版代码里还能找到的比例（自动脚本）。
**这个口径只能当线索，不能当结论**：`adcbe74e3 feat(fonts): Chinese family names, favourites, recents…` 符号命中 92%，但功能实测（中文不显示、收藏不回显）是坏的 —— 代码在、没接通。
所以下表 `❓` 的项目必须按功能实测判定，不能照符号判。

| 提交 | 主题 | 符号命中 | 当前状态 |
|---|---|---|---|
| `541b55540` | timeline: Alt-drag a Project item onto a clip to replace its med | 100% | ✅ 今天重写（Alt 拖拽替换） |
| `789024bcd` | transport: Space follows the monitor in view, not the focused pa | 75% | ✅ 今天修（空格跟随监视器） |
| `f17f19c7c` | transport: Space carries the picture to the monitor it plays | 100% | ✅ 今天修 |
| `a4bcbc451` | transport: Space auditions a Project pick and stops the other pl | 83% | ✅ 今天修 |
| `ebc417b94` | transport: Space auditions the item picked in the Project panel | 75% | ✅ 今天修 |
| `430caf8d2` | captions: cut the text when a caption is split | 100% | ✅ 今天重写（字幕切开文本） |
| `a1e6c8815` | import: pass the dedupe flag along the Media Browser's plain-fil | 100% | ✅ 今天重写 |
| `979fb5f6a` | import: show the file the project already has instead of adding  | 90% | ✅ 今天重写（导入去重） |
| `09ecb59f6` | menus: paint a row's check and label swatch in their own column | — | ✅ 今天重写（勾选/色块独立列） |
| `751ea09c7` | menus: open a panel's menu in the window, and upwards when it wo | 100% | ✅ 今天重写（面板菜单向上翻） |
| `4a590a9db` | menus: a moderate level width, and a column of their own for che | 73% | ✅ 今天重写 |
| `8db03c57b` | timeline: say when a drop skipped the question because it is tur | — | ✅ 今天重写（拖入跳问的提示） |
| `799e7d6c3` | captions: step to the next and previous match from the find bar | 100% | ❓ 待实测（查找上下） |
| `21e8e286f` | menus: rows fill the level and put their shortcuts on the right  | 90% | ✅ 今天重写（菜单行宽/右侧快捷键） |
| `2ea2482c7` | theme: pin the craft suite's surfaces to the app's palette | 33% | ❓ 待实测 |
| `2dbcb284a` | tests: follow the v0.21 dock, close and click behaviour | 100% | ❓ 待实测 |
| `2291d01ab` | Merge upstream v0.21.0 (431d5df1) into our fork line | 92% | ❓ 待实测 |
| `d941d4611` | history: one drag of a parameter is one undo step, however the p | 100% | ❓ 待实测 |
| `95513fc15` | timeline: ask before a dropped file lands on the Timeline | 25% | ❓ 待实测 |
| `022308ec9` | timeline: captions move over each other, and ride along with any | 94% | ❓ 待实测 |
| `9027aaaff` | graphics: a character range can cast its own shadow | 97% | ❓ 待实测 |
| `b2af47c92` | captions: find and replace across a caption track | 89% | ❓ 待实测（查找替换） |
| `d66004bfd` | Merge upstream main (craft-libs phase 2) into our fork line | 99% | ❓ 待实测 |
| `0db9a65b3` | timeline: keep captions with a closed gap, and show a magnet axi | 64% | ❓ 待实测 |
| `3034c54a1` | graphics: drop the eight text templates added yesterday | — | ❓ 待实测 |
| `7078cd9dc` | graphics: rework the text templates into broadcast data graphics | 47% | ❓ 待实测 |
| `47abe5548` | text: fall back to a system face for Chinese in a Latin family | 100% | ❓ 待实测 |
| `0cb1eac4a` | graphics: eight more text templates for the template browser | 44% | ❓ 待实测 |
| `fb7c21524` | graphics: soften the text entrance so it does not strobe | 100% | ❓ 待实测 |
| `a8ce4c625` | graphics: text layers animate their characters in and out | 85% | ❓ 待实测 |
| `9f729a6db` | graphics: keep a Type-tool selection after the edit so colours c | 82% | ❓ 待实测 |
| `de914cbc6` | keyframes: a Bézier ease curve window with presets that overshoo | 89% | ❓ 待实测（关键帧缓入缓出预设） |
| `58e6c2e06` | ui: the eyedropper samples the whole screen through the system m | 0% | ❓ 待实测（取色器全屏取样） |
| `12cd693c6` | ui: an eyedropper on every colour control, not just effect param | 85% | ❓ 待实测 |
| `6c0d3453c` | window: move the window to the other display from the Window men | 50% | ❓ 待实测 |
| `43b57d2af` | timeline: Space plays the monitor that is on screen | 33% | ❓ 待实测 |
| `53230728b` | tests: a real double-click leaves Space on the Source monitor | 57% | ❓ 待实测 |
| `3b1ef52dc` | mpeg2v: spell the restart check so clippy 1.95 accepts it | — | ❓ 待实测 |
| `58211d29d` | Merge upstream v0.20.1 (cedf0c9b) into our fork line | — | ❓ 待实测 |
| `074b23bb1` | timeline: a marquee selection trims as one group | 100% | ❓ 待实测 |
| `f98f55805` | Merge upstream v0.19.0 (d1af238b) into our fork line | — | ❓ 待实测 |
| `0b6e480ad` | Merge upstream main (8db5334c) into our fork line | 75% | ❓ 待实测 |
| `a81e3ec66` | Merge upstream v0.18.0 into our fork line | 100% | ❓ 待实测 |
| `015d5b3ea` | Release 0.18.0 | — | ❓ 待实测 |
| `87ec5aa60` | Merge main into release | — | ❓ 待实测 |
| `8d7386d3c` | Merge main into release | — | ❓ 待实测 |
| `2fe0d0460` | Release 0.17.1 | — | ❓ 待实测 |
| `0ed297d39` | Release 0.17.1 | 83% | ❓ 待实测 |
| `f2f8c84dd` | Revert the release environment on the workflow call | — | ❓ 待实测 |
| `8ff950fd7` | Run the signed release from the release environment | — | ❓ 待实测 |
| `0ae9c58b5` | Release 0.17.1 | — | ❓ 待实测 |
| `9c926fa92` | Merge upstream main (codec fuzz fixes) into our fork line | 100% | ❓ 待实测 |
| `adcbe74e3` | feat(fonts): Chinese family names, favourites, recents and a sea | 92% | ❌ 实测坏（字体中文/收藏/候选） |
| `d62ae89de` | engine: keep the last 100 actions in the recovery journal | 95% | ❓ 待实测 |
| `adc4c97da` | codecs: read PNG-coded video in MOV with its alpha channel (#402 | 100% | ❓ 待实测 |
| `3d223db60` | Merge tag 'v0.17.0' | — | ❓ 待实测 |
| `3b3773116` | feat(masks): box tool draws a rectangle mask in one drag | 73% | ❓ 待实测（遮罩框选） |
| `4fe35fdf6` | chore: apply rustfmt 1.9 to two files left unformatted on 0.16 | 100% | ❓ 待实测 |
| `0c7895aca` | test: align caption reference renderer and timeline.move reply w | 100% | ❓ 待实测 |
| `532f0835e` | Merge upstream v0.16.0 into our 0.15 line, keeping our timeline/ | 76% | ❓ 待实测 |
| `cf865ade2` | fix(timeline): keep upstream's grouped-selection semantics in ti | — | ❓ 待实测 |
| `590de8f8a` | chore: adopt clippy 1.95 lints on upstream code | — | ❓ 待实测 |
| `6f1d37e1c` | feat(timeline): an edge dragged over its neighbour overwrites it | 100% | ❓ 待实测 |
| `d1f136cf4` | feat(timeline): box selection picks captions, and a mixed select | 86% | ❓ 待实测 |
| `7b49e7d53` | feat(timeline): Select Forward and Select Backward from the play | 100% | ❓ 待实测 |
| `ea379e1c1` | feat(source): drag a range from a source panel window onto the t | 42% | ❓ 待实测 |
| `76f19b94d` | fix(timeline): Option bypasses and sticky release for clip drag  | 70% | ❓ 待实测 |
| `93f1a81cd` | feat(captions): scroll the caption list to the block clicked in  | 87% | ❓ 待实测（列表滚动到点击块） |
| `85bf98188` | feat(control): capture frames as raw RGBA for recordings | 0% | ❓ 待实测 |
| `56e9585c6` | feat(captions): weight, offsets, stroke, shadow, and live style  | 81% | ⚠️ 部分（今天补回阴影/位置，其余待核） |
| `31045ed9b` | fix: open native file dialogs outside winit's event handler on m | — | ❓ 待实测 |
