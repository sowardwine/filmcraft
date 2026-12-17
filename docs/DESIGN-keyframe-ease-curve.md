# 关键帧非线性缓动曲线与预设（重写设计稿）

- **参考历史提交**：`de914cbc6`（`keyframes: a Bézier ease curve window with presets that overshoot`，位于分支 `backup/pre-merge-2026-12-08`）
- **目标**：在当前 `craft-ui` + `craft-timeline` 新架构下重新设计并实现关键帧 Bézier 缓动曲线编辑器与 14 种非线性动画预设（含过冲/回弹），做到符合上游编码规范、可干净拆 PR。

---

## 1. 数据模型（`crates/project/src/keyframe.rs`）

在 `Keyframe` 上新增两个可选控制点字段（完全向后兼容旧工程）：

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub out_curve: Option<[f64; 2]>, // 出段控制点 [x1, y1]，x ∈ [0, 1]，y ∈ [-2, 3]
#[serde(default, skip_serializing_if = "Option::is_none")]
pub in_curve: Option<[f64; 2]>,  // 入段控制点 [x2, y2]，x ∈ [0, 1]，y ∈ [-2, 3]
```

- **求值优先级**：`ease(a, b, u)` 优先读取 `a.out_curve` / `b.in_curve`；未设置时无缝回退到原有 `interp` + `out_influence` / `in_influence`，保证旧项目数值 100% 不变。
- **过冲支持**：`y` 允许超出 `[0, 1]`（限制在 `[-2.0, 3.0]`），用于表达预备动作（Anticipate）和回弹过冲（Back Out）。

---

## 2. 内置 14 种非线性预设（`EASE_PRESETS`）

采用标准 CSS `cubic-bezier(x1, y1, x2, y2)` 四元组：

| ID | 名称 | 中文参考 | `[x1, y1, x2, y2]` |
|---|---|---|---|
| `linear` | Linear | 线性 | `[0.0, 0.0, 1.0, 1.0]` |
| `ease` | Ease | 缓动 | `[0.25, 0.1, 0.25, 1.0]` |
| `easeIn` | Ease In | 缓入 | `[0.42, 0.0, 1.0, 1.0]` |
| `easeOut` | Ease Out | 缓出 | `[0.0, 0.0, 0.58, 1.0]` |
| `easeInOut` | Ease In-Out | 缓入缓出 | `[0.42, 0.0, 0.58, 1.0]` |
| `smooth` | Smooth | 平滑 | `[0.32, 0.72, 0.16, 1.0]` |
| `smoothIn` | Smooth In | 平滑进入 | `[0.16, 1.0, 0.3, 1.0]` |
| `longTail` | Long Tail | 长尾衰减 | `[0.22, 1.0, 0.36, 1.0]` |
| `cubicInOut` | Cubic In-Out | 三次缓入缓出 | `[0.65, 0.0, 0.35, 1.0]` |
| `quintOut` | Quint Out | 五次强缓出 | `[0.23, 1.0, 0.32, 1.0]` |
| `expoOut` | Expo Out | 指数急刹 | `[0.19, 1.0, 0.22, 1.0]` |
| `backIn` | Anticipate | 预备回拉 | `[0.36, -0.4, 0.66, 1.0]` |
| `backOut` | Back Out | 过冲回弹 | `[0.34, 1.56, 0.64, 1.0]` |
| `step` | Snap | 阶跃吸附 | `[0.7, 0.0, 0.84, 0.0]` |

---

## 3. 引擎命令与持久化（`crates/engine`）

- **命令**：`effects.setKeyframeCurve`
  - 参数：`{"clip": id, "effect": str|index, "param": str, "mask"?: n, "from": mediaTicks, "to": mediaTicks, "out"?: [x,y]|null, "in"?: [x,y]|null, "preset"?: str, "merge"?: bool, "begin"?: bool}`
  - 语义：`preset` 同时填充两端控制柄；`null` 清除该侧曲线回退到 `interp`；缺省保留该侧；拖拽控制柄时用 `begin: true` + `merge: true` 合并为单步 Undo。
  - **新设计增强点**：支持对选中的多个连续关键帧段批量应用同一预设（一次执行、一步 Undo）。
- **预设导入导出**（`prfpset.rs`）：保存与恢复 `out_curve` / `in_curve`。
- **文档**：同步补充到 `docs/control-protocol.md`。

---

## 4. 新架构 UI 重写规范（`crates/ui-egui`）

与旧实现（手写 `egui::Window` / `egui::Button`）不同，重写时严格遵守当前上游审稿标准：

1. **标准弹窗与控件**：
   - 使用 `craft::ui::dialog::Dialog`（或标准浮动面板）承载曲线编辑器，不再使用 raw `egui::Window`。
   - 预设按钮、重置按钮、数值输入框全部使用 `craft-ui` 原生控件（`Button` / `NumberField` / `Stack`），并配置完整的 `automation_key` 与 `zh-cn.tsv` 翻译。
2. **颜色走主题 token**：
   - 曲线画布底色、网格线、0..1 安全框、过冲区、曲线轨迹、控制柄颜色全部取自 `cx.tokens.color`（如 `surface.sunken`、`line.border`、`accent.solid`、`overlay.handle_fill`），禁止硬编码 RGB。
3. **触发入口**：
   - Effect Controls 关键帧右键菜单：`Keyframe ▸ Ease Curve...`（关键帧 ▸ 缓动曲线…）
   - 关键帧菱形双击打开当前段的曲线编辑器（注意不与值曲线空白处双击插关键帧冲突）
   - 预设网格带实时迷你曲线缩略图，单击立即预览并写入（单步 Undo）。
4. **交互细节**：
   - 画布预留上下过冲区（显示 `y ∈ [0, 1]` 虚线框与 `y < 0` / `y > 1` 过冲空间）；
   - 拖拽两个控制柄实时更新曲线与画面，同时显示对应 `cubic-bezier(x1, y1, x2, y2)` 只读/可编辑数值；
   - 双击控制柄或点击「重置为线性」恢复默认。

---

## 5. 测试与验收计划

- **Project 单测**：`out_curve`/`in_curve` 覆盖 `interp`、`backOut` 过冲 > 100%、旧工程反序列化兼容。
- **Engine 单测**（`keyframe_curve_tests.rs`）：设置/清除/预设/批量/拖拽 `merge` 单步 Undo/非法参数拒绝。
- **Render 单测**：验证过冲曲线在 VFX 渲染求值中生效。
- **UI 集成测试**（`keyframes_ui.rs`）：打开窗口 → 点选 `backOut` 预设 → 校验关键帧句柄写入与撤销恢复。
