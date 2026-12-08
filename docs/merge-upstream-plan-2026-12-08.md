# 明天：合并 upstream（2026-12-08）

## 现状（2026-12-07 18:08 收工）
- 本地 main 领先 74 个提交，落后 upstream/main 218 个提交。
- 工作树干净，最新提交 `541b55540`（Alt 拖拽替换 clip 媒体）。
- release 二进制 `target/release/filmcraft` 17:52 构建，工程已用它在跑。
- fcproj schema 未变（本地上游都是），工程不需要迁移。

## 合并要点
1. `git switch -c merge/upstream-2026-12-08` 再从 `main` 开分支，别直接在 main 上合。
2. `git fetch upstream && git merge upstream/main`；冲突最可能集中在 `crates/ui-egui`（上游改了 132 个文件）。
3. 本地这 74 个提交里，冲突风险最高的是同样动过 ui-egui 的：
   - 菜单布局（行高/勾选栏/宽度上限、上下文菜单、`menus.rs`）
   - 时间线拖放（`timeline/interact.rs` 的 `drop_targets`、Alt 替换预览 `timeline.dropPreview.replace`）
   - 面板 ≡ 菜单（`panels.rs` 的 `panel_menu_area`、`menu_levels_stay_within_a_moderate_width`）
   - 源/节目监视器焦点（`source_playback.rs`、`dock_ui.rs` 的 monitor 判据）
4. 合完按顺序验证：`cargo fmt --all` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo test -p filmcraft-ui-egui --test it`（当前 887 通过）→ `cargo test -p filmcraft-engine`（当前 1009 通过）→ release 构建 → 从工程目录启动实机验收。

## 明天还要单独修的一个 upstream bug（今天已定位）
- 现象：工程里存相对路径的素材（`素材/…`、`../../Download/…`）在打开时**没有按 .fcproj 目录展开**，退回按**进程 cwd** 解析；从 `/tmp` 或 Finder（cwd=/）启动就整条时间线脱机，日志报 `… is not opened: the path is not valid`（`NotFollowed::NoDocumentFolder`）。
- 相关代码：`crates/engine/src/commands.rs::open_project` → `install_project` → `crate::doc_path::absolutize(proj, Some(path))` → `crates/engine/src/doc_path.rs::resolve`。
- 验收：加一条引擎测试，用非工程目录作 cwd 打开含相对素材的工程，断言 `absolutize` 后路径是工程目录下的绝对路径、媒体在线。
- 临时规避（已生效）：启动时 cwd 必须是工程所在目录（`/tmp/launch_fc.py` 已写死 `cwd=dirname(proj)`）。
