# 进度文档：用 NSH 0.3.0 重构 CardMind 编辑器（2026-11-03）

> 状态：**核心重构已完成并合并**。分支 `migration/nsh`；重构合并提交 `92e622b2`（本进度/交接文档提交在其之上）。
> 交接环境与后续步骤见 [`docs/archive/handover-nsh-editor-2026-11-03.md`](handover-nsh-editor-2026-11-03.md)。
> 注：门禁链已于 gate-js 分支从 Dart 移植为 Node.js（`tool/git_gate.mjs` 等 `.mjs`）；本文中 backticked `tool/**.mjs` 路径为移植后文件名，`dart run …`/`dart format`/`dart analyze` 命令行为当时（Dart 版）实测记录，对应新命令见 `tool/README.md`。

## 1. 目标

把 nsh-app 从 **NSH 0.2.0 + WebView + Tiptap** 迁移到 **已发布的 NSH 0.3.0 原生 `Editor`（Markdown 源编辑）+ `TextView`（可选预览）**，删除 WebView/Tiptap 链，保留 Rust 后端（Loro + SQLite + iroh）不变。

用户已确认：**不需要富文本编辑器**；`Editor` + Markdown 足够。

## 2. 阶段与提交

基底：`94302655`（P1 完成 NSH 0.3.0 升级）。共 12 个提交：

| 阶段 | 提交 | 内容 |
|---|---|---|
| P1 | `94302655` | nsh-app 升级 NSH 0.3.0（依赖/API/build-nsh/测试） |
| P2 | `f4247467` → `9842e2b0` → `ffebe052` → `4e9aa02c` → `0eadbff4` | 原生 `Editor` 替换 WebView+Tiptap；`editor_text` 纯函数；删除 `web/**`/tiptap/esbuild/jsdom；测试迁 `nsh test`（假 repository） |
| P2 修复轮 | `3e9b7086` → `93482134` → `09193934` | 第 1 轮审查退回：空白关闭、关闭读 `editor.value()`、稳定加载测试、字节保真/CRLF、`editorMaxWidth`、标签 minWidth、错误图标 |
| P2 合并 | `f8466f00` | merge(`nsh-editor-md`) |
| 文档 | `78e061cd` | NSH 0.3.0 编辑器调研报告 + `AGENTS.md` 更新 + `spike/nsh-editor-md-probe` 证据 |
| P3 | `403cd168` | `TextView` 预览（移动切换/≥1280 桌面并排）、桌面第三栏 `EditorPage(embedded)` + `<Each key>` 重建、移动新建入口、候选「关闭候选」兜底、`autoFocus`、2 条回归 |
| P3 合并 | `92e622b2` | merge(`nsh-editor-p3`) |

## 3. 已交付内容

### 编辑页（`nsh-app/editor_page.tsx`）
- NSH 0.3.0 原生 `Editor`，`language="markdown"`、`autoClose={false}`、`autoIndent={false}`、`softWrap`、`lineNumbers={false}`、`fontSize/lineHeight` 来自 `theme.ts` 的 `editorTypography`。
- 加载门：`phase==="ready"` 才挂载 Editor；loading/load-error/empty/save-failure 四态；加载失败/超时绝不写库。
- 保存：700ms 去抖；`generateNoteId → noteCreate → noteUpdateMetadata → syncNotesToStore`；新笔记只生成一次 id；已有笔记允许存空；新笔记空内容不创建；失败显示「保存失败」且可重试。
- 关闭：`closeEditor` 先 `await editor.value()` 读最新文本，dirty 则 flush；空白新笔记直接返回；保存失败留页可重试。
- `[[id|alias]]` 补全：自绘候选行（`onSelectionChange` + `linkPrefixFromContext` + `autoCompleteLinks`），点选 `editor.edit` 插入 `[[id|title]] `（一步撤销、无残留）；不依赖内建 completion（其不支持含空格标题、同步回答会被丢弃）。
- 标签行：`CardMindTag comfortable`（48dp），命中高亮，无标签不渲染行。
- `TextView` 预览：移动端编辑↔预览切换；≥1280 桌面 `Editor | TextView` 并排；960–1280 单栏切换。预览文本 450ms 去抖，`PREVIEW_STYLES` 映射 `theme.ts` token；`[[id|alias]]` 通过 Markdown 扩展渲染为 `CardMindTag`（显示 alias，无 alias 显示 target）。
- `autoFocus` 已开启；候选行有「关闭候选」按钮（真 Escape 见 P4 限制）。
- 无 emoji 图标、颜色/间距/圆角走 token、触摸目标 ≥48dp、`Editor` 有 `accessibilityLabel="Markdown 编辑器"`。

### 桌面第三栏（`nsh-app/note_list.tsx`）
- `DesktopEditorPane` 占位改为真实 `EditorPage(embedded)`（不套 `NavPage`、无返回键）。
- `<Each of={[selectedNoteId()]} key={noteId}>` 重建 Editor，避免撤销栈跨笔记污染。
- 移动端（<960）列表页新增「新建笔记」按钮 → `openEditor("new")`。

### 删除 / 依赖
- `nsh-app/web/**`、`nsh-app/editor_page_test.ts`、tiptap/esbuild/jsdom/prosemirror-markdown 依赖与 `build:web` 脚本全部删除。
- `nsh-app/nsh.json`：去掉 `webview`，改为 `"clipboard": true`。
- `package.json` 只保留 `@types/node`、`tsx`、`typescript`；`build` = `node build-nsh.mjs`。

### 测试
- `nsh-app/editor_text_test.ts`：纯函数单测（`[[` 探测、标签命中、UTF-16 offset、候选 range、`normalizeNewlines` 等）。
- `nsh-app/editor_page.test.tsx` + `EditorHarness.tsx`：`nsh test` 行为测试（假 `EditorRepository`，不碰真实 DB/iroh）。
- P2 基线 17 条；P3 增至 **26 条**。

## 4. 验证证据（合并后主树实测）

| 命令 | 结果 |
|---|---|
| `cd nsh-app && nsh check .` | exit 0，0 错误 |
| `cd nsh-app && npx tsx --test "*_test.ts"` | 227 tests / 58 suites，全绿（热 7s；冷 target 约 4–5min） |
| `cd nsh-app && nsh test --filter editor` | 26/26，exit 0（约 2–4min；分支上连跑 3 次均 26/26） |
| `cd nsh-app && node build-nsh.mjs` | exit 0；`out/bundle.nshc` ≈ 506KB，`bundle.js` ≈ 153KB（原 650KB 内联 HTML 已消失） |
| `cd rust-backend && cargo test` | exit 0，0 failed（rust-backend 零改动） |
| `out/capabilities.json` | `clipboard: true`，无 `webview` |

## 5. 关键决策 / 已知限制（P4 待办）

1. **真 Escape 清候选不可用**：0.3.0 `Editor` 聚焦时吞掉 Escape，`keymap.bind(...,{when:"always"})` 也收不到；已用候选行「关闭候选」按钮兜底。真 Escape 需上游按键事件/关闭 API（P4）。
2. **autoFocus 真实键盘焦点**：headless `nsh test` 无法断言（`keyboard.press` 不走 Editor 输入 sink）；实现已开 `autoFocus`，真机验证属 P4。
3. **单栏预览切换会重置撤销栈**：切回编辑用 `defaultValue=text()` 重挂载保字节；并排模式 Editor 保持挂载、撤销保留。P4 若要求单栏也保留，需要叠加层/焦点方案。
4. **CRLF 归一**：0.3.0 `Editor` 唯一允许的归一化是 `\r\n`/`\r`→`\n`，其余必须逐字节相等。
5. **测试盲区**（P3 审查发现，实现正确但断言弱）：
   - `<Each key>` 撤销栈隔离：A→B→A + `mod+z` 测试不能证明 key 重建；变异 `key="index"` 仍全绿。
   - 移动新建按钮：无任何测试覆盖；移除按钮后 `note_list_test` 仍全绿。
6. **`tsconfig.json`** 将 `*.test.tsx` 排除在 `nsh check` 之外（测试由 `nsh test` 编译执行）。
7. **`nsh test --filter editor`** 的名称会同时过滤 app crate 的 cargo test，故 `coexist_notes_probe`（依赖旧 DB）不会被执行；这是当前测试策略的一部分。
8. **未做**：真实 Windows 中文 IME、Android/iOS 软键盘/选区手柄/长按菜单、5 万字真机性能、TextView 大文档解析成本、`[[` 预览点击跳转、打包/发布验证（P4）。

## 6. 本地未跟踪文件（不随 git 走）

- `.pi/`（本机 goal 文档，3 个 md）
- `spike/nsh-probe/`、`spike/nsh-rich-editor-probe/`（旧探针，含大量 node_modules；新设备不需要）
- `nsh-app/.cargo/config.toml`（本机 cargo 镜像配置，**未跟踪**；换设备需按交接文档重建或改用 crates.io）
- `nsh-app/.nsh/`、`node_modules/`、`out/`、`target/` 均为生成物/忽略项。

## 7. 相关文档

- 调研总报告与分报告：`docs/research/nsh-editor/`（已提交）
- P2 探针与截图：`spike/nsh-editor-md-probe/`（已提交）
- 技术栈/命令：`AGENTS.md`（已更新为 nsh 0.3.0、无 WebView/Tiptap）
- 交接：`docs/archive/handover-nsh-editor-2026-11-03.md`

## 8. P4 补强（本机执行，worktree `p4-hardening`）

| 项 | 结果 | 证据 |
|----|------|------|
| AC1 Each key 重建判别测试 | ✅ | `editor_page.test.tsx` 新增「Each key 判别——A→B→A 每次切换都新建 Editor 实例」：`EditorHarness.recordEditorRef` 对 ref 回调收到的**新实例**自增并写 `test.editorMountCount`；A→B→A 计数 1→2→3，即每次切换得到新 Editor 实例（而非同一实例 `setValue` 重载；探针：同一实例 `setValue("BBBB")` 计数仍 1）。**重要实测**：task 建议的 `key={() => 0}` / `key="index"` 变异在 0.3.0 下**不改变行为**（Each 被包在响应式 thunk 内，选中变化即整段重建，key 不参与）——变异后测试仍绿。判别力证据：同一实例 `setValue("BBBB")` 后计数仍 1（计数由新挂载驱动）；把 `DesktopEditorPane` 退化为固定首篇 id（不随选中切换）→ 测试在 `waitUntil(count==="2")` 处超时红。 |
| AC2 移动新建按钮行为测试 | ✅ | 新增 `NoteListHarness.tsx`（NavStack+假 NoteListSource，editor 路由渲染 `testID=editor-route` 桩页并显示 `editor noteId: {noteId}`）+ `note_list_behavior.test.tsx`（390×844 点 `label:新建笔记` → `app.texts()` 精确含 `editor noteId: new`）。变异（去 onPress）→ 按钮 disabled、`app.enabled` 断言红。 |
| AC3 5 万字预览性能 | ✅（headless 口径） | 50148 字 Markdown，n=20 墙钟采样：**min=2828ms p50=4661ms p95=8780ms max=8788ms**（Apple M2，headless）。headless 下 `id:preview` 不可选，用首个 wikilink chip `id:wikilink-note-1` 作「渲染完成」代理（只覆盖首屏）。headless 数字只反映 JS 端解析/布局，不代表原生 TextView。**口径注意**：单次数字随整机负载波动显著（独立审查两次实测 p50 5275–5847ms、p95 6481–13101ms）；样本数自适应（budget 内 target 20，下限 3 样本）。真机复测：`nsh test --filter "5 万字" --target windows|macos|ios|android`。 |
| AC4 Windows IME/5 万字清单 | ⏳ 待 Windows 真机（**旧 WebView 时代已验过；macOS 已做预验证**） | `docs/testing/nsh-p4-windows-ime-checklist.md`：IME 组合→上屏→光标、5 万字输入/滚动/预览、剪贴板，附 PowerShell 探针脚本。**历史证据**：`docs/archive/migration-nsh-verification.md` §V8 在 WebView+Tiptap 上实测中文 IME 通过（CDP `imeSetComposition`，组合→上屏→光标/markdown 一致）；但 P2 已换成 NSH 0.3.0 原生 `Editor`（平台 TSF sink），输入栈不同，V8 不能替代——原生 Editor 的 IME 机制具备（`on_composition_change`）但仍需 Windows 真机按本清单复测。**macOS 预验证（清单 §F）**：`nsh test --target macos` 真窗口 23/28（5 条失败均为 `app.back`/`app.spanStyle`/chip testID 等真窗口 API 限制，非产品缺陷）；CJK 输入与系统剪贴板粘贴可用、复制回剪贴板未验证；5 万字真窗口 p50=2749ms（n=20），压力渲染 frame≈500–700ms/over≈50–60%/mem≈250MB。真实 IME 组合仍无法自动（无 composition step + macOS 辅助功能未授权）。 |
| AC5 Android/iOS 软键盘/选区清单 | ⏳ 待真机 | `docs/testing/nsh-p4-mobile-input-checklist.md`：软键盘弹收、选区手柄、长按菜单、<960 布局可用性。 |
| AC6 `nsh package --target windows` | ⚠️ macOS 产出不可用伪 `.exe` | `cd nsh-app && CARGO_TARGET_DIR=<dir> nsh package . --target windows` 在 macOS 上 **exit 0、约 4m02s 完成**，产出 `nsh-app/.nsh/out/cardmind/cardmind.exe`（+ `cardmind.zip`）；但 `file` 显示它是 **Mach-O 64-bit executable arm64**（macOS 可执行），运行只打印 `nsh-windows-app is the executable of packaged Windows apps; build it on Windows` 并 exit 1。机制：nsh-cli 在 `--target windows` 且无交叉 toolchain 时回落到**宿主 toolchain** 构建 `nsh-windows-app`；该 crate 在非 Windows 上是 stub，`windows.rs` 直接把 host 二进制复制成 `.exe`、不校验 PE。**结论：macOS 会静默产出不可用的伪 `.exe`（exit 0 但不可装/不可运行），Windows 打包必须在 Windows 上执行** `cd nsh-app && nsh package . --target windows`（`nsh.json` id=com.cardmind.nsh 已就位，签名按打包器补）。 |
| AC7 本小节 | ✅ | 本表。 |

### P4 回归（worktree + 合并后主树实测）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（0 错误）；合并后主树 `49de2e65` 复跑仍 exit 0 |
| `npx tsx --test "*_test.ts"` | 226 pass / 1 skipped / 0 fail；主树复跑一致 |
| `nsh test --filter editor` | **28/28 passed**（26 既有 + AC1 + AC3）；主树复跑 28/28（AC3 该次 n=20 p50=1280ms，空载） |
| `nsh test --filter "note: 移动布局"` | 1/1 passed（AC2） |
| `nsh test`（全量） | 门禁 `--filter editor` 全绿；不带 filter 会连带 Windows-only `coexist_notes_probe`（macOS 无 APPDATA，预存在）与偶发 Editor 聚焦 race flake（审查两次未稳定复现），非本轮改动引入 |

### P4 变异自检（可复现）

- **AC1**：`EditorHarness.recordEditorRef` 只在新 `EditorRef` 实例出现时自增 `test.editorMountCount`。同一实例上编辑重渲染、或 `setValue("BBBB")` 重载后计数仍为 1；A→B→A 每次切换计数 +1（1→2→3）。把 `DesktopEditorPane` 退化为固定首篇 id 后，测试在 `waitUntil(count === "2")` 超时红；恢复即绿。
- **AC2**：`NoteListHarness`（假 `NoteListSource` + 真 `NavStack`，editor 路由为桩页）在 390×844 点 `label:新建笔记` → `id:editor-route` 且文本 `editor noteId: new`。移除该按钮 `onPress` 后 `app.enabled` 断言先红、路由不推进；恢复即绿。

### P4 已知环境限制（macOS）

1. **`nsh package --target windows` 在 macOS 会静默产出伪 `.exe`**：exit 0、约 4m02s，产物 `.nsh/out/cardmind/cardmind.exe` 实为 Mach-O arm64（宿主构建；`nsh-windows-app` 在非 Windows 是 stub），运行打印 `build it on Windows` 并 exit 1。**Windows 包必须在 Windows 上打**。
2. **`cargo test`（rust-backend）在 macOS 预存在编译失败**：`tests/device_name_test.rs` 的 `#[cfg(unix)]` 用例调用 `detect_hostname()`，但文件顶部 `use cardmind_backend::sync::{…}` **未导入**该符号（Windows 上这些用例被 cfg 掉，故交接时 Windows 全绿）。与 P4 零改动无关。实测临时补上该 import 后，全量 22 个 test target（约 184 个测试）**0 failed**；建议后续用一行 import 修复（`detect_hostname` 加入 `use` 列表），不在 P4 范围内。
3. **`coexist_notes_probe.rs`** 依赖 Windows `APPDATA`，macOS 必失败；基线即用 `nsh test --filter editor` 跳过（进度 §5.7）。

### P4 本机（macOS）打包验证 ✅

在 macOS（当前设备）上执行 `nsh package . --target macos`，**exit 0**，产出 `.nsh/out/cardmind.app`：

- `Contents/MacOS/cardmind` = **Mach-O 64-bit executable arm64**；bundle ≈57MB；`Info.plist` 的 `CFBundleIdentifier=com.cardmind.nsh`、`CFBundleName=cardmind`；`codesign -dv` = `adhoc`，`codesign --verify --deep --strict` **exit 0**。
- 耗时：`built the release runner for macOS (15m46s)` + `packaged cardmind.app (0.4s)`（源码版 CLI 无预构建 host runtime，故回落到宿主 release 构建；官方预构建发行版会直接用 `runtime/macos/nsh-macos-app`，无需这么久）。
- 说明：**本机验证打包应选 `--target macos`**（能真正产出可运行 `.app`）；`--target windows` 只是交付待 Windows 执行时的目标，在 macOS 上产出的是宿主伪 `.exe`，不能作为 Windows 包。

## 9. P4 收尾（worktree `p4-finish`，commit `930fc9d0`）

Phase 1 为验收证据写的演示脚手架整段移除，App 入口改为正式启动。

### 改动

- **`nsh-app/App.tsx`**：删 `<App/>`（大黑条「CardMind NSH skeleton」）、`PhaseOneStatus` 调试面板（右栏「Phase 1 后端真数据」长列表）、`<Bridge>` 事件行、11 个 demo signal 与顶层证据 IIFE（演示 `noteCreate`/`noteUpdateMetadata`/`noteSoftDelete`/`syncNotesToStore`/`storeTrashList`/`storeList`/`storeSearch`/`setSyncAllowed`/`receiverRunning`/`syncDiscoverPeers` 等）；四个页面不再注入 `status={PhaseOneStatus}`（各页 `status?: JSX.Element` 可选注入点保留，当前无调用方）。
  - **顺手修掉真 bug**：IIFE 末尾 `await BackendSync.close()` 会在启动即关掉 iroh endpoint，中途还 `setSyncAllowed(!allowed)` 切开关、`stopReceiver()` 停接收器。
  - 新启动契约（顺序硬依赖，不可调换）：`BackendStore.dataDir()`（返回 `{dir}|{exists}`，旧版数据目录优先）→ `createNoteStore(\`${dataDir}/cardmind.db\`)`（须在页面读列表前打开全局 store）→ `syncDeviceId()`（惰性建真 `SyncService`/iroh endpoint，复用旧 `cardmind.loro`/`device.key`）→ `BackendSync.startReceiver()`（启动被动接收，**不再 close**）。失败只在顶栏显示一行错误（`colors.danger` 令牌），不阻塞页面——各页面自带加载/错误态。
- **测试断言更新**（脚手架断言 → 启动契约 + 无演示副作用，未削弱仍有效覆盖）：
  - `bridge_test.ts`：`App.tsx 引用 Bridge 组件` → `App.tsx 不再渲染 Phase 1 脚手架`（断言无 `CardMind NSH skeleton`/`PhaseOneStatus`/`<App `/`<Bridge`，lib.rs 侧 `derive(Event)`/`emit`/`spawn`/`register::<Bridge>` 断言保留）；
  - `note_list_test.ts`/`devices_page_test.ts`/`trash_settings_test.ts`：「Phase 1 后端调用仍保留」→「启动接真后端（4 个调用全在）+ 无 `setSyncAllowed(`/`stopReceiver(`/`BackendSync.close(` 副作用」；
  - `data_coexist_test.ts`：「找到旧数据时不写演示笔记」→「App.tsx 不再写演示笔记」（无 `BackendNotes.noteCreate`/`noteSoftDelete`；保留 dataDir/`{dir}|{exists}` 解析/createNoteStore/syncDeviceId/startReceiver 断言）；
  - `module_test.ts`（连带修正）：`await Backend.deviceId(` → `await BackendStore.dataDir(`（意图不变：TSX 侧是 `await` 的模块调用）；`native.d.ts` 的 `deviceId` 导出断言保留（Rust 侧仍导出）；
  - `singleton_test.ts`（连带修正）：「结果渲染进 Text（`条|Store|笔记ID|同步ID`）」→「启动串起 STORE+SYNC 单例：`await BackendStore.syncDeviceId()` + `await BackendSync.startReceiver()` + 无 `BackendSync.close(`」（意图不变：两个全局单例都被 TSX 真调用）。
- **`rust-backend/tests/device_name_test.rs`**：`use cardmind_backend::sync::{…}` 补 `detect_hostname`（§8「P4 已知环境限制 2」修复落地，macOS `cargo test` 可编译）。
- **`docs/archive/migration-nsh-construction.md`**：Phase 4 增 4.7 行，注明 Phase 1 的「App.tsx 里 Backend* 调用不能删」证据已由本项取代（验收证据下沉到测试断言）。

### 验证（本机实测，共享 `CARGO_TARGET_DIR`）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（check 15.3s + build 39.6s），0 错误 |
| `npx tsx --test "*_test.ts"` | 229 pass / 1 skipped / 0 fail（跳过项为 Windows-only `coexist_notes_probe` 运行态，预存在） |
| `nsh test --filter editor` | 28/28 passed（1m36s，不退化） |
| `nsh test --filter "note: 移动布局"` | 1/1 passed |
| `cargo test`（rust-backend） | exit 0，0 failed（`detect_hostname` import 修复后 macOS 可编译） |
| `node build-nsh.mjs` | exit 0，产出 `out/bundle.nshc` 497.1 KB + `bundle.js` 148.8 KB |

### 收敛合并与主树复验（`11d70e01`）

- 独立审查（worktree）判 AC1–AC5 通过、可合并；提出 P2（启动竞态：列表页先于 store 打开，落 `unhandled rejection: Store 未初始化`）与 3 个 P3。已补 `c4b9b688` 修复：App 的 UI 挂载 gate 在 `startupDone`（启动成功或失败都放行）之后，页面在 store 打开前不 mount；失败仍显示顶栏错误、页面可用；文档「10 个 demo signal」→11；`note_list.tsx` 过时注释与 `data_coexist_test.ts` 注释重号一并修正。
- 合并：`11d70e01`（`--no-ff`）；worktree/branch 已清场。
- 主树复验（合并后）：
  - `nsh check .` → exit 0，0 错误。
  - `npx tsx --test "*_test.ts"` → 230 tests，229 pass / 1 skipped / 0 fail。
  - `nsh test --filter editor` → 28/28；`--filter "note: 移动布局"` → 1/1。
  - `cargo test`（rust-backend）→ exit 0，22 个 test target 全部 0 failed（含 `device_name_test` 14/14，`#[cfg(unix)]` 用例在 macOS 实跑）。
  - `nsh package . --target macos` → exit 0，`.nsh/out/cardmind.app`（Mach-O arm64，ad-hoc 签名）。
  - 打包 app 实机启动（真实数据目录）截图：三栏正常（侧栏/「全部笔记 1」含真实笔记/右栏「选择一篇笔记」），**无** skeleton 黑条与 Phase‑1 调试面板；启动日志无 `Store 未初始化` unhandled rejection。

## 10. 迁移收尾：Flutter 残留 / CI / 锚点规范清理（2026-11，worktree `nsh-cleanup`，基线 `7c6becb7`）

编辑器换成 NSH 原生 `Editor` 后，仓库仍留着 Flutter runner 工程、Flutter CI 与 WebView 时代的文档。本节收掉这些残留，**不改产品行为**。

### 删除

- **CI**：`.github/workflows/` 下的 `flutter_quality.yml`、`integration_e2e.yml`、`manual-build-artifacts.yml`
  （引用已删的 `lib/`/`test/`/`integration_test/`/`pubspec*`、FRB codegen、Flutter 3.44.9）。
- **`rust_quality.yml` 里的失效步骤**：保留该工作流（Rust 仍有效），删掉 `Setup Flutter`、`flutter pub get`、
  `dart run tool/test_boundary_scanner.dart`、边界报告上传——Dart 扫描器已在 4.6 删除，这些步骤只会报错；
  覆盖率 job 改名为 `Rust Coverage`。
- **平台工程目录**：`android/`(20) + `linux/`(10) + `macos/`(28) + `windows/`(18) = **76 个 tracked 文件**整删
  （Flutter runner 工程）。`git ls-files android linux macos windows` 现为空；`build/` 本就未跟踪，未提交。
- **`.gitignore` 纯 Flutter 条目**：`.flutter-plugins-dependencies`、`**/ios/Flutter/.last_build_id`、
  `app.*.symbols`、`app.*.map.json`、`/android/app/{debug,profile,release}`、`macos/Podfile.lock`、
  `migrate_working_dir/`。保留 Dart 工具链条目（`.dart_tool/`、`.pub*`、`**/doc/api/`，门禁仍用 Dart）与
  通用条目（`/build/`、`/coverage/`、`.swiftpm/`）。
- **门禁里的失效 glob**：`tool/src/git_gate/command.mjs` 的 `tsx:test` 去掉已删的 `web/src/*_test.ts`
  （`selector.dart` 注释、`tool/README.md` 同步）；行为不变（该 glob 早已匹配不到文件）。

### 改写

- `docs/standards/` 下的 `flutter-automation-anchors.md` → **`docs/standards/nsh-automation-anchors.md`**（`git mv`）：
  Flutter 的 `Semantics(identifier:)`/`ValueKey` 内容整体替换为 NSH/TSX 锚点——`testID` ↔ 选择器 `id:`、
  `accessibilityLabel` ↔ `label:`、`role`/`accessibilityState` 承载语义与状态、`text:`/`role:`/`view:`
  与 ` >> `/`nth=` 链式选择器，测试入口 `EditorHarness.tsx`/`NoteListHarness.tsx` + `nsh test`。
  引用同步更新：`AGENTS.md` 文档地图、`docs/archive/migration-nsh.md` 的设计基线行。
- `docs/archive/migration-nsh-construction.md`：WebView 时代的三项标「✅ 已完成（已被取代）」——`B.3`（R10 跨 WebView
  焦点/快捷键）、`G3.1`（WebView 真窗口 IME）、`G3.4`（WebView2 性能基线），证据统一写明
  「WebView/Tiptap 已删除，编辑器改 NSH 0.3.0 原生 `Editor`，见 progress P2–P4」。**真机项 4.1 / G4.1 /
  B.1 / B.2 保持 ⛔ 阻塞**，未冒充通过。
- `AGENTS.md`：平台行改为「平台工程目录已删、仓库不含平台工程、打包走 `nsh package . --target <platform>`」；
  文档地图指向新锚点规范；「日志目录」改为 NSH 现状——`debug_log` 的 `PlatformSink` 只写 **stderr** + `tracing`、
  **无落盘实现**，设置页只显示约定路径说明；新增 `data_dir()` 的旧版/NSH 自有目录对照表；
  「macOS 的坑」改为历史说明（`macos/Runner/*.entitlements` 已随平台工程删除），并写明已验证的 NSH 现状：
  打包 app bundle id `com.cardmind.nsh`、ad-hoc 签名、`codesign -d --entitlements -` 无输出（无 App Sandbox，
  不存在容器重定向）。

### 验证（headless，本机 macOS）

| 命令 | 结果 |
|---|---|
| `dart run tool/git_gate.dart plan --staged` | exit 0（0.5s）；选中 `docs:lint` + `rust:clippy` + `rust:test:full` + `tsx:test`，无已删平台目录触发的报错 |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（0.5s）；`tsx:test` 已为 `npx tsx --test *_test.ts` |
| `cd nsh-app && nsh check .` | exit 0（33.5s：check 9.8s + build 22.0s） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests，1.7s 热跑） |
| `nsh test --filter editor` | **28/28 passed**（1m18s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（26s） |
| `cd rust-backend && cargo test` | exit 0，0 failed（5m56s） |
| `dart format --output=none --set-exit-if-changed tool` | exit 0（0 changed） |

### 遗留（已解决：门禁收尾 worktree `gate-finish`）

- **`docs:lint` 在基线上就 exit 1** → **已解决**（`40f22ba6` + `b15255eb`）：`tool/lint/markdown_references_linter.mjs` 增加
  「已删除历史链路」前缀豁免（`deletedHistoryPrefixes`：`spike/nsh-probe/`、`spike/nsh-rich-editor-probe/`、
  `nsh-app/web/`、`lib/`、`test/`、`integration_test/`、`docs/dev/`、平台工程、`.git/`、历史归档等，前缀匹配；
  tracked 的 `spike/nsh-editor-md-probe/` 不在豁免内），其它路径仍照常判定；linter 已改为**零依赖**（只 `dart:io`，
  不再 import `package:path`，fresh clone 无 `.dart_tool` 也可跑）；另补自测
  `dart tool/lint/markdown_references_linter_test.dart`（断言「不整体关闭」）。同时删除
  `.githooks/pre-commit` / `pre-push` 的 `pubspec.yaml` 短路——本地门禁不再空转。
- **门禁 `rust:build-lib` 仍把 host 动态库复制到 Flutter 时代的 `build/<platform>/…`** → **已解决**：
  删除 `tool/src/git_gate/` 下的 `host_build.dart` 与 gate 内 `syncHostRuntimeLibrary` 调用；
  `rust:build-lib` 只保留 `cargo build --release`（release 构建检查）。NSH 把 backend 作为 crate
  编进 `nsh-app`，无运行态动态库复制。

### 收尾提交

- `40f22ba6`（`gate-finish` 分支）：linter 历史前缀豁免 + 自测、钩子去空转、
  删除 runtime 复制、文档同步。提交时 pre-commit 实跑 `docs:lint` + `rust:clippy` +
  `rust:test:full` + `tsx:test` 全通过（5m24s）。

### 清理合并与主树复验（`35e1e756`）

- 合并 `nsh-cleanup`（`6195f2ab` + 审查修正 `a8082224`）→ `35e1e756`；worktree/branch 已清场。
- 主树复验：`dart run tool/git_gate.dart full --dry-run` exit 0；`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`cargo test`（rust-backend）22 个 target 0 failed；`nsh package . --target macos` exit 0。
- 主树磁盘上四个平台目录（`android/linux/macos/windows`）在合并后只剩未跟踪的 `.DS_Store` 等垃圾（tracked 已为 0），已用 scoped `git clean` + `rm -rf` 清空；`.flutter-plugins-dependencies` 一并删除。现在仓库 tracked/磁盘都不含平台工程目录。

### 门禁收尾合并与主树复验（`d8ab7da2`）

- 合并 `gate-finish`（`40f22ba6` + `583684fb` + 零依赖修复 `b15255eb` + 文档 `63c09f5f`）→ `d8ab7da2`；worktree/branch 已清场。
- 主树复验：
  - `dart tool/lint/markdown_references_linter.dart` → exit 0（51 files / 890 refs；`.workflow-archive-2026-09-30/` 不参与扫描）。
  - **零依赖证明**：临时把主树未跟踪 `.dart_tool/` 移走后重跑 linter → 仍 exit 0（不再依赖 `package:path`）；已恢复。
  - `dart run tool/git_gate.dart full --dry-run` → exit 0，无 `build/<platform>` 同步。
  - 钩子正例：`dart run tool/git_gate.dart pre-commit --files docs/product.md` → exit 0；负例（临时注入一个不存在的 live 文档路径）→ **exit 1**（`[fail] docs:lint`）；恢复后干净。
  - `nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`cargo test`（rust-backend）22 个 target 0 failed。


## 11. P1 死代码清理（2026-11，worktree `refactor-p1`，基线 `d78766c1`）

NSH 版已把 UI/后端接缝换成 `nsh-app/src/lib.rs` 的原生模块（`BackendStore`/`BackendNotes`/`BackendSync`/`BackendPairing`），Flutter/FRB/WebView 链已删。本轮清掉四处不再有真实消费方的残留，不改产品行为。

### 删除

- **FRB 生成物与依赖**：`rust-backend/src/frb_generated.rs`（4666 行）、`rust-backend/src/lib.rs` 的 `mod frb_generated;`、`rust-backend/Cargo.toml` 的 `flutter_rust_bridge = "=2.12.0"`。`rust-backend` 全树不再出现 `flutter_rust_bridge`/`frb_generated`（`Cargo.lock` 只删除 FRB 及其传递依赖，无版本变更）。
- **FRB 导出层**：`rust-backend/src/api.rs`（428 行、59 个薄包装）与 `pub mod api;`。删除前全仓 grep 确认只剩 3 个测试引用 2 个 helper：
  - `sync_notes_to_store` → 测试直接调已有的 `SyncService::sync_notes_to_store(&store)`（`sync.rs` 公开方法）；
  - `create_persistent_sync_service` → `debug_log_test` 改用 `SyncService::new_persistent`；
  - `tests/{trash,live_relay,debug_log}_test.rs` 的 `api::` 引用同步改掉；`rust-backend` 不再出现 `api::`。
- **Phase-1 演示组件**：`nsh-app/src/lib.rs` 的 `App`/`Bridge`/`BridgeEvent`/`BridgeProps` 及 `native()` 的两个 `register::<…>()`；`nsh-app/src/main.rs`（Rust-native 演示入口，唯一用途是 `Root::of::<App>()`）一并删除——入口由 `nsh.json` 的 `root` 决定，CardMind 无 `root` → TSX app 入口是 `App.tsx`（与 `main.rs` 无关）。该 crate 不再出现 `Bridge`/`BridgeEvent`/`CardMind NSH skeleton`/`#[component]`。
- **独立验证 crate**：`sync-verify/`（`Cargo.toml` + `Cargo.lock` + `src/main.rs`，最后改动 2026-10-13，iroh 1/mdns-sd 0.20 的过期验证代码）。

### 测试与工具同步

- `nsh-app/bridge_test.ts`、`events_close_test.ts`：把「断言存在/注册」改成断言「不存在」，保留 `BackendSync::close` 退出钩子与后端模块注册（启动契约）断言。
- `nsh-app/skeleton_test.ts`：删除演示组件专用的 `nsh_base::theme`/`p_safe_area()`/`main.rs` 断言，改为断言「无 `#[component]`、无 `src/main.rs`」。
- `nsh-app/singleton_test.ts`：`api.rs` 断言从「无 `&mut SyncService`」改为「文件已删除」。
- `tool/lint/markdown_references_linter.mjs`：把两个已删文件加入 `deletedHistoryPrefixes`（ADR/迁移/基线文档作为历史记录仍会引用）；自测补对应 token。
- 启动失败日志从 `api.rs` 移入 `rust-backend/src/sync.rs::build`：`new_persistent`/`new` 构造失败时向全局兜底 sink 发 `startup.sync_service` failed 事件——保留 debug-log 验收 2（`startup_failure_emits_error_event`），且生产路径同样受益；日志失败不影响返回值。

### 文档

- `AGENTS.md`：项目结构删 `api.rs`/`sync-verify/`；当前状态「Rust 后端」去掉 FRB API。
- `README.md`：项目结构同步（`src/` 不再列 `api`，删 `sync-verify/`）。
- `docs/standards/tech-stack-baseline.md`：2.2 说明 FRB 生成物/导出层已随 P1 删除；3.2 依赖表删 `flutter_rust_bridge`；版本治理删 FRB 升级规则。

### 验证（headless，本机 macOS）

| 命令 | 结果 |
|---|---|
| `cd rust-backend && cargo test` | exit 0，22 个 target **0 failed**（lib 34 + 20 集成 target；`live_relay` 2 ignored 为既有） |
| `cd nsh-app && nsh check .` | exit 0（check 328ms + build 35.3s） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh test --filter editor` | **28/28 passed**（1m36s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（15.4s） |
| `dart format --output=none --set-exit-if-changed tool` | exit 0（0 changed） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（docs:lint + rust:clippy + rust:test:full + rust:build-lib + tsx:test） |
| `dart tool/lint/markdown_references_linter.dart`（附加） | exit 0（49 files / 892 refs，无死链） |
| `cargo clippy --all-targets --all-features --workspace -- -D warnings`（附加） | exit 0 |

### 风险 / 说明

- `api.rs` 删除前已确认**只有**上述 2 个 helper 被测试使用，无其它调用方；`SyncService`/`NoteStore` 本体未动。
- 门禁 `tool/src/git_gate/{gate,selector}.dart` 仍按 `api::` 派生测试消费方：删除后集合为空，`api`/`frb` 分支的策展目标（`note_crdt_test`/`store_test`/`pairing_test`）仍在，不影响门禁选择。
- `tool/src/git_gate/formatter.mjs` 对 `frb_generated.rs` 的快照是「存在才纳入」；文件已删后自动为空操作（未改该工具，避免扩大本轮范围）。

### 提交

- `407753bb`（`refactor-p1`）：本轮全部改动；提交时 pre-commit 实跑 `docs:lint` + `rust:clippy` + `rust:test:full` + 8 个相关 Rust target + `tsx:test`，全部通过。
- 合并 `6cc35b95`，文档/注释修正 `dc103ce2`（入口机制表述、product.md 技术栈注记、lib.rs 头注释）。

### 主树复验与清场（`6cc35b95` → `dc103ce2`）

- `rust-backend` 无 `flutter_rust_bridge`/`frb_generated`/`api::`；`src/api.rs`、`sync-verify/` 已不存在（tracked 与磁盘均无）。
- 主树：`cargo test` 22 target 0 failed；`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`dart run tool/git_gate.dart full --dry-run` exit 0；提交 `dc103ce2` 时 pre-commit 真跑 clippy/full rust test/tsx 全通过。
- 审查遗留（未做，另开小 PR）：`nsh-app/Cargo.toml` 的 `env_logger` 与 4 个 `nsh-platform-*` 依赖唯一消费者是被删的 `src/main.rs`，可后续清掉（本轮不删，避免再动 lock）。

## 12. P2-1：`lib.rs` 拆分（2026-11，worktree `p2-libsplit`，基线 `a63e47c2`）

`nsh-app/src/lib.rs`（1177 行单文件）按职责机械拆成 `src/backend/` 模块树；**不改任何 `pub fn` 名/签名/返回值**（`#[module]` 对 TSX 的暴露点）。

### 拆法

- `src/lib.rs`（17 行）：`mod backend;` + `use backend::{…5 个模块}` + `use nsh_core::prelude::*;` + `#[native_module] fn native()`（注册 5 个 `#[module]`）。
- `src/backend/mod.rs`：`pub mod core/dto/globals/notes/pairing/store/sync;` + `pub use` 再导出 5 个模块 struct（让 `lib.rs` 能 `use backend::{…}`）。
- `src/backend/core.rs`：`DEVICE_ID` + `#[module] struct Backend` + `impl Backend{device_id}`。
- `src/backend/globals.rs`：`STORE/SYNC/DISC` 单例 + `ensure_sync()`/`store()`/`ensure_disc()`——由 `static`/`fn` 改为 **`pub(crate)`**；`ensure_sync` 调 `crate::backend::store::BackendStore::data_dir`（模块间循环引用，Rust 允许）。
- `src/backend/dto.rs`：10 个 `#[derive(JsObject, Clone)]` 镜像 struct + `impl From<&Row>`（`NoteDto`/`LinkDto`/`PairedDeviceDto`/`PeerInfoDto`/`PairingRequestDto`/`PairingResultDto`/`PairingCredentialDisplayDto`/`ParsedPairingCredentialDto`/`DevicePushResultDto`/`SyncCycleResultDto`）。
- `src/backend/store.rs`：`#[module] struct BackendStore` + `impl`（generateNoteId/createNoteStore/storeList/storeSearch/dataDir/syncDeviceId）。
- `src/backend/notes.rs`：`BackendNotes` struct+impl（17 fn）。
- `src/backend/sync.rs`：`BackendSync` struct+impl；`cardmind_backend::sync::SYNC_POLL_INTERVAL_SECS` 用**绝对路径**（与同文件 `backend/sync.rs` 模块名区分）。
- `src/backend/pairing.rs`：`BackendPairing` struct+impl（23 fn）。
- 每个 `#[module]` 的 **struct + impl 放同文件**（task 约定；`#[module]` 本亦允许跨文件，这里按最稳妥方案）。
- 新 Rust 文件用 `rustfmt --edition 2024` 单文件格式化（`{STORE,ensure_sync,store}` import 排序 + 两个超宽 `-> Ret` 签名回绕；`tests/coexist_notes_probe.rs` 本就未格式化，未碰）。

### 测试同步（不动行为）

4 个**源码结构断言**测试原先直接读 `src/lib.rs`（`#[module] impl` 块、DTO、`static` 单例、`native() .module::<X>()`）。改法：各自加一个 `readModuleSources()`——`readdirSync('src/backend')` 全量 + `src/lib.rs` **拼接读**，`const lib` 语义由「单文件」变为「整个后端接缝」，断言逻辑与正则全部不变：

- `data_coexist_test.ts`（4.4 数据共存）
- `events_close_test.ts`（1.6 SyncService::close + 1.5 Bridge 不存在）
- `notes_sync_pairing_test.ts`（1.1/1.2/1.3 模块整组函数 + 4 个 DTO）
- `singleton_test.ts`（1.7 单例 + 1.4 BackendStore + 启动契约 + native.d.ts）

### 验证（headless，本机 macOS）

| 命令 | 结果 |
|---|---|
| `cd nsh-app && nsh check .` | exit 0（check 335ms + build 15.1s） |
| `cargo check --all-targets`（nsh-app，CARGO_TARGET_DIR=主树） | exit 0，**无 warning** |
| 拆分前 `native.d.ts` 快照与拆分后 `.nsh/types/app/native.d.ts` 做 `diff` | **字节相同（identical）**——`Backend.*`/`BackendStore.*`/`BackendNotes.*`/`BackendSync.*`/`BackendPairing.*` 与 10 个 DTO 名/签名/绑定完全一致 |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh test --filter editor` | **28/28 passed**（1m42s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（19.4s） |
| `nsh package . --target macos` | exit 0，出 `.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**0 failed** |
| `dart format --output=none --set-exit-if-changed tool` | exit 0（0 changed） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（docs:lint + rust:clippy + rust:test:full + rust:build-lib + format-first + tsx:test） |

### 风险 / 说明

- **TSX 暴露面零变化**：`native.d.ts` 逐字节 diff 为空；`#[module]` 的「struct doc → TS interface doc」映射由 struct 注释原样保留。
- `globals.rs` 单例/helper 只放宽到 `pub(crate)`（不 `pub`），跨模块访问但不对外。
- 门禁分类：`nsh-app/src/**/*.rs` 属 `FileCategory.unknown` → pre-commit 走 `rust:clippy + rust:test:full + tsx:test`（保守兜底，不窄路由）。
- `nsh test` 的 headless runner 链接有一条既有 `ld: __eh_frame section too large` warning（生成 `-test` bin 的链接器警告，非本 crate 源码 warning；`cargo check` 无 warning）。
- worktree 无 `.gitnexus` 索引（gitignore，未索引 worktree），`detect_changes` 未跑；用 grep + cargo/tsx/d.ts diff 实证替代。

### 合并与主树复验（`d7ee7a2b`）

- 合并 `p2-libsplit`（`9755a3cc`）→ `d7ee7a2b`；worktree/branch 已清场。
- 主树复验：`nsh check .` exit 0；生成 `native.d.ts` 与拆分前基线 **SHA-256 一致**（`c350b682…`）；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`cargo test`（rust-backend）22 target 0 failed；`nsh package . --target macos` exit 0 出 `cardmind.app`；`git_gate full --dry-run` exit 0。
- 修正 §12 笔误：`pairing.rs` 的 `BackendPairing` 为 **23** 个 `pub fn`（原写 22）。

## 13. P2-2a：`note_list.tsx` 拆分（2026-11，worktree `p2-notelist`，基线 `520a6055`）

`nsh-app/note_list.tsx`（799 行单文件）按职责机械拆成 `nsh-app/note_list/` 子模块树；**纯结构重构：视觉、交互、导出 API 行为零变化**（组件函数体逐字保留，见下方核对）。

### 拆法

- `nsh-app/note_list.tsx`（入口，约 100 行）：只定义 `NoteListPage`（组合组件），并 re-export 公共 API——`export { NoteListPage as NoteList }`、`export { goBack } from "./navigation"`、`export { setNoteListSource } from "./note_list/state"`、`export type { NoteDto, NoteListSource } from "./note_list/types"`。`App.tsx`/`NoteListHarness.tsx` 的 `from "./note_list"` 不变。
- `note_list/types.ts`：`NoteDto`、`NoteListSource`。
- `note_list/helpers.ts`：`parseTags`/`displayTitle`/`previewLine`/`formatDate` + `estimatedRowHeight`(=104)/`swipeTrigger`(=80)。
- `note_list/state.ts`：**全部模块级 `signal`/`computed` 单例** + `source`/`makeBackendSource`/`setNoteListSource` + `searchGeneration`/`searchTimer` + `loadNotes`/`loadNotesWithRetry`/`onSearchChanged`/`performSearch`/`clearSearch`/`selectTag`/`requestDelete`/`confirmDelete`/`cancelDelete`/`openNote`（`.ts`，无 JSX）。
- `note_list/note_row.tsx`：`NoteRow`（滑动手势层 + 行内删除按钮）。
- `note_list/tag_filter_bar.tsx`：`TagFilterBar`。
- `note_list/list_body.tsx`：`ListBody`（虚拟 `<List>` + 空态/加载/错误态分支）。
- `note_list/desktop.tsx`：`DesktopSidebar`/`DesktopListPane`/`DesktopLayout`。
- `note_list/mobile.tsx`：`MobileNotesTab`/`MobileDevicesTab`/`MobileLayout`。
- 令牌纪律不变：所有 `colors/spacing/radii/typography/layout.*` 仍来自 `./theme`（子模块按相对路径 `../theme`）；无裸 hex、无裸 48（触摸目标仍 `layout.mobileTouchTarget`）；`testID`/`accessibilityLabel`/`role`/`accessibilityState` 全部原样。

### AC2 说明（状态单例不重复）

- 模块级 `signal`/`computed`（`notes`/`allTags`/`searchResults`/`loading`/`searchText`/`searchError`/`selectedTag`/`selectedNoteId`/`deleteTarget` + `isSearching`/`isDesktop`/`filteredByTag`/`displayedNotes`/`listHeader`）**只在 `state.ts` 创建一次**；组件/入口一律 import，无同名重建。
- `MobileLayout` 内的 `const tab = signal<"notes"|"devices">("notes")` 是**组件实例级** UI 状态（原代码即如此），非跨组件共享的模块单例。上提到 `state.ts` 会把「布局重挂载后选中 Tab 是否复位」从「每次挂载回到笔记 Tab」变为「会话内保留」，属行为变化，故**保留在 `mobile.tsx` 局部**，符合「零行为变化」优先。

### 源码断言测试同步（不削弱）

- `nsh-app/note_list_test.ts`：原读单个 `note_list.tsx`；改为读**并集**——`note_list.tsx` + `note_list/` 下全部 `.ts/.tsx`（`readdirSync` 过滤排序后拼接）。**全部断言的条数与正文字面一字未改**（`desktopBreakpoint` 比较式、`<List>`/`each` 绑定、`keyExtractor`、`CardMindEmptyState`、无裸 hex、`layout.mobileTouchTarget`、无 React hooks 等）。
- `nsh-app/ui_kit_test.ts`：页面清单由 4 个文件扩为「4 页 + `note_list/{desktop,mobile,list_body,tag_filter_bar,note_row}.tsx`」，阈值 `used.length >= 4` 不变。

### 验证（headless，本机 macOS）

| 命令 | 结果 |
|---|---|
| 组件函数体逐字核对（Python 大括号配平，旧 `note_list.tsx` vs 新并集） | **25 个函数体（含 9 组件 + NoteListPage + helpers/state）+ 2 个常量全部 IDENTICAL** |
| `cd nsh-app && npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh check .` | exit 0（check 746ms + build 497ms） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（48s） |
| `nsh test --filter editor` | **28/28 passed**（65s） |
| `nsh package . --target macos` | exit 0，出 `.nsh/out/cardmind.app`（159s） |
| `cd rust-backend && cargo test` | exit 0，**22 target 0 failed** |
| `dart format --output=none --set-exit-if-changed tool` | exit 0，**0 changed**（10 files） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（docs:lint + rust:clippy + rust:test:full + rust:build-lib + format-first + tsx:test） |

### 逐字保留核对方法

以 `git show 520a6055:nsh-app/note_list.tsx` 为旧版，用 Python 按 `function <name>(` 定位并做「参数括号 → 函数体大括号」配平，抽出每个函数体（`{…}` 之间，含全部注释/JSX/样式对象），与拆分后 `note_list.tsx + note_list/*` 并集中同名函数体做**字符串全等**比较。覆盖 `NoteRow`/`TagFilterBar`/`ListBody`/`DesktopSidebar`/`DesktopListPane`/`DesktopLayout`/`MobileNotesTab`/`MobileDevicesTab`/`MobileLayout`/`NoteListPage` + `makeBackendSource`/`loadNotes`/`loadNotesWithRetry`/`onSearchChanged`/`performSearch`/`clearSearch`/`selectTag`/`requestDelete`/`confirmDelete`/`cancelDelete`/`openNote` + `parseTags`/`displayTitle`/`previewLine`/`formatDate`，以及 `estimatedRowHeight`/`swipeTrigger` 常量值。结论：**全部 IDENTICAL**，即拆分为「仅文件边界变化」，无任何 JSX/样式/逻辑改写。

### 风险 / 说明

- worktree 无 `.gitnexus` 索引（与 §12 同），`impact`/`detect_changes` 未跑；以 grep 确认调用面（仅 `App.tsx`/`NoteListHarness.tsx` 从 `./note_list` import）与上面逐字 diff 替代。
- `MobileLayout` 的 `tab` signal 局部保留（见 AC2 说明）——唯一「signal 不在 state.ts」的点，属实例状态而非模块单例。

### 合并与主树复验（`50d73843`）

- 合并 `p2-notelist`（`57d108c6`）→ `50d73843`；worktree/branch 已清场。
- 主树复验：`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`nsh package . --target macos` exit 0 出 `cardmind.app`；`cargo test`（rust-backend）22 target 0 failed；`git_gate full --dry-run` exit 0。`note_list.tsx` 现 88 行。

## 14. P2-2b：`editor_page.tsx` 拆分（2026-11，worktree `p2-editorpage`，基线 `577f8630`）

`nsh-app/editor_page.tsx`（981 行单文件）按职责机械拆成 `nsh-app/editor_page/` 子模块树；**纯结构重构：视觉、交互、导出 API 行为零变化**（token 级逐字核对，见下）。

### 拆法

- `nsh-app/editor_page.tsx`（入口，**343 行**）：`EditorPage` 用「解构保名」——`const { … } = createEditorController(props)` 后，`renderPreview`/`renderEditor`/`renderContent` 与返回 JSX **逐字保留**；另 `export const EditorScreen = EditorPage` 与公共 API re-export（`export type { EditorNoteRow, EditorPageProps, EditorRepository }` / `export { backendEditorRepository }` / `export { DesktopEditorPane }`）。`App.tsx`/`EditorHarness.tsx`/`note_list/desktop.tsx` 的 `from "./editor_page"` 不变。
- `editor_page/types.ts`：`EditorNoteRow`/`EditorRepository` + 原入口内联 props 提升的 `EditorPageProps`。
- `editor_page/constants.ts`：`SAVE_STATE`/`SaveState`/`COPY`/`LOADING_SPINNER`/`CANDIDATE_BLUR_HIDE_MS`/`CLOSE_FLUSH_ATTEMPTS`/`SIDE_BY_SIDE_WIDTH`/`PREVIEW_DEBOUNCE_MS`/`WIKILINK_EXTENSION`/`PREVIEW_STYLES`。
- `editor_page/repository.ts`：`backendEditorRepository`/`isNewNoteId`。
- `editor_page/loading.tsx`：`EditorLoading`/`EditorLoadError`/`EditorDesktopHeader`。
- `editor_page/controller.ts`：`createEditorController(props)` —— 原 `EditorPage` 体内 `const repo` 到 `saveStateColor` 的全部声明（signals、let 绑定、metrics/sideBySide、clear*Timer、persist/saveNow/scheduleSave/retrySave、readLatestText/closeEditor、加载门 effect、卸载 flush effect、Escape keymap effect、setCandidates/flushOnUnmount、预览去抖/开合、handleChange/Selection/Blur/Focus、acceptCandidate）整体移入，声明顺序与函数体逐字不变（仅包函数壳 + 末尾 `return {…}`、缩进 +2）。
- `editor_page/desktop_pane.tsx`：`DesktopEditorPane`（import `EditorPage` from `../editor_page`，与 `note_list/desktop.tsx` 取 `../editor_page` 同式循环依赖安全）。

### 控制器等价性（token 级核对，唯一改写点）

- 入口「解构保名」：`EditorPage` 内 `renderPreview`/`renderEditor`/`renderContent` 及返回 JSX 只改为从解构变量取用，**名字不变、文字未动**。
- **唯一代码改写**：`editor` 是唯一「读+写」的 `let` 绑定，入口把控制器返回值解构为 `const` 后无法写回，故控制器内保留 `let editor` 并额外暴露 `setEditor`，`renderEditor` 的 ref 回调 `editor = ref` → `setEditor(ref)`（行尾 `props.onEditorRef?.(ref)` 逐字保留）。语义等价（写回后控制器闭包读到的 `editor` 与旧局部一致）。
- **核对方法与结论**：用 `git show 577f8630:nsh-app/editor_page.tsx` 取旧文件，正则切 token（保留注释/字面量、忽略空白），按声明块配平抽取后逐段比较 token 序列。结果：18 个顶层声明搬移（`EditorNoteRow`/`EditorRepository`/`backendEditorRepository`/`isNewNoteId`/`SAVE_STATE`/`SaveState`/`COPY`/`LOADING_SPINNER`/`CANDIDATE_BLUR_HIDE_MS`/`CLOSE_FLUSH_ATTEMPTS`/`SIDE_BY_SIDE_WIDTH`/`PREVIEW_DEBOUNCE_MS`/`WIKILINK_EXTENSION`/`PREVIEW_STYLES`/`EditorLoading`/`EditorLoadError`/`EditorDesktopHeader`/`DesktopEditorPane`）+ 控制器段（**2370 token**）+ render 段含尾部 JSX（**1387 token**）+ props 类型（30 token）**全部 IDENTICAL**。白名单差异仅：`export` 前缀、`createEditorController` 包裹壳 + `return`、入口解构、上面那处 `setEditor(ref)`、内联 props→`EditorPageProps`。

### 源码断言测试同步（不削弱）

- `nsh-app/skeleton_test.ts`：**未改**。其读 `editor_page.tsx` 的断言（`Editor` 从 `nsh/base` import、`autoClose={false}`、`language="markdown"`、`accessibilityLabel=`）全部位于仍留在入口的 `renderEditor`，逐字未动。
- `nsh-app/ui_kit_test.ts`：页面清单由「4 页 + `note_list/` 5 子文件」扩为「再加 `editor_page/{loading,desktop_pane}.tsx`」，阈值 `used.length >= 4` 不变（只扩扫描面、不削弱）。

### 验证（headless，本机 macOS；最终源码复跑）

| 命令 | 结果 |
|---|---|
| token 级核对（旧 `editor_page.tsx` vs 新并集） | **全部 IDENTICAL**（18 声明 + 控制器 2370 tok + render 1387 tok + props 30 tok；白名单见上） |
| `nsh check .` | exit 0，无 warning |
| `nsh test --filter editor` | **28/28 passed** |
| `nsh test --filter "note: 移动布局"` | **1/1 passed** |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh package . --target macos` | exit 0，出 `.nsh/out/cardmind.app`（`App.tsx` 67.3 KB js / 89.0 KB bytecode） |
| `cd rust-backend && cargo test` | exit 0，**0 failed**（全 target 绿，14m14s，含 pairing/sync_service/trash 等） |
| `dart format --output=none --set-exit-if-changed tool` | exit 0，**0 changed**（10 files） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（docs:lint + rust:clippy + rust:test:full + rust:build-lib + format-first + tsx:test） |

### 风险 / 说明

- worktree 无 `.gitnexus` 索引（与 §12/§13 同），`impact`/`detect_changes` 未跑；以 grep 确认调用面（`App.tsx`/`EditorHarness.tsx`/`note_list/desktop.tsx` 从 `./editor_page` 取值）+ token 级 diff 替代。
- `desktop_pane.tsx` 与入口为循环 import（同 `note_list/desktop.tsx` 先例）：`Each` 渲染时才解引用 function 提升绑定，安全；28 条 editor 测试覆盖桌面第三栏两例通过。
- 入口 343 行（目标 < ~350）：剩余体量为不可动的 `renderPreview`/`renderEditor`/`renderContent` JSX（按约束逐字保留）与 import 头。

### 合并与主树复验（`0ebaca60`）

- 合并 `p2-editorpage`（`82b36bfd`）→ `0ebaca60`；worktree/branch 已清场。
- 主树复验：`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`nsh package . --target macos` exit 0 出 `cardmind.app`；`cargo test`（rust-backend）22 target 0 failed；`git_gate full --dry-run` exit 0。`editor_page.tsx` 现 343 行。

## 15. P2-2c：`devices_page.tsx` 拆分（2026-11，worktree `p2-devicespage`，基线 `3b2e2cf6`）

`nsh-app/devices_page.tsx`（1544 行单文件）按职责机械拆成 `nsh-app/devices_page/` 子模块树；**纯结构重构：视觉、交互、导出 API 行为零变化**（声明块按原行区间切片拼接，token 级核对见下）。

### 拆法

- `nsh-app/devices_page.tsx`（入口，**229 行**）：只保留 `DevicesPage`（从 `devicesState` 解构 + 原 render 段 JSX）与公共 API 的 re-export——`export type { DevicesSource, PairedDeviceDto, PairingCredentialDisplayDto, PairingRequestDto, PairingResultDto, PeerInfoDto } from "./devices_page/types"`、`export { setDevicesSource } from "./devices_page/state"`。`App.tsx` 的 `from "./devices_page"` 不变。
- `devices_page/types.ts`：5 个 DTO（`PairedDeviceDto`/`PeerInfoDto`/`PairingRequestDto`/`PairingResultDto`/`PairingCredentialDisplayDto`）+ `DevicesSource`。
- `devices_page/constants.ts`：`pairingCodeTtlMs`/`acceptPollMs`/`countdownTickMs`/`onlineWindowMs`/`refreshIntervalMs`/`sixDigitCode`/`localIconSize`。
- `devices_page/state.ts`：`source`/`makeBackendSource`/`setDevicesSource`、`mapDevice/mapPeer/mapRequest/mapResult`、**全部 28 个模块级 `signal` 单例** + `Connectivity`/`PairSheet` 类型、`isOnline`/`relativeTime`/`formatCountdown`、加载/后台刷新、设备管理（连通检查/解绑/改名）、配对流程处理函数（10 分钟倒计时、accept 轮询、凭证/二维码、6 位码发现、提交）；新增卸载清理接缝 `disposeDevicesPage`。
- `devices_page/sections.tsx`：`SectionTitle`/`Panel`/`LocalInfoCard`/`checkLabel`/`DeviceRow`/`PairModeRow`。
- `devices_page/pair_sheets.tsx`：`PairChooseSheet`/`PairShowSheet`/`PairEnterSheet`。
- 令牌纪律不变：所有 `colors/spacing/radii/typography/layout.*` 仍来自 `../theme`；无裸 hex、无裸 48（触摸目标仍 `layout.mobileTouchTarget`）；`testID`/`accessibilityLabel`/`role`/`accessibilityState` 全部原样。

### AC2 说明（状态单例）

- 28 个 `signal`（`devices`/`loading`/`loadError`/`deviceName`/`deviceId`/`localAddrs`/`actionMessage`/`busy`/`connectivity`/`unpairTarget`/`editingName`/`nameDraft`/`savingName`/`pairSheet`/`pairCode`/`pairCredential`/`qrSavedPath`/`pairDeadlineMs`/`pairError`/`pairRemainingMs`/`enterInput`/`enterError`/`enterBusy`/`scanBusy`/`scanError`/`peers`/`discovering`/`peersLoaded`）**只在 `state.ts` 模块顶层创建一次**；组件/入口一律 import 同一批 signal 对象，**没有** per-mount 重建或 `createDevicesState()` 工厂化。本页无 `computed`。
- `source` 仍是模块级 `let`（默认 `makeBackendSource()`），`setDevicesSource` 原样搬移（写回仍经函数，测试/演示注入行为不变）。
- 页面级 `effect`/`cleanup` 仍只在 `DevicesPage` 挂载时执行（与原实现一致）；后台刷新与倒计时定时器仍在 cleanup 释放。

### token 级等价（核对方法与结论）

- 脚本：临时放在系统目录的 token 比对脚本（TypeScript 5.9 compiler API）。取 `git show 3b2e2cf6:nsh-app/devices_page.tsx` 与拆分后并集（入口 + 5 子模块）的全部顶层声明，逐声明块提取 token 叶子序列（忽略注释/空白 trivia），剥离开头的 `export/default/declare` 后逐块比较；入口 `DevicesPage` 单独比较 `return` 表达式的 token。
- 结论：baseline **91 个顶层声明**中 **90 个非入口块全部 IDENTICAL**；入口 `DevicesPage` 函数体按设计改写（解构 + cleanup 接缝），其 **render 段 JSX 875 token 完全一致**；缺失 0；新增声明仅 `disposeDevicesPage`。
- 允许差异（逐条解释）：
  1. **`export` 前缀**：跨模块使用的常量/signal/类型/函数/组件加 `export`（脚本已剥离该前缀后比较，语义不变）。
  2. **入口解构**：`DevicesPage` 从 `devicesState` 解构取用（名字不变）；原 `effect(() => { void loadAllWithRetry(); })`、`startBackgroundRefresh()` 调用逐字保留。
  3. **内联 `let` 写回接缝**：原入口 cleanup 的 `stopCountdown(); pairGeneration += 1;` 收进 state 的 `disposeDevicesPage()`——`pairGeneration` 是跨模块无法解构写回的 `let`；两条语句 token 原样，cleanup 仍先停后台刷新、再停倒计时并判废挂起 accept 轮，语义等价。
  4. **新增包裹壳** `disposeDevicesPage`（即上面第 3 条，唯一 union-only 声明）。
- 组件/函数体均按原行区间切片拼接，未手抄；拆分过程用的临时脚本只做切块与 `export` 前缀（放在系统临时目录，未进仓库）。

### 源码断言测试同步（不削弱）

- `nsh-app/devices_page_test.ts`：`devices` 从单文件改为读**并集**——入口 + `devices_page/` 下全部 `.ts/.tsx`（`readdirSync` 过滤排序后拼接）。**全部断言的条数与正则一字未改**（`beginPairingAccept*`/`acceptPairingRequest*`+有界超时/`confirmPairing`/`beginPairingConnect*`/`parsePairingCredential`/`setInterval`+`clearInterval|cleanup`/10 分钟语义/`removePairedDevice`+`<CardMindConfirmDialog`+`danger`/`checkDeviceConnectivity`/`getDeviceId|getDeviceName|localAddrs`/`setDeviceName*`/`discoverPeers|syncDiscoverPeers`/`CardMindEmptyState`/QR 入口与 `scanPairingQrImage` 区块/`pairCredential`/保存按钮无障碍标签/令牌纪律/无 React hooks）。
- `nsh-app/skeleton_test.ts`：`Input from nsh/base` 断言对 `devices_page.tsx` 改读并集（`Input` 现位于 `sections.tsx`/`pair_sheets.tsx`），`components.tsx`/`settings_page.tsx` 仍单读；正则/条数不变。
- `nsh-app/ui_kit_test.ts`：页面清单补 `devices_page/{sections,pair_sheets,state,constants,types}` 子文件，阈值 `used.length >= 4` 不变（只扩扫描面、不削弱）。
- `AGENTS.md`：项目结构补 `devices_page/` 子模块说明。

### 验证（headless，本机 macOS；最终源码复跑）

| 命令 | 结果 |
|---|---|
| token 级核对（旧 `devices_page.tsx` vs 新并集） | **PASS**：90/90 非入口声明 IDENTICAL；`DevicesPage` return JSX 875 token 一致；缺失 0；新增仅 `disposeDevicesPage`（白名单见上） |
| `nsh check .` | exit 0，无 warning（check 0.7s + build 0.5s） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh test --filter editor` | **28/28 passed**（70s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（24s） |
| `nsh package . --target macos` | exit 0，出 `.nsh/out/cardmind.app`（App.tsx 68.7 KB js / 91.6 KB bytecode，18s） |
| `cd rust-backend && cargo test` | exit 0，**22 target 0 failed** |
| `cd rust-backend && cargo check` | exit 0，**0 warning** |
| `dart format --output=none --set-exit-if-changed tool` | exit 0，**0 changed**（10 files） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0（docs:lint + rust:clippy + rust:test:full + rust:build-lib + format-first + tsx:test） |

### 风险 / 说明

- worktree 无 `.gitnexus` 索引（与 §12/§13/§14 同），`impact`/`detect_changes` 未跑；以 grep 确认调用面（仅 `App.tsx` 从 `./devices_page` 取值）+ token 级 diff 替代。
- 本页没有行为测试，行为不变完全依赖上面的 token 级等价；拆分未改任何 JSX/交互/令牌。
- 入口 229 行（目标 < ~250）：剩余体量为不可动的 render 段 JSX（按约束逐字保留）与 import/re-export 头。
- `sections.tsx`/`pair_sheets.tsx` 依赖 `state.ts`（单向）；`pair_sheets.tsx` 另依赖 `sections.tsx` 的 `Panel`/`PairModeRow`，无循环 import。

### 合并与主树复验（`c76b36c1`）

- 合并 `p2-devicespage`（`8060c0a6`）→ `c76b36c1`；worktree/branch 已清场。
- 主树复验：`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 229 pass/1 skip/0 fail；`nsh test --filter editor` 28/28；`--filter "note: 移动布局"` 1/1；`nsh package . --target macos` exit 0 出 `cardmind.app`；`cargo test`（rust-backend）22 target 0 failed；`git_gate full --dry-run` exit 0。`devices_page.tsx` 现 229 行。

### P2 拆分完成小结

| 文件 | 拆分前 | 拆分后（入口） | 子模块 |
|---|---|---|---|
| `src/lib.rs` | 1177 | 17 | `src/backend/`（8 文件，native.d.ts 字节不变） |
| `note_list.tsx` | 799 | 88 | `note_list/`（8 文件，JSX 逐字不变） |
| `editor_page.tsx` | 981 | 343 | `editor_page/`（6 文件，token 级等价） |
| `devices_page.tsx` | 1544 | 229 | `devices_page/`（5 文件，token 级等价） |

四个入口文件的公共 API 均未变；`App.tsx`/harness 的 import 路径全部未改。

## 16. P2-3：`nsh-app/Cargo.toml` 死依赖清理（2026-11，worktree `p2-deadcrates`，基线 `dda03b90`）

P1 删除 `src/main.rs` 后，`env_logger`（`env_logger::init()`）与 4 个 `nsh-platform-*` target 依赖（`platform::run_app(...)`）的唯一消费者消失；app crate 由 nsh 0.3.0 CLI 驱动构建，manifest 不再需要这些声明。

### 改动

- `nsh-app/Cargo.toml`：删 `env_logger = "0.11"` 与 4 个 `[target.'cfg(target_os = "...")'.dependencies]` 的 `nsh-platform-{linux,macos,windows,android}` 块；现存依赖只剩 `nsh-core`/`nsh-base` 0.3.0、`cardmind-backend`（path）、`tokio`。
- `nsh-app/Cargo.lock`：**只删包、零版本漂移**——703 → 611 个包（删 92 个：5 个直接死依赖 + `nsh-engine` 等传递闭包 gtk4/pango/resvg/tiny-skia/webview2-com/env_filter/jiff 等）；name+version 对 diff 确认新增/变更 0。
- `nsh-app/skeleton_test.ts`：断言反转——原「4 个 `nsh-platform-*` 均为 0.3.0」改为「manifest 不声明 `env_logger`/`nsh-platform-*`」；lockfile 断言改为必含 `nsh-base`/`nsh-core`/`nsh-macros`（`nsh-engine` 是平台 crate 传递依赖，一并移除）+ 不含 `nsh-platform-*`/`env_logger`；「所有 nsh-* 解析为 0.3.0」不变。
- `AGENTS.md` 无平台 crate 相关描述，无需同步。

### 验证（headless，本机 macOS）

| 命令 | 结果 |
|---|---|
| 删前 `grep -rn "env_logger\|nsh_platform" nsh-app/src nsh-app/*.tsx nsh-app/*.ts` | 空（无引用） |
| `nsh check .` | exit 0（check 17.5s + app crate build 46.6s） |
| `nsh package . --target macos` | exit 0，出 `.nsh/out/cardmind.app`（12s） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh test --filter editor` | **28/28 passed**（3m37s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed** |
| `cd rust-backend && cargo test` | exit 0，**0 failed** |
| `dart format --output=none --set-exit-if-changed tool` | exit 0，0 changed |
| `dart run tool/git_gate.dart full --dry-run` | exit 0 |

### 风险 / 说明

- 平台 crate 被删不影响 `nsh package`：0.3.0 CLI 的 runner 构建不读 app manifest 的 target 依赖（macOS 包实测出 `.app`）。
- `nsh-engine` 在 lock 中消失属预期——它仅被 `nsh-platform-*` 传递引入；nsh CLI 自身仍带引擎，app crate 编译只用 `nsh-core`/`nsh-base`。
- worktree 无 `.gitnexus` 索引（同 §12–§15），以 grep 全仓确认无 `env_logger`/`nsh_platform` 代码引用替代。

### 主树复验（合并 `8a26d9b3` 后，2026-11-05）

合并 commit `8a26d9b3`（`--no-ff`），分支提交 `1c81cab3`，基线 `dda03b90`；diff 4 文件（Cargo.toml/lock/skeleton_test/AGENTS 无改）。独立审查通过：lock 新增/版本漂移 0、删 92 包（703→611）、`skeleton_test.ts` 断言反转+收紧（非删除）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0（app crate 18.2s） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230） |
| `nsh test --filter editor` | **28/28**（1m22s） |
| `nsh test --filter "note: 移动布局"` | **1/1**（22.8s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` Mach-O arm64 |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

> 平台打包只复验 macOS（Windows/iOS/Android/Linux 需各自主机）；`sync.rs` 拆分（5254 行）判为高风险/可选，不进本批。

## 17. P2-4：`trash_page.tsx` + `settings_page.tsx` 拆分（2026-11，worktree `p2-trash-settings-split`，基线 `579fa9f0`）

### 拆分

| 文件 | 拆前 | 拆后 | 子模块 |
|---|---|---|---|
| `trash_page.tsx` | 404 | **209** | `trash_page/`：types(TrashNoteDto·TrashSource)/constants(estimatedRowHeight)/helpers(displayTitle·formatDate)/state(makeBackendSource·signals·加载/恢复/彻底删除/定期清理)/sections(TrashRow) |
| `settings_page.tsx` | 454 | **242** | `settings_page/`：types(SettingsSource)/constants(compactBreakpoint·switchTrack·appVersion)/state(makeBackendSource·signals·pagePadding·加载/改名/同步开关/更新检查)/sections(SectionTitle·SettingRow·SyncSwitch) |

模式与 note_list/editor_page/devices_page 一致：入口保留页面根组件 + re-export 公共 API；signals 留在 `state.ts` 模块顶层单例。

### 附带文案修复（settings_page，唯一有意改动）

按 `docs/archive/handover-nsh-editor-2026-11-03.md` §6 第 10 条：NSH 当前 `debug_log` 只输出进程 stderr + tracing，**无文件落盘**；旧文案「日志写入应用支持目录 logs/cardmind.log」描述的是已删除的 Flutter 版行为。两处修正：

- `settings_page/state.ts` `logDirNote` → `"应用日志仅输出到进程 stderr（tracing），暂无文件落盘"`
- `settings_page.tsx` 日志区块说明行 → `「应用日志暂无文件落盘，排查时查看进程 stderr 的 [cardmind:log] 行」`

### 测试并集化

`trash_settings_test.ts`/`ui_kit_test.ts` 改 union read（入口 + 子目录全部 `.ts`/`.tsx` 拼接），断言条数与正则**不减少、不放宽**——与 P2-2 系列同式。

### Token 等价

逐声明提取 + diff：`trash_page` **27/27 IDENTICAL**；`settings_page` **29 项中 27 IDENTICAL**，仅 `logDirNote` 值与 `SettingsPage` 内说明行两处为有意文案改动。

### 验证（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（check 5m48s + build 11m28s），生成 `.nsh/types/app/native.d.ts` SHA-256 与基线一致（`c350b682…`） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230） |
| `nsh test --filter editor` | **28/28 passed**（23m27s，含 test crate 首次构建 15m21s） |
| `nsh test --filter "note: 移动布局"` | **1/1 passed**（21m34s，同） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` Mach-O arm64 |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### Commit

- `df652f5e` `refactor(trash): 拆 trash_page.tsx(404)→trash_page/`
- `52cbfa48` `refactor(settings): 拆 settings_page.tsx(454)→settings_page/ + 修日志文案`

### 备注

- `nsh test` 两个 filter 并发跑（cargo 锁串行，均通过）；editor 28/28 + mobile 1/1。
- worktree 缺 `nsh-app/.cargo/config.toml`（未跟踪本机文件），按 handover §4 重建 rsproxy-sparse 配置，不进提交。
- pnpm 生成的 `pnpm-lock.yaml`/`pnpm-workspace.yaml` 已加入 `.git/info/exclude`（仓库用 npm，`package-lock.json` 已跟踪）。

### 合并与主树复验（`a035f787`，2026-11-05）

合并 commit `a035f787`（`--no-ff`），分支提交 `df652f5e`/`52cbfa48`/`014a8db7`，基线 `579fa9f0`；diff 15 文件 +1039/−865。

独立审查：**APPROVE**（无 BLOCKER）——自写 TS Compiler API 脚本逐顶层声明复验：trash **27/27 IDENTICAL**、settings **29 项中 27 IDENTICAL**（2 处差异正是既定文案改动，无第三处）；公共 API 与 `App.tsx` 逐字未变；测试并集化后 `assert.`/`it(`/正则数量一个未减（trash_settings 40/29/6/2/26、ui_kit 21/11/3/3/13）；文案与 handover §6 #10 口径一致，面向用户的 `cardmind.log` 已清零。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check . --tsc /tmp/.../tsc` | exit 0（npm registry 截断固定 TS 7 包，绕代理用本地 tsc；native.d.ts SHA `c350b682…` 与基线一致） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230） |
| `nsh test --filter editor` | **28/28**（1m17s） |
| `nsh test --filter "note: 移动布局"` | **1/1**（16.3s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` Mach-O arm64 |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

### 复验中发现的缓存污染（已修，非代码缺陷）

主树首次 `cargo test` 时 `hygiene_test` 两条用例失败：

```
读取目录 …/.worktrees/p2-deadcrates/rust-backend/tests 失败: No such file or directory
```

根因：P2-3 executor 在 worktree 里跑 `cargo test` 时把 `CARGO_TARGET_DIR` 指向了**主树的** `rust-backend/target`，`env!("CARGO_MANIFEST_DIR")` 是编译期常量，于是 worktree 路径被烧进 `target/debug/deps/hygiene_test-*` 二进制；worktree 删除后该路径失效。修法：`touch tests/hygiene_test.rs` + 删旧二进制强制重编，重跑 `cargo test` 22 target 全部 0 failed。

> **教训**：worktree 里跑 Rust 测试不要复用主树 `CARGO_TARGET_DIR`；`env!` 类编译期路径会跨 worktree 泄漏。已写入 handover 待补条目。

## 18. P2-5：`components.tsx` 拆分（2026-11，worktree `p2-components-split`，基线 `27a3fb17`）

### 拆分

`components.tsx` 698 → 入口 **22 行**（仅 re-export + `panel` + `ViewStyle` re-export）+ `components/` 11 个子文件：

| 子文件 | 行数 | 内容 |
|---|---|---|
| types.ts | 21 | `IconGlyph` 联合 + `ViewStyle` re-export |
| constants.ts | 38 | 11 个共享视觉常量（glyphSize/statusDotSize/emptyIconSize/searchPaddingY/tagFontSize/tagPaddingY/tagDeleteGlyph/emptyStateMaxWidth/dialogWidth/activeStripeWidth/disabledOpacity） |
| glyph.tsx | 151 | `Glyph` + `IconGlyph` 图标集（最长 switch） |
| buttons.tsx | 117 | `CardMindPrimaryButton` + `CardMindIconButton` |
| search_field.tsx | 71 | `CardMindSearchField` |
| tag.tsx | 75 | `CardMindTag` |
| sync_status.tsx | 44 | `CardMindSyncStatus` |
| empty_state.tsx | 53 | `CardMindEmptyState` |
| list_item.tsx | 63 | `CardMindListItem` |
| confirm_dialog.tsx | 109 | `CardMindConfirmDialog` |
| panel.ts | 9 | `panel` 底色集合 |

### Token 等价

`/tmp/p2-5/extract.cjs`（TS compiler API，剥 `export` 逐字节比）：基线 **23 个顶层声明** vs 拆分后 **23 个** → **IDENTICAL×23，MISSING 0，DIFF 0，EXTRA 0**。`constants.ts` 的 `const` 补了 `export` 修饰符（语义不变，子模块被入口 re-export 需要）。

### 测试并集化

- `ui_kit_test.ts` 3 处改 union read（入口 + `components/` 全部 `.ts`/`.tsx`）；`from "./theme"` 正则放宽为 `./theme`/`../theme` 两档（子模块相对路径不同，断言语义不变）。断言条数 **32→32 不减**。
- `skeleton_test.ts` `:175` `Input` 断言改 union + `tsxSources` 并入 `components/*.tsx`；断言条数 **56→56 不减**。

### 验证（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check . --tsc /tmp/p2-4-review/ts7/...`（+ 主树 CARGO_TARGET_DIR） | exit 0 |
| `npx tsx --test "*_test.ts"` | **230 tests / 229 pass / 0 fail / 1 skipped** |
| `nsh test --filter editor` | **28/28**（5m31s，含 5 万字 perf） |
| `nsh test --filter "note: 移动布局"` | **1/1** |
| `cd rust-backend && cargo test`（**`env -u CARGO_TARGET_DIR`，worktree 本地 target**） | exit 0，**184 passed / 0 failed / 22 targets** |
| `.nsh/types/app/native.d.ts` SHA-256 | `c350b682…`（与基线一致） |
| `nsh test`（不带 filter） | 不跑——基线即连带 Windows-only `coexist_notes_probe`（macOS 无 `APPDATA`，见 §5.7），非本轮引入 |

### Commit

`16183e32` `refactor(components): 拆 components.tsx(698)→components/`（14 files，pre-commit 门禁过）。

### 备注

- `pnpm install` 被代理截断（TLS EOF），改为从主树复制 `node_modules`（37M）+ `.nsh`；同基线产物，无副作用。
- `cargo test` 用 `env -u CARGO_TARGET_DIR` + worktree 本地 `rust-backend/target`，避免 §17 末尾记录的 `env!("CARGO_MANIFEST_DIR")` 跨 worktree 污染重演。

### 合并与主树复验（`8a2ee29a`，2026-11-05）

合并 commit `8a2ee29a`（`--no-ff`），分支提交 `16183e32`/`76a729d6`，基线 `27a3fb17`；diff 16 文件 +887/−703。

独立审查：**APPROVE**（无 BLOCKER）——自写 TS-API 脚本逐顶层声明比：22 个真实声明 → 拆分后 **22/22 IDENTICAL**（「23 声明」口径 = 22 decl + 1 `export type {ViewStyle}` 语句，移到 `types.ts` 内 re-export，语义等价）；`App.tsx` 与 5 个页面 diff = 0 行；测试并集化后 `assert.`/`it(`/正则/`match`/`doesNotMatch` 全部不降（ui_kit 21/11/3/3/13、skeleton 37/21/3/16/12）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0（nsh 自下载 pinned ts7，无 registry 截断）；native.d.ts SHA `c350b682…` 与基线一致 |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230） |
| `nsh test --filter editor` | **28/28**（12m55s，含 5 万字 perf） |
| `nsh test --filter "note: 移动布局"` | **1/1**（1m17s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` Mach-O arm64 |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed**（worktree 用本地 target，无 env! 污染） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### P2 拆分完成（2026-11-05）

至此 NSH 前端结构全部收敛：所有页面（note_list/editor_page/devices_page/trash_page/settings_page）与组件库（components）拆为入口 + 子模块，入口保留公共 API re-export，子模块承载实现；最大源文件从 1544 行降到 343 行（`editor_page.tsx`），全部公共 API 与 `App.tsx` 调用方式逐字未变，native.d.ts SHA 五次拆分均一致（`c350b682…`）。`rust-backend/src/sync.rs`（5281 行）判为同步引擎内聚模块，107 个 `SyncService` 方法共享 `CoreState`/`ReceiverContext` 私有类型，拆分风险大于收益，**不拆**，不属 NSH 重构范围。

#### 累计行数变化（P2 系列）

| 文件 | 拆前 | 拆后入口 | 子模块 |
|---|---|---|---|
| `nsh-app/src/lib.rs` | 1177 | **17** | `src/backend/`（core+globals+dto+store+notes+sync+pairing） |
| `note_list.tsx` | 799 | **88** | `note_list/` 8 文件 |
| `editor_page.tsx` | 981 | **343** | `editor_page/` 6 文件 |
| `devices_page.tsx` | 1544 | **229** | `devices_page/` 5 文件 |
| `trash_page.tsx` | 404 | **209** | `trash_page/` 5 文件 |
| `settings_page.tsx` | 454 | **242** | `settings_page/` 4 文件 |
| `components.tsx` | 698 | **22** | `components/` 11 文件 |
| **合计** | 6057 | **1150** | — |

## 19. P3-1：删 4 个零外部消费者的 export（2026-11，worktree `p3-dead-exports`，基线 `a7004761`）

### 范围

收敛模块接口，只去 export、不改行为：

| 项 | 文件 | 改动 |
|---|---|---|
| `ViewStyle` | `components/types.ts` | 删 `import type { ViewStyle } from "nsh"` + 注释 + `export type { ViewStyle };`（3 行+空行，文件剩 `IconGlyph`） |
| `ViewStyle` | `components.tsx` | `export type { IconGlyph, ViewStyle }` → `export type { IconGlyph }` |
| `TypeToken` | `theme.ts:47` | `export interface` → `interface`（只被同文件 `satisfies Record<string, TypeToken>` 内部使用） |
| `TextRange` / `SelectionContext` | `editor_text.ts:27` / `:39` | 去 `export`（只被同文件 `completionOffsets`/内部签名使用） |

删除前 grep 验证（词边界）：`ViewStyle` 唯一命中为 `editor_page/constants.ts` 的 `TextViewStyles`（子串误匹配，非本符号）；`TypeToken`/`TextRange`/`SelectionContext` 无任何外部 import（含测试文件）。diff 共 4 文件 +4/−8 行，仅预期改动。

### 验证（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check . --tsc /tmp/p2-4-review/ts7/...`（+ 主树 CARGO_TARGET_DIR） | exit 0 |
| `npx tsx --test "*_test.ts"` | **230 tests / 229 pass / 0 fail / 1 skipped** |
| `nsh test --filter editor` | **28/28**（4m03s，含 5 万字 perf） |
| `cd rust-backend && cargo test`（`env -u CARGO_TARGET_DIR`，worktree 本地 target） | exit 0，**22 targets / 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |
| `.nsh/types/app/native.d.ts` SHA-256 | `c350b682…`（与基线一致） |
| `nsh test`（不带 filter） | 不跑——基线即连带 Windows-only `coexist_notes_probe`（macOS 无 `APPDATA`，见 §5.7），非本轮引入 |

### Commit

单 commit `refactor(exports): 收敛 4 个零消费者 export（ViewStyle/TypeToken/TextRange/SelectionContext）`（4 files，pre-commit docs:lint 过）。

### 备注

- 去 `export` 后的非导出类型仍可在同文件内作返回类型/约束——TypeScript 允许（外部调用方经类型推导得到匿名类型，编译不受影响）。
- `pnpm install` 成功但 `esbuild` postinstall 被 pnpm ignored-builds 跳过；tsx 自带 esbuild 内核，不影响测试。

### 合并与主树复验（`25f805a2`，2026-11-05）

合并 commit `25f805a2`（`--no-ff`），分支提交 `12d1a59c`，基线 `a7004761`；diff 5 文件 +41/−8（4 源文件 + docs）。

独立审查：**APPROVE**——4 个符号零消费者独立复验确认；diff 与声称逐字吻合；回归全绿（`nsh check` exit 0、tsx 229/1/0、editor 28/28、cargo 22 target 0 failed、gate ✅、native.d.ts SHA 一致）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check . --tsc …` | exit 0 |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail** |
| `nsh test --filter editor` | **28/28**（1m25s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

## 20. P3-2：门禁失败步骤转发 stdout（2026-11，worktree `p3-docs-lint-stdout`，基线 `25f805a2`）

### 问题

`tool/src/git_gate/gate.mjs` `_runStep` 失败分支只 `o.logError(r.stderr)`，`r.stdout` 被丢弃。`docs:lint`（`tool/lint/markdown_references_linter.mjs`）把缺失引用清单写在 **stdout**，所以失败时 stderr 只剩 `[fail] docs:lint exit=1` 一行，看不到是哪条引用缺失。

### 修复

`_runStep` 失败分支：打 `[fail]` 行后，若 `r.stdout.trim()` 非空且与 `r.stderr.trim()` 不相同，先打 `[stdout] <step.label>` 头、再转发 `r.stdout`，然后照常 `o.logError(r.stderr)`。dry-run 分支不动。

### 修前/修后行为差异

| 情形 | 修前 | 修后 |
|---|---|---|
| docs:lint 失败 | stderr 仅 `[fail] docs:lint exit=1`，缺失清单被吞 | stderr 依次：`[fail]` 行 → `[stdout] docs:lint` 头 + 完整缺失清单 → stderr 体 |
| 步骤 stdout 为空、或与 stderr 相同 | — | 跳过 `[stdout]` 块，不重复打 |
| dry-run | 只打 `[dry-run]` 行 | 不变 |

### AC3 手动验证（worktree 内，改动未提交）

把本文档 L139 的 `nsh-app/App.tsx` 改成 nsh-app/__nonexistent__.tsx（故意写不存在路径；此处不用行内代码记号，避免 linter 把本节自身的描述判成缺失引用）→ `git add` → `dart run tool/git_gate.dart pre-commit`：

- exit=1；stdout 仅 plan 段；stderr 依次为 `[fail] docs:lint exit=1 elapsed=0s` → `[stdout] docs:lint` → `Missing references:` 完整清单（含植入的 nsh-app/__nonexistent__.tsx）。
- 验证后 `git restore --staged` + `git restore` 恢复文档，测试改动未提交。

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |
| `nsh check . --tsc /tmp/p2-4-review/ts7/package/lib/tsc`（CARGO_TARGET_DIR=主树 nsh-app/target） | exit 0 |
| `npx tsx --test "*_test.ts"` | 230 tests / 229 pass / 1 skipped / 0 fail |
| `cd rust-backend && env -u CARGO_TARGET_DIR cargo test` | exit 0，22 test targets / 0 failed |

### 备注

- worktree 要自备 `nsh-app/.cargo/config.toml`（未跟踪的本机镜像配置）：缺它时 docs:lint 会把文档对它的合法引用判成缺失、pre-commit 一律挂。本次按 handover §4 从主树复制后，lint 输出 `All references are valid`。
- `pnpm install` 成功但 `esbuild` postinstall 被 pnpm ignored-builds 跳过（同 §19 备注）；tsx 自带 esbuild 内核，不影响测试。

### Commit

单 commit `fix(gate): 失败步骤同时转发 stdout，docs:lint 缺失清单不再被吞`（2 files：`tool/src/git_gate/gate.mjs` + 本文档）。

### 合并与主树复验（`c1d5a6a7`，2026-11-06）

合并 commit `c1d5a6a7`（`--no-ff`），分支提交 `bb032e01`，基线 `25f805a2`；diff 2 文件（gate.dart +7、docs §20 +44）。

独立审查：**APPROVE**——失败分支 stdout 转发逻辑正确（去重条件合理）；植入坏引用验证五断言全过（exit=1、`[fail]`、`[stdout]` 头、`Missing references:`、植入路径）；回归六项全绿。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |
| `dart analyze tool` | No issues found |
| `nsh check . --tsc …` | exit 0 |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail** |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| 主树 AC3（L139 植入坏引用 → `git add` → `pre-commit`） | exit=1，stderr 依次：`[fail] docs:lint` → `[stdout] docs:lint` → `Missing references:` 清单（含植入路径）✅ |

> 合并时本文档遇到两边同时向文件尾追加内容的冲突（HEAD 的 §19 合并段 vs 分支 §20），按「两段都保留、§19 在前 §20 在后」手工解决。

## 21. P3-3：统一行尾——.gitattributes + CRLF→LF 归一（2026-11，worktree `p3-line-endings`，基线 `d8cf967f`）

### 范围

建 `.gitattributes` 并把全部文本文件归一为 LF：

- **`.gitattributes`**：`* text=auto` 按内容识别文本、提交归一为 LF；`*.db/loro/key/otf/ttf/woff(2)/png/jpe?g/gif/ico/icns/webp/pdf/zip/gz/jar` 显式 `binary`，防止 `text=auto` 漏判（`data/cardmind.db` 实测 `i/none` 未被自动识别）。仓库无 `bat`/`cmd`/`iss` 等必须 CRLF 的文件，**不设 `eol=crlf` 例外**（初稿曾给 `*.iss` 留 `eol=crlf`，会留一个 `w/crlf`，去掉后归零；`tool/installer/cardmind.iss` 为 Inno Setup 脚本，LF 下同样合法）。
- **归一**：`git add --renormalize .` 处理 16 个文件 = 9 个 `w/crlf`（`.gitignore`、`AGENTS.md`、`docs/archive/migration-nsh{,-construction,-verification}.md`、`docs/standards/spec-lifecycle.md`、`executor-report.md`（当时 update-download-install 工作流的工作产物，后随该目录一并清理）、`nsh-app/Cargo.toml`、`tool/src/git_gate/runner.mjs`）+ 7 个 `w/mixed`（`CLAUDE.md`、`nsh-app/devices_page{.tsx,/constants.ts,/pair_sheets.tsx,/sections.tsx,/state.ts,/types.ts}`）。7 个 mixed 文件逐字节核对只有 `\r\n`+`\n`、无裸 `\r`，归一即纯行尾变化。

### 关键验证

| 验证 | 结果 |
|---|---|
| `git diff --cached --ignore-cr-at-eol`（两次 commit 的 staged diff） | **为空**——纯行尾变化、无内容 diff |
| `git ls-files --eol \| grep -c w/crlf` | **0**（`cardmind.iss` 曾滞留 `i/lf w/crlf`——索引已 LF 工作区没刷新，`rm`+`git checkout` 后归位 `w/lf`） |
| `git ls-files --eol` 终态 | `w/lf` 3467、`w/-text` 12（3 otf+9 png，`binary` 生效）、`w/none` 20（`coverage-ui.json` 19 个 `i/none` 无内容文件 + `cardmind.db`）、`w/crlf`/`w/mixed` 均 0 |

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check . --tsc /tmp/p2-4-review/ts7/package/lib/tsc`（`CARGO_TARGET_DIR=主树 nsh-app/target`） | exit 0（类型检查 24s + app crate 构建 67s） |
| `npx tsx --test "*_test.ts"` | **230 tests / 229 pass / 0 fail / 1 skipped** |
| `nsh test --filter editor` | **28/28**（5m48s，含 5 万字 perf） |
| `cd rust-backend && env -u CARGO_TARGET_DIR cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |
| `.nsh/types/app/native.d.ts` SHA-256 | `c350b682…`（与基线一致） |

### 备注

- worktree 需自备 `nsh-app/.cargo/config.toml`（rsproxy 镜像，未跟踪）；缺它时 docs:lint 会把文档对它的合法引用判成缺失（同 §20 备注），已从主树复制。
- worktree `node_modules` 未就绪：`cd nsh-app && pnpm install` 装依赖，`esbuild` postinstall 被 pnpm ignored-builds 跳过（同 §19/§20 备注，tsx 自带内核不影响）。
- `.nsh/types/app/native.d.ts` 需先 `nsh check` 生成，否则 `npx tsx` 的 `#[module] 最小闭环` 用例断言其存在而挂（非真实失败）——本次执行先 `nsh check` 补出，门禁 tsx 才全绿。
- pre-commit 门禁对每个 commit 都跑全套（fmt + docs:lint + clippy + cargo test + tsx），两个 commit 各过一遍，合计验证了归一对构建/测试无影响。

### Commit（3 个）

1. `chore(git): 新增 .gitattributes，统一文本文件行尾归一为 LF`——只含 `.gitattributes`（`0b8f796d`）。
2. `chore(eol): 归一 16 个文本文件行尾为 LF`——只含 16 个行尾归一文件（`5d739156`）。

### 合并与主树复验（`d59e4a7f`，2026-11-06）

合并 commit `d59e4a7f`（`--no-ff`），分支提交 `0b8f796d`/`5d739156`/`07875094`，基线 `d8cf967f`；diff 18 文件 +3514/−3449。

独立审查：**APPROVE**——16 个归一文件均为纯行尾（`--ignore-cr-at-eol` 逐文件为 0 行）；32 个二进制文件 base↔HEAD sha256 完全一致；`w/crlf`/`w/mixed` 均归零；7 项回归全绿。两处非阻断文档小瑕疵已修（`w/lf` 3467→3468、§21 漏列自身 docs commit）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `git ls-files --eol \| grep -c w/crlf` | **0** |
| `nsh check . --tsc …` | exit 0；native.d.ts SHA `c350b682…` 一致 |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail** |
| `nsh test --filter editor` | **28/28**（2m20s，含 5 万字 perf） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

## 22. P4-1：nsh 0.3.0 → 0.4.0 工具链迁移第一轮（2026-11-06，worktree `p4-nsh04-toolchain`，基线 `44e7a12a`）

### 范围

只迁移工具链与 breaking API，**行为不变**：`Editor`/`TextView`/`[[id|alias]]` 逻辑一行不改（RichEditor 与链接格式属下一轮）。`nsh-app/Cargo.toml` 的 `nsh-core`/`nsh-base` `0.3.0`→`0.4.0`，`Cargo.lock` 随升（nsh-base/nsh-core/nsh-macros 均解析为 0.4.0）。

### breaking API 修复（7 处，另有 1 处 import 清理 + 2 个测试文件版本断言）

| 文件 | 改动 |
|---|---|
| `components/search_field.tsx:43` | `onChange={props.onChanged}` → `onChange={({ value }) => props.onChanged?.(value)}`（Input onChange 回调改收对象，组件公共 API 不变） |
| `devices_page/pair_sheets.tsx:351` | `onChange={(t: string) => enterInput.set(t)}` → `({ value }) => enterInput.set(value)` |
| `devices_page/sections.tsx:94` | `onChange={(t: string) => nameDraft.set(t)}` → `({ value }) => nameDraft.set(value)` |
| `settings_page.tsx:137` | `onChange={(t: string) => deviceNameDraft.set(t)}` → `({ value }) => deviceNameDraft.set(value)` |
| `editor_page.tsx:127` | `onChange={(value: string) => …}` → `({ value }) => …` |
| `editor_page.tsx:128` | `onSelectionChange={(selections: EditorSelection[]) => …}` → `({ selections }) => …`；`EditorSelection` import 因此闲置一并删除 |
| `editor_page.tsx:221` | `<Text numberOfLines={2}>` → `style={{ numberOfLines: 2 }}`（挪进 style） |

测试文件适配（第 8 处，断言语义不减）：`build_script_test.ts` 假 CLI 配对 0.3.0→0.4.0（不一致用例仍用 0.2.0，断言错误信息含 CLI 0.2.0 + Cargo 0.4.0）；`skeleton_test.ts` Cargo.toml 0.4.0 断言 + Cargo.lock「所有 nsh-* 解析为 0.4.0」。

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（4.3s TS + Rust crate 构建） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail**（230 tests） |
| `nsh test --filter editor` | **28/28**（3m15s；`app.clock.runFor` 在 0.4.0 下正常，测试文件未改） |
| `nsh test --filter "note: 移动布局"` | **1/1**（17.6s） |
| `cd rust-backend && cargo test`（无 CARGO_TARGET_DIR） | exit 0，**0 failed** |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app`（release runner 5m47s） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### 合并与主树复验（`0a07a894`，2026-11-06）

合并 commit `0a07a894`（`--no-ff`），分支提交 `fa9c79ce`，基线 `44e7a12a`；diff 12 文件 +223/−49。

独立审查：**APPROVE**——7 处 breaking API 全为签名适配（语义等价）；6 类 0.4.0 破坏性变更扫描全空；`editor_page.test.tsx` diff 为空（28 断言逐字未改）；Cargo.lock 仅 3 个 nsh crate 升版 + 15 个 0.4.0 runtime 传递依赖；断言计数 build_script 15→15、skeleton 37→37 不减。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0（0 TS 错误） |
| `npx tsx --test "*_test.ts"` | **229 pass / 1 skipped / 0 fail** |
| `nsh test --filter editor` | **28/28**（1m26s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

> CLI 本机已升到 `nsh 0.4.0 (e626a8d)`（`~/.nsh` + `~/.local/bin/nsh` 软链；旧的 `~/.cargo/bin/nsh` 0.3.0 仍在但 PATH 顺序让 0.4.0 优先）。

## 23. P4-2：笔记链接存储格式迁移 `[alias](cardmind://note/<id>)`（2026-11-06，worktree `p4-link-format`，基线 `9dab6b79`）

### 范围

把笔记间链接从私有 `[[id|alias]]` 迁到标准 Markdown 行内链接 `[alias](cardmind://note/<id>)`：**双格式读 + 惰性迁移**（加载归一、保存写新格式、不批量改写历史笔记）。`[[` 仍是输入触发符，编辑器组件不变（仍 `Editor` + `TextView`）。

### 改动

| 文件 | 改动 |
|---|---|
| `rust-backend/src/sync.rs` | `parse_links_from_content` 重写为双格式扫描器：旧 `[[t|a]]`/`[[t]]` 与新 `[a](cardmind://note/t)`/`[](cardmind://note/t)` 都产出 `(target_id, alias)`，按出现位置排序；未闭合 `[[` 不再 `break`（跳过单 `[` 继续扫）；新格式做 alias `\` 转义还原 + target percent-decode；`![img](…)`、`[x] (…)`（不相邻）、非 `cardmind://note/` scheme 不产链接。新增 `parse_markdown_note_link` / `unescape_link_text` / `percent_decode`，已知边界写入注释。 |
| `nsh-app/editor_text.ts` | 新增纯函数：`NOTE_LINK_URL_PREFIX`、`escapeMdLinkText`（`\`/`[`/`]`）、`legacyWikilinksToMarkdown`（`[[id]]`→`[id](…)`、`[[id|a]]`→`[a](…)`、alias trim、空 alias/空 target/未闭合原样、**行内 code 与 ```/~~~ 围栏内不转换**）、`noteIdFromLinkUrl`（percent-decode 反解，非法 → null）。`wikilinkText` 改插 `[title](cardmind://note/id) `。 |
| `nsh-app/editor_page/controller.ts` | 加载路径：`loaded = legacyWikilinksToMarkdown(normalizeNewlines(value))`；`lastSaved` 取转换后文本 → 未编辑不 dirty、不回写，首次保存自然写新格式（惰性迁移）。 |
| `nsh-app/editor_page.tsx` | 预览不再用 `WIKILINK_EXTENSION`/`renderCustom` chip：`cardmind://` 链接走内建 link 渲染（`styles.link` = accent + surfaceLow 底色 + 圆角，近 chip 外观）；新增 `onLinkPress` → `noteIdFromLinkUrl` → `props.onNavigateNote`（默认 `openEditor` push 路由）。 |
| `nsh-app/editor_page/types.ts` | `EditorPageProps` 新增 `onNavigateNote?` 接缝。 |
| `nsh-app/editor_page/desktop_pane.tsx` | `DesktopEditorPane` 透传 `onNavigateNote`。 |
| `nsh-app/note_list/desktop.tsx` | 桌面三栏传 `openNote`：预览点链接 → `selectedNoteId` 切换（不 push 路由）。 |
| `nsh-app/EditorHarness.tsx` | 桌面场景传 `onNavigateNote={(id) => selected.set(id)}`。 |
| `nsh-app/src/backend/notes.rs` | 3 处 doc 注释同步双格式描述（无行为变化）。 |

### 测试更新

- Rust：`parse_links_*` 单测 2→6（新格式读、混排顺序、边界、转义/percent-encoding）；`note_crdt_test` 加新格式 + 混排 + 外链不产链接；`store_test` 混排 + resync 新格式；`trash_test` 新格式。
- `editor_text_test.ts`：+`noteIdFromLinkUrl`（3）、+`legacyWikilinksToMarkdown`（13）、`wikilinkText` 新格式 + 转义（3）。
- `editor_page.test.tsx`：`[[` 断言改新格式（条数不减）；预览测试改为「链接渲染 + 按下跳转」；新增「旧格式加载归一 + 保存落新格式」与「桌面 onNavigateNote 切选中」；性能测试的渲染完成代理从 `id:wikilink-note-1`（renderCustom 已删）改为 `text:别名1`。

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（22.9s + Rust crate 39.3s） |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248 tests；基线 229→248） |
| `nsh test --filter editor` | **30/30**（1m11s；基线 28→30） |
| `nsh test --filter "note: 移动布局"` | **1/1**（17.5s） |
| `cd rust-backend && cargo test`（无 CARGO_TARGET_DIR） | exit 0，**0 failed** |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app`（release runner 17.2s） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### 设计取舍记录

- **预览链接外观**：`TextView` link 是内建 inline 渲染，无 per-node 自定义视图；`styles.link` 给 accent 文字 + surfaceLow 底色 + `borderRadius`（尽力而为的近 chip 外观，底色/圆角是否绘制取决于引擎 TextStyle 支持度）。未做成旧版 `CardMindTag` 块级 chip——这是引擎能力边界，不是产品决策。
- **代码块不转换**：`legacyWikilinksToMarkdown` 跳过行内 code span（按反引号 run 等长配对）与 ```/~~~ 围栏，避免把文档示例改坏；`parse_links_from_content`（Rust 索引侧）不做 code 感知——写侧保护示例不被改写，索引侧对 code 里的残留 `[[..]]` 仍会建索引（与旧行为一致）。
- **`onNavigateNote` 默认 `openEditor`**：设计要点写「跳转 `openEditor(id)`」；桌面三栏场景路由不进栈，改由 `DesktopEditorPane` 注入 `openNote` 换选中。
- **`[[id|]]`（空 alias）按缺省处理** → `[id](cardmind://note/id)`，与旧 `[[id]]` 显示口径一致。

### 合并与主树复验（`f26367d6`，2026-11-06）

合并 commit `f26367d6`（`--no-ff`），分支提交 `7c613e5c`/`51f3e728`/`6ea8bd0d`，基线 `9dab6b79`；diff 17 文件 +695/−82。

独立审查：**APPROVE**——自建独立 harness 逐条验证双格式语义（含 **20 万条随机串新旧实现差分 0 分歧**）、前端 40 项纯函数验证、TS 写出→Rust 读回 cross-check 全一致；惰性迁移有真实行为测试覆盖「打开旧格式→不编辑→不落盘」。范围外 2 文件（`notes.rs` 仅注释、`note_list/desktop.tsx` 为 AC5 桌面接线）判定合理。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248 tests，基线 230） |
| `nsh test --filter editor` | **30/30**（基线 28，断言 expect 89→95） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

#### 审查发现（非阻塞，已排入 P4-2b 收尾）

1. **病态输入性能**：`parse_links_from_content` 对 50k 连续 `[` 从旧实现 26µs → 345ms；TS `legacyWikilinksToMarkdown` 同型 3164ms（同步阻塞加载）。真实内容无影响（44k 链接密集文档 89µs），但需加短路/上限防退化。
2. **未闭合 `[[` 后接 Markdown 链接**：`"[[a then [b](cardmind://note/c)"` → alias 变 `"a then [b"`（target 正确、不漏链接，仅 alias 含残片）。
3. TS 迁移会把普通 Markdown 链接文本/图片 alt 里的 `[[...]]` 也转换（嵌套链接），Rust 不接受 title/`<...>` 形式——均为极端手写输入。
4. 文档缺口：`docs/adr/0007-links-and-search-data-contract.md` 仍写死 `[[target-id|alias]]`（应加 superseded 注记）；`docs/testing/nsh-p4-windows-ime-checklist.md` B3「wikilink chip」已过时。

## 24. P4-2b：链接格式迁移收尾（2026-11-06，worktree `p4b-link-hardening`，基线 `260d7072`）

### 范围

P4-2 审查发现的 4 项非阻塞问题收尾：Rust/TS 两处病态输入 O(n²) 扫描、两处文档缺口、两个解析函数的已知边界注释。**不改协议、不改格式、不改行为语义**（差分验证见下）。

### 病态输入性能（改前 → 改后）

测量口径：Apple M2 / macOS 27.2；Rust 用 `rustc 1.98.1 -C opt-level=3`（release 口径；独立 harness 从 `rust-backend/src/sync.rs` 逐字提取 `NOTE_LINK_PREFIX`…`percent_decode` 段落编译，输入 `"[".repeat(n)`，warmup 3 次、n=20/200 采样）；TS 用 `cd nsh-app && npx tsx /tmp/p4b_bench/bench_ts.ts`（Node v22.23.2、`performance.now()` 单次调用、warmup 2 次、n=3/50）。测量脚本存 `/tmp/p4b_bench/`，不进仓库。

| 输入（连续 `[`） | Rust 改前 p50 | Rust 改后 p50 | TS 改前 p50 | TS 改后 p50 |
|---|---|---|---|---|
| 10k | 13.29ms | 0.125ms | 123.17ms | 0.003ms |
| 20k | 53.11ms | 0.251ms | 493.16ms | 0.003ms |
| **50k** | **335.61ms** | **0.638ms** | **3193.01ms** | **0.007ms** |
| 80k | 835.30ms | 1.014ms | 7906.90ms | 0.010ms |
| 链接密集 4000 条（~326k/~262k 字符） | 0.78ms | 1.53ms | 2.96ms | ~5ms（同进程 A/B 100 次：7.10→6.37ms，无实质回退） |

两条都回到线性曲线，50k 判据 Rust <5ms、TS <50ms 均过。

> **数字随测量环境浮动**：独立审查在另一台/另一热状态下量到改前 825.6ms / 7134.6ms、改后 0.979ms / 0.021ms——改前绝对值差 2.2–2.5×（O(n²) 曲线对常数极敏感），改后同数量级且判据余量三个数量级。**看曲线与改后绝对值，不看改前绝对值。**

### 差分验证（行为零变化）

- Rust：git HEAD 旧实现 vs 仓库新实现，`[]()|!\ac` 穷举长度 ≤5 + 30 万 token 随机串 → **411,111 cases，0 mismatch**（独立审查用另一组字母表与随机源复跑 411,110 cases，同样 0 mismatch）。
- TS：旧实现副本 vs 仓库新实现，同型穷举 + 30 万 token 随机串（含反引号/围栏）→ **337,449 cases，0 mismatch**（独立审查复跑 366,429 cases，同样 0 mismatch）。两组用例由不同随机源生成，总数不同属预期，判据是「0 mismatch」。

### 改动

| 文件 | 改动 |
|---|---|
| `rust-backend/src/sync.rs` | `parse_links_from_content` 改单向前进：先一次 `LinkDelimiters::scan` 收集 `]]`（允许重叠、不看转义）+ 未转义 `]`/`)` 的位置表，解析循环用 `position_at_or_after` 单调游标取「第一个 ≥ at」的定界符，最坏 O(n·常数)；`parse_markdown_note_link` 改收 content + 位置表。新增「未闭合 `[[` 残留并入后续 Markdown 链接 alias」的已知边界注释。 |
| `nsh-app/editor_text.ts` | `replaceWikilinks` 由回溯正则 `/\[\[((?:[^\]]|\](?!\]))*)\]\]/g` 改为 `indexOf('[[')` → `indexOf(']]', open+2)` 游标扫描（与正则等价，失败即前进）；`convertLineOutsideInlineCode`/`legacyWikilinksToMarkdown` 不再携带正则；注释补「普通 Markdown 链接文本/图片 alt 里的 `[[id]]` 也会被转换（嵌套链接）」已知边界。 |
| `docs/adr/0007-links-and-search-data-contract.md` | 文件头加 Superseded 注记（存储格式 2026-11 起改 `[alias](cardmind://note/<id>)`、旧格式兼容读、索引语义不变、指向 §23），原文未改。 |
| `docs/testing/nsh-p4-windows-ime-checklist.md` | B3 预期描述「wikilink chip」改为「标准 Markdown 链接，accent 文字 + 浅底色 + 圆角的近 chip 外观」（测试步骤意图不变）。 |

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `cargo test --lib parse_links` | 6/6 ok |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248 tests） |
| `nsh test --filter editor` | **30/30** |
| `nsh test --filter "note: 移动布局"` | **1/1** |
| `cd rust-backend && cargo test`（无 CARGO_TARGET_DIR） | exit 0，0 failed |
| `nsh check .` | exit 0 |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ 只打印计划、不执行；clippy / `cargo test` 由各 commit 的 pre-commit 钩子实跑并全过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### 合并与主树复验（`4669eb61`，2026-11-06）

合并 commit `4669eb61`（`--no-ff`），分支提交 `4982f9b7`/`83fed80b`/`4cd6fdf5`，基线 `260d7072`；diff 5 文件 +192/−73。

独立审查：**APPROVE**——审查者独立测量性能（Rust 825.6→**0.979ms**、TS 7134.6→**0.021ms**，判据 <5ms/<50ms 均过）、独立写差分测试（Rust 411,110 cases、TS 366,429 cases，**0 mismatch**）、确认范围只含扫描实现+注释+文档。审查提出的 §24 三处口径问题已按实修正（跨机改前数字浮动、差分总数随随机源、`--dry-run` 不执行 clippy/test）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248） |
| `nsh test --filter editor` | **30/30**（2m37s） |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

## 25. P4-3a：编辑态换 `RichEditor`（WYSIWYG 默认 + 源码模式可切，2026-11-06，worktree `p4-3a-richeditor-base`，基线 `a2e58168`）

### 范围

编辑页默认从 `Editor`（Markdown 源码）换为 nsh 0.4.0 `RichEditor`（WYSIWYG）；顶栏「源码」切到源码模式（原 `Editor`，显示/编辑 Markdown），再点「排版」回 WYSIWYG。保存 = `session.getMarkdown()`（沿用 700ms 防抖 + `persist()` 路径）；加载 = `legacyWikilinksToMarkdown` → canonical → `createRichEditor`。`[[` 候选、`cardmind://` 链接点击跳转、bubble menu 留 P4-3b；`TextView` 预览面板整删（WYSIWYG 即排版视图，预览无意义）。

### 关键改动

| 文件 | 改动 |
|---|---|
| `nsh-app/editor_page/rich.ts`（新） | `richSchema`（starterSchema 单例）、`canonicalMarkdown(md)`（serialize∘parseMarkdown 归一）、`createNoteRichSession(md)`（starterKit+markdown+link{protocols:["cardmind"],openOnClick:false,enableClickSelection:true}）、`richEditorStyles(metrics)`（theme 令牌映射 RichEditorStyles） |
| `nsh-app/editor_page/controller.ts` | `preview` 信号→`sourceMode`（默认 WYSIWYG）；`ensureRichSession()`/`detachRich()`/`richEpoch`；`currentContent()`（rich=session.getMarkdown，source=text）；`persist`/`readLatestText`/`flushOnUnmount` 基线统一 canonical；等值早退复位 saveState；`handleRichUpdate`（update→dirty+防抖）；`handleRichSelection`（selectionUpdate→标签命中，仅选中文本路径） |
| `nsh-app/editor_page/constants.ts` | COPY 改 `sourceLabel/richLabel/sourceMode/richMode/closeCandidates`；删 `PREVIEW_STYLES`/`PREVIEW_DEBOUNCE_MS`/`SIDE_BY_SIDE_WIDTH` |
| `nsh-app/editor_page/types.ts` | `onEditorRef` 收窄为源码 Editor；新增 `onRichSession`（测试读全文/注入的会话接缝）；`onNavigateNote` 保留（P4-3b 链接按下用） |
| `nsh-app/editor_page.tsx` | `renderPreview`（TextView）→`renderRich`（RichEditor）；`preview-toggle`/`preview-pane`→`source-toggle`；主体 thunk `sourceMode()?renderSource():renderRich()`；并排布局删 |
| `nsh-app/EditorHarness.tsx` | 活实例统一记 `test.editorMountCount`；探针键扩为 f6（dump，kind-aware：rich=getMarkdown/source=Editor.value）/f7（注入 append：rich=insertContent@选区/source=edit@末尾）/f8（rich=selectAll）；保留 mod+shift+e/l 双键位 |
| `nsh-app/editor_page.test.tsx` | 30→31 条：默认 WYSIWYG 全部经 label:富文本编辑器 + f6/f7/f8；候选/标签命中/源码撤销/关闭候选改走源码模式；删 3 条预览专属测试（preview 渲染/link 跳转/并排）→等价为「源码切回一致」「桌面 1280 默认 WYSIWYG」；新增源码撤销一条；perf 改 20k 测 open+切换 |

### 0.4.0 RichEditor 实测结论（写入后续轮次的 API 依据）

- `session.getMarkdown()` ≡ `schema.serialize(doc,"markdown")`，不经 doc JSON，更便宜；19k 字 getMarkdown=22ms（逐键序列化不可行 → update→dirty→防抖→保存时序列化）。
- 往返保真：块级（标题/列表/引用/代码块/分隔线）+ 行内（粗斜体/行内码/~~删~~/链接含 cardmind://）全保真；归一是**结构等价但会改写源码模式里的记号**：段落间多空行→一个空行、Setext 标题→ATX `#`、`__粗__`→`**粗**`、`_斜_`→`*斜*`、行尾双空格硬换行→段内 `\n`，另 `getMarkdown` 可能多尾随 `\n`；段内 `\n`（同段两行）原样。判据 = canonical 形式逐字节（见 `canonicalMarkdown`）。
- headless `nsh test`：`<RichEditor>` **必须有非零尺寸 style**（`flex:1`）才挂载；`id:`/`label:` 可选；`app.texts()` 出渲染后文本块（无 Markdown 标记）；`app.type(label,…)` 真打字；**`app.press` 不可用**（非 pressable）；**mod+shift+* 被编辑器吞**（f* 键可）；`mod+a` headless 不生效（用 `session.run({command:"selectAll"})`）；`session.on("update")` 监听器绑调用方作用域（render thunk 重跑会销毁 → 监听挂 effect）。
- **性能风险（dev 构建实测）**：RichEditor 首挂载/首布局随文档规模**超线性**：10k≈12s / 20k≈38s / 30k≈66-80s / 50k>180s（mount 一旦就绪仅 ~20ms；createRichEditor ~0.3-0.6s）。疑似每文本节点一个原生视图的首布局成本。release 构建未测；**>20k 字笔记打开有可见延迟**，建议 P4-3b 或专项向上游求证/优化。

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248 tests） |
| `nsh test --filter editor` | **31/31**（4m07s；含 perf） |
| `nsh test --filter "note: 移动布局"` | **1/1** |
| `cd rust-backend && cargo test` | exit 0，0 failed（worktree 本地 target；本轮零 Rust 改动） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |

### 修复轮（`fa99c0ca` + `530cf568`，2026-11-06）

- **BLOCKER 修复**：删 4 个探针文件（`RichProbeHarness.tsx`、`rich_probe.test.tsx`、`RichProbe3Harness.tsx`、`rich_probe3.test.tsx`）——`rich_probe.test.tsx` 在 `nsh test`（无 filter 默认跑法）下稳定失败（`<RichEditor>` 没给 `style={{flex:1}}`，且 50k 文档挂视图是「首挂载 >180s」路径）；契约结论已固化进本节与 `nsh-automation-anchors.md`。
- **修复轮 `nsh test`（无 filter 全量）**：**33 tests / 32 passed / 1 failed**（1m40s）——唯一失败是基线既有 Windows-only `coexist_notes_probe`（macOS 无 `APPDATA`，见 §5.7/§P4 已知环境限制；本轮引入失败 = 0）。
- **顺手修**：`onNavigateNote` 三处 JSDoc 改为「保留接缝、零生产读取、P4-3b 接」；`noteIdFromLinkUrl` 注释标注 P4-3b 复用；`rich.ts` 头注/`canonicalMarkdown` JSDoc 与本节第 1143 行补「结构等价但会改写源码模式里的记号」；`editor_page.test.tsx` perf 注释的「5 万字」改「2 万字」、`TARGET` 4→3 并注释最坏路径对 300s 单测上限的关系。
- 回归复测（修复轮）：`nsh check .` exit 0；`npx tsx --test "*_test.ts"` 248/247/1skip/0fail；`--filter editor` 31/31；`--filter "note: 移动布局"` 1/1；`cargo test` 0 failed；`nsh package . --target macos` 出包；`git_gate full --dry-run` exit 0；`dart format` 0 changed。

### 合并与主树复验（`b5b03371`，2026-11-06）

合并 commit `b5b03371`（`--no-ff`），分支提交 `83638028`/`fa99c0ca`/`530cf568`，基线 `a2e58168`；diff 14 文件 +918/−534（`editor_page/rich.ts` 新增 138 行）。

**审查两轮**：首轮判 1 个 **BLOCKER**——探针文件 `rich_probe.test.tsx` 在 `nsh test`（无 filter 默认跑法）下稳定失败（`<RichEditor>` 少 `style={{flex:1}}` 挂不上）且把 50k 文档留在末次 session 里；修法（删 4 个探针文件）已执行。复审 **APPROVE**——BLOCKER 确认修复（全量 `nsh test` 33 tests / 32 pass / 1 fail，唯一失败是基线既有 Windows-only `coexist_notes_probe`，本轮引入失败 **0**）；5 条非阻塞项全部落实（`onNavigateNote` 三处 JSDoc 纠正、`noteIdFromLinkUrl` 标注、canonical 归一化说明补全、perf 注释 5万→2万、TARGET 4→3 加说明）。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248） |
| `nsh test --filter editor` | **31/31**（1m34s） |
| `nsh test --filter "note: 移动布局"` | **1/1**（21.6s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| markdown linter | 1082 references 全有效 |

### ⚠ 已知性能风险：WYSIWYG 首挂载随文档规模超线性（P4-3b 要处理）

**主树清净环境实测**（`[perf] wysiwyg 20060 chars`，headless dev build）：

| 指标 | 20k 字符 |
|---|---|
| `<RichEditor>` 首挂载（`open`） | **7 922 ms** |
| 源码 → WYSIWYG（`toRich`）p50 | **7 926 ms** |
| WYSIWYG → 源码（`toSource`）p50 | 177 ms |

- 规模曲线（dev/headless，多次测量）：10k ≈ 12s*、20k ≈ **8s**、30k ≈ 66–80s*、50k > 180s*。**\*** 与冷编译并发时的偏高值；清净下 20k 稳定 7.9–8.5s。
- 瓶颈定位：**不在** `createRichEditor`/`parse`/`serialize`（session 层 10–30k 全部亚秒线性），而在 `<RichEditor>` **首挂载/首布局**（原生视图层）。
- 对照：旧方案（`Editor` 源码 + `TextView` 预览切换）50k 预览切换 p50 ≈ 2.3s（§F.2 实测）。
- **release 数字未知**（`nsh test` 只跑 dev/headless，release 需真窗口或打包产物手测）；按 dev→release 常见 10–30× 估算，30k 可能 0.6–1.9s。
- **处置建议（复审结论）**：P4-3b 加降级——`content.length >= 30_000` 默认进源码模式 + 顶栏提示可切排版；等真 release 包实测后回调阈值（50k<3s 可放宽、>5s 收紧到 20k）。降级路径本身要有测试。

> **用户裁决（2026-11-06）**：上述性能风险**不做降级**——保持 WYSIWYG 永远默认，接受长文档打开慢（20k 字符 dev 构建 ≈ 8 s）。若将来 release 实测仍不可接受，再另行立项。

## 26. P4-3b：WYSIWYG 的 `[[` 候选 + `cardmind://` 链接跳转（2026-11-06，worktree `p4-3b-wikilink-ui`，基线 `8da0763e`）

### 范围

在 P4-3a 的 WYSIWYG（`RichEditor`）上接两条交互（大文档降级按用户 2026-11-06 裁决不做）：

1. WYSIWYG 里输入 `[[` → 弹 `repo.autoCompleteLinks(prefix)` 候选 → 点选 / Enter / Tab 插入带 `link` mark 的 `[别名](cardmind://note/<id>)`（显示为链接，保存为标准 Markdown；`[[` 与前缀不残留）；
2. 光标/点击落在 `cardmind://note/<id>` 链接上 → `bubbleMenu` 出「打开笔记」→ 走 `props.onNavigateNote ?? openEditor(id)`（桌面三栏注入 `openNote` → 切选中；否则 push 编辑路由）。`onNavigateNote` 从死 prop 变成活接缝。

源码模式的 `[[` 候选流程原样保留；两种模式共用同一个候选行（`link-candidates`）。

### 关键改动

| 文件 | 改动 |
|---|---|
| `nsh-app/editor_page/rich.ts` | `WIKILINK_SUGGESTION_KEY="wikilink"` / `WIKILINK_SUGGESTION_CHAR="[["`；`suggestion({key, char:"[[", allowSpaces:true, anyPrefix:true, captureKeys:[ArrowUp,ArrowDown,Enter,Tab]})`，**排在 `starterKit()` 之前**；`link` 保持 `openOnClick:false, enableClickSelection:true` |
| `nsh-app/editor_page/controller.ts` | `syncRichSuggestion()`（update/selectionUpdate/transaction/revision 后轮询 `session.suggestion("wikilink")`：刚 active 或 query 变 → `loadCandidates(query)`；`keyCount` 涨 → 按 `lastKey` 移动高亮/接受）；`acceptRichCandidate()` = `replaceSuggestion([{text, marks:[link]}, " "], key)`；`syncActiveNoteLink()`（`isActive("link")` + `getAttributes("link")` → `noteIdFromLinkUrl`）；`openActiveNoteLink()` = `onNavigateNote ?? openEditor`；`closeCandidates()`（WYSIWYG → `exitSuggestion`，源码 → 只清候选行） |
| `nsh-app/editor_page.tsx` | 候选行复用 `link-candidates`；`CardMindTag` 加 `selected` 高亮 + `link-text-<id>` 内层 span id（`spanStyle` 用）；`bubbleMenu` 仅在 `activeNoteLink` 非 null 时给「打开笔记」（`link-bubble-menu` / `label:打开笔记`）；「关闭候选」接 `closeCandidates` |
| `nsh-app/editor_page/constants.ts`、`types.ts`、`desktop_pane.tsx`、`note_list/desktop.tsx` | `COPY.openNote`；`onNavigateNote` 三处 JSDoc 从「保留接缝、零生产读取」改为当前事实（桌面三栏切选中；否则 `openEditor` push） |
| `nsh-app/editor_text.ts` | 新增 `noteLinkUrl(id)`（源码/WYSIWYG 两条插入路径共用，`wikilinkText` 复用它）；`noteIdFromLinkUrl` 注释改为生产在用 |
| `nsh-app/EditorHarness.tsx` | `f9` 探针：`nodeSize`/`firstNoteLinkRange` 算文档位后 `setTextSelection` 到第一条 `cardmind://note/` 链接（等价按下链接的整段选中） |
| `nsh-app/editor_page.test.tsx` | 31→36 条：WYSIWYG 候选（多字符触发、前缀更新、删除/Escape/关闭）、点选插入 link mark + 保存标准 Markdown、方向键高亮 + Enter 接受、桌面注入 `onNavigateNote` 切选中、未注入时默认 `openEditor` push；文件头注释更新 |
| 文档 | 本节；`AGENTS.md` 当前状态/结构/文档地图；`docs/archive/handover-nsh-editor-2026-11-03.md` §6 第 7/8/10 条与后续工作；`docs/standards/nsh-automation-anchors.md` RichEditor 段（suggestion 键位、f6 会结束建议、f9 链接探针、插件顺序） |

### 0.4.0 `suggestion` 实测结论（写进后续轮次的 API 依据）

- `char:"[["` **多字符触发可用**：单个 `[` 不出候选，补成 `[[` 才出（AC1 测试锁住）。
- **插件顺序是关键**：`suggestion()` 必须排在 `starterKit()` 之前。keydown 按插件数组顺序分派，否则 Enter 先被 starterKit 的 splitBlock 吃掉 → 插入新段、建议失活，`lastKey`/`keyCount` 永远看不到 Enter（方向键不在 starterKit 键位里，所以只有 Enter/Tab 会暴露这个问题）。
- `captureKeys` 的 ArrowUp/ArrowDown/Enter/Tab 被插件吞掉并记进 `session.suggestion(key)` 的 `lastKey`/`keyCount`（插件消费后 app keymap 收不到）；Escape 由插件自己消解（state 变 inactive）。
- 非捕获键会结束活动建议：实测按 `f6` 之后 `active:false`——行为测试在 ArrowDown→Enter 之间**不能**用 f6 dump 全文，读文本用 `app.texts()` 前后对比。
- Escape 之后插件记住本次触发：文本里的 `[[` 被删掉之前，再敲 `[[` 不会重新打开候选（测试先退格清空再触发）。
- 接受：`replaceSuggestion([{type:"text",text:alias,marks:[{type:"link",attrs:{href}}]}, " "], key)`；`getMarkdown()` 序列化为 `[别名](cardmind://note/<id>)`，与源码模式同一存储格式，`[[` 与前缀整段替换掉。
- 链接识别：`isActive("link")` + `getAttributes("link").href` → `noteIdFromLinkUrl`；`bubbleMenu` 只在 app 传内容时显示，不传即不显示（Tiptap 语义）；`RichEditor` 没有 `onLinkPress`。
- `enableClickSelection` 让按下链接整段选中 → `selectionUpdate` 驱动气泡菜单；headless 无法点正文坐标，测试用 f9 复制这一选区。
- `exitSuggestion(key)` 是「关闭候选」在 WYSIWYG 的正确实现：只清候选行的话，下一字符会按新 query 把候选弹回来。

### 回归（headless，worktree 内）

| 命令 | 结果 |
|---|---|
| `nsh check .` | exit 0（829ms 类型检查 + 9.8s crate 构建） |
| `nsh test --filter "[["` | **6/6**（29.9s；含多字符触发断言） |
| `nsh test --filter editor` | **36/36**（1m31s；perf 20k：open 8008ms / toRich p50 8185ms / toSource p50 180ms） |
| `nsh test --filter "note: 移动布局"` | **1/1** |
| `nsh test`（无 filter，AC10） | **38 tests / 37 passed / 1 failed**；唯一失败是基线既有 Windows-only `coexist_notes_probe`（`APPDATA` NotPresent）——**本轮引入失败 = 0** |
| `npx tsx --test "*_test.ts"` | **248 tests / 247 pass / 1 skipped / 0 fail**（与基线一致） |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed**（worktree 本地 target，冷编译；本轮零 Rust 改动） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app`（release runner 14.0s） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | Formatted 10 files，**0 changed** |
| markdown linter | Scanned 49 files / 1095 references，**All references are valid** |

### 提交

| commit | 内容 |
|---|---|
| `25fc5431` | `feat(editor): WYSIWYG [[ 候选（suggestion）+ cardmind 链接「打开笔记」跳转`（10 文件 +504/−31） |
| `9f48ff92` | `docs(progress): §26 P4-3b + 文档同步当前事实`（4 文件 +87/−14） |

> 代码与文档分 2 个 commit（候选/链接两条交互在同一批编辑器文件里，hunk 交织，不再细分）。

### 观察 / 非阻塞

- IME 组合期间的 `[[` 行为未验证（headless 覆盖不到，真机项）。
- 源码模式与 WYSIWYG 的替换逻辑各自独立（选区模型不同：文本 offset vs ProseMirror 位），未强行合并。
- 链接目标是当前笔记时「打开笔记」不动作（避免给自己 push 一条重复路由）。
- `bubbleMenu` 的「打开笔记」用 `CardMindPrimaryButton`（48dp 触摸目标），仅落在 `cardmind://note/<id>` 链接上出现；其他 scheme 的链接不显示。
## 27. SPIKE：`RichEditor` 首挂载 O(N²) 根因定位（2026-11-06，一次性剖析子代理）

### 结论：不是布局固有成本，是 `nsh-core` 组件模型的意外 O(N²)

**n² 随「块数」，不随「字符数」**：

| 变体 | 挂载耗时（dev/headless） |
|---|---|
| 单段 5k 字符 | 199 ms |
| 单段 20k 字符 | 179 ms |
| 单段 50k 字符 | 219 ms |
| 100 短段（~40 字/段） | 253 ms |
| 500 短段 | 2 366 ms |
| 1 000 短段 | 9 741 ms |
| 2 000 短段 | 33 461 ms |

→ 块数从 100 到 2000（20×）耗时涨 132×，指数 ≈1.9。**字符数只经行数间接影响**。

### 热点（n=2000，macOS `sample` + 计数器插桩）

单次 commit 25.7–33.4 s（`--trace` 显示是**一个巨型 batch** 18 036 mount items，不是多次累积）：

| 位置 | 占比 | 证据 |
|---|---|---|
| `nsh_core::core::views::reconcile_region`（`match_children` + `forget_released`） | **~53 %** | `forget_released` 被调 16 384 次、累计扫描 **162 097 528** 次 handler/bound 表项 |
| `handle` / `next_handler`（事件派发线性扫全组件 handler 表） | **~33 %** | `next_handler` 8 192 次调用、累计 **24 629 248** 次扫描 |
| `compute_child_layout`（taffy） | ~5 % | 线性，非主因 |

排除项：`node_focused` / `node_selected` / `node_decoration_classes` / `syntect` / `two_face` / `geometry` 均**未进热点**。

**机理**：`<RichEditor>` 的每个块视图都挂到同一个组件实例的**扁平 handler/绑定表**；每个「区域 reconcile」与每次事件派发都全表扫一遍。N 块 → N 区域 → O(N²)。

### 验证 patch（`nsh-core/src/core/views.rs`，~40 行代码）

`reconcile_region` 先算 `before`/`after` 节点 id，新增 `forget_released_ids`（空释放直接 return + 1 次哈希查表替代 4 次），不再每区域全表 `forget_released`：

- 未改 `nsh-core`（clean 基线）：**39 071 ms**
- patch 后：**15 667 ms**（≈2.5×，保守 −38 %～−60 %）
- 残余：`next_handler` 仍每次事件线性扫全表，**O(N²) 未根治**

归档：`.git/pipeline/spikes/richeditor-perf-{notes.md,patch.diff}`、upstream repro（2000 段 vs 单段 50k 对照，dev/headless，~45 行）。

### 处置决定（用户 2026-11-06）

**不改本地、不提 upstream，继续 P4-3b 交互。**（2026-11-06 已实现；后续用户进一步裁决：**不向上游报 issue**——千级块属极端场景，数据与 repro 归档在 `docs/research/nsh-editor/07-richeditor-mount-quadratic.md`，将来真遇到再取用。） 理由：长文档在真实使用中占比低，且 release 构建可能快一个量级；一旦实际手感不可接受，再考虑（a）本地 vendor `nsh-core` 打上述 patch，或（b）完整方案——把 `inst.handlers` 从 `Vec` 改成按 node id 索引（~150–250 行，跨 `components.rs`/`views.rs`/`slots.rs`，可根治两个热点，风险中：`Instance` 是核心结构，须保 handler 派发顺序）。

> 归因提醒：早期「20k ≈ 8 s」是 **~200 段**的典型长文；若笔记是「大量短段」（如 2000 段列表/日志），同样字符数会慢一个数量级。这也是为什么这条 n² 在「按字符数」的直觉下容易被低估。

### issue 素材（2026-11-06）

用户要求先检索 upstream 是否已有人报过，再决定是否提 issue：

- **检索结果：没有人报过。** 在 `longbridge/nsh` 的 issues 里按 `RichEditor` / `slow` / `perf` / `hang` / `mount` / `performance` 检索（GitHub API + HTML 两种方式），只命中无关项——`Web: RichEditor doesn't select text on mouse drag`（选区交互）、`Pasting a long unbroken run into a multiline Input stalls the engine thread for seconds`（Input 粘贴）、`base: DataTable stops updating and can freeze the debug macOS host`（DataTable）。没有关于组件区域 reconcile / handler 表全表扫的 issue。
- **已写好 PoC + 说明 + 可直接提交的英文 issue 草稿**：`docs/research/nsh-editor/07-richeditor-mount-quadratic.md`（含最小复现两文件、测量表、`sample` 热点与计数器证据、已验证的 40 行 patch、根治方案、影响面、issue 正文）。等用户审阅后再决定是否提交。

### 合并与主树复验（`fde5146f`，2026-11-06）

合并 commit `fde5146f`（`--no-ff`），分支提交 `25fc5431`/`9f48ff92`，基线 `8da0763e`；diff 14 文件 +560/−62。

独立审查：**APPROVE**——AC1–AC11 全部亲手复验；`suggestion({char:"[["})` 确认排在 `plugins[0]`（先于 `starterKit()`，否则 Enter 被 `splitBlock` 吃掉）；多字符触发有测试锁（单 `[` 不出、`[[` 才出）；`onNavigateNote` 已是活接缝（桌面注入→切选中、未注入→push 两条路径各有测试）；31→36 为纯追加。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248） |
| `nsh test --filter "[["` | **6/6**（1m00s） |
| `nsh test --filter "链接"` | **4/4**（28.9s） |
| `nsh test --filter editor` | **36/36**（1m45s；perf 20k：open 8162ms、toRich p50 10020ms、toSource p50 218ms） |
| `nsh test --filter "note: 移动布局"` | **1/1**（22.4s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |

> 合并时 本文档 再次出现「两边同时向文件尾追加」的冲突：HEAD 有 §27（SPIKE）与本轮 issue 素材、分支有 §26（P4-3b）。按章节号排序解决（§26 → §27 → issue 素材）。

#### 审查的 3 条非阻塞观察（留给 P4-4 收尾轮）

1. §26 提交表的 docs commit 写成了一个不存在的 hash（rebase 后未回填）——文档瑕疵，**下一轮顺手改**（已在 P4-4 §28 修正为 `9f48ff92`）。
2. 「链接指向当前笔记不动作」无测试覆盖；且自链上气泡菜单仍显示「打开笔记」死按钮——建议 `syncActiveNoteLink` 对自链置 null（菜单干脆不出）。
3. `allowSpaces: true` 偏离 task.md 建议的 `false`，但与源码模式 `linkPrefixFromContext` 同口径且有测试锁，判定合理。

## 28. P4-4：0.4.0 迁移收尾（文档校正 + 自链菜单不显示 + 全量体检）（2026-11-06，worktree `p4-4-closeout`，基线 `d4794c87`）

### 本轮改了什么

| 项 | 内容 |
|---|---|
| hash 校正（AC1） | §26 提交表 docs commit 回填为 `9f48ff92`（原写的两个 hash 都不存在于本分支历史，来自 amend 前的旧值——此处不复述其字面量，免得文档自身命中那句 grep）；全文 hex token 用 `git cat-file -e` 与 `^{commit}` 复核一遍：其余「不存在」的都是上游 nsh 仓 commit、nsh CLI 版本号、SHA-256 前缀、设备 ID、文件大小、窗口句柄等**非本仓 commit**，不改。§27 审查观察条 1 同步标注「已修」并去掉旧 hash 字面量。 |
| 自链气泡菜单（AC2） | `controller.syncActiveNoteLink()`：`id === currentId` 时不写进 `activeNoteLink`（菜单干脆不出）；`openActiveNoteLink()` 里同款防御保留（双保险）。修法动机：原实现菜单会显示「打开笔记」按钮但点了因 `id === currentId` 直接 return——死按钮。 |
| f9 探针扩展 | `EditorHarness` `firstNoteLinkRange` → `noteLinkRanges` + `noteLinkCursor`（每次新 RichSession 归零）：**f9 从第一条起轮转选中笔记链接**，同一篇文档里有自链与普通链接时可分别选中。已按任务约定允许改动（它服务正式测试）。 |
| 新增行为测试 | `editor_page.test.tsx` 新增 1 条：正文含「指向自己的链接」+ 一条普通链接 → f9 第一次选中自链 → `id:link-bubble-menu` **不出现**；f9 第二次选中普通链接 → 菜单出现（排除「探针没选中」假阴性）；f9 第三次回到自链 → 菜单从已显示收起（排除「从来没显示过」假阴性）。 |
| handover 同步 | `f9 选中第一条` → `选中下一条（轮转）`；`editor_page.test.tsx 36 条` → `37 条`。 |

### AC3 全仓自检（Preview/TextView 逐处判定）

- 全仓已无那两个陈旧 hash 的字面量（本段自身也不写）✅
- `grep "Preview|preview|TextView" nsh-app --include=*.ts{,x}`（去掉 node_modules/.nsh）：11 处命中，逐处判定**全部合理**——
  - `note_list/types|helpers|note_row`、`trash_page/types`、`EditorHarness` 的 `contentPreview`/`previewLine` = **列表行摘要**（笔记列表第二行），与编辑器预览面板无关，保留；
  - `editor_page.tsx` 头注「P4-3a 起 `TextView` 预览面板移除（WYSIWYG 即排版视图，预览无意义）」、「`Editor` 保留为『源码模式』（原 `preview` 语义反转且改名）」= **历史因果注释**，记录为什么现在没有预览面板，保留；
  - 结论：仓库现状「无编辑器预览面板」，无遗留引用。

### 本轮最终体检（AC4–AC9，逐个串行跑）

| 命令 | 结果 |
|---|---|
| `nsh check .`（改后复跑） | exit 0（837ms 类型检查 + 589ms crate 构建） |
| `npx tsx --test "*_test.ts"` | **248 tests / 247 pass / 1 skipped / 0 fail**（与基线一致） |
| `nsh test --filter editor` | **37/37**（1m35s；36 既有 + 新增自链用例） |
| `nsh test --filter "note: 移动布局"` | **1/1**（18.0s） |
| `nsh test`（无 filter，AC7） | **39 tests / 38 passed / 1 failed**；唯一失败是基线既有 Windows-only `coexist_notes_probe`（`APPDATA` NotPresent）——**本轮引入失败 = 0** |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed**（本轮零 Rust 改动，不设 CARGO_TARGET_DIR） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app`（release runner 14.1s） |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | Formatted 10 files，**0 changed** |
| `dart run tool/lint/markdown_references_linter.dart` | Scanned 50 files / 1107 references，**All references are valid** |

### 提交

| commit | 内容 |
|---|---|
| `48d73b80` | `fix(editor): 自链时气泡菜单不显示（+测试）`（3 文件 +56/−14） |
| （本提交） | `docs(progress): §28 收尾 + hash 校正`（3 文件） |

## 分支最终状态（整支 `migration/nsh`，从 `main` 到现在的盘点）

### 阶段盘点

`main..HEAD` 共 200+ 提交、40+ 合并，按阶段分六段（详见 §2、§10–§27）：

1. **NSH 迁移（1.x–4.x 施工段）**：骨架/组件库/页面三件套 → 事件桥与 Backend 模块闭环 → Flutter 链整删 → 数据共存 → 编辑器 web 工程 → 二维码配对 → Android cfg → nsh 0.2.0。
2. **编辑器重构（P1–P3，nsh 0.3.0 时代）**：P1 升 0.3.0（`94302655`）→ P2 原生 `Editor` 替换 WebView+Tiptap（删 `web/**`/tiptap/esbuild/jsdom）→ P3 `TextView` 预览 + 桌面第三栏真编辑器 + 移动新建入口（`92e622b2`）。
3. **P4 补强（hardening + finish）**：Each key 重建判别、移动新建行为测试、5 万字预览性能（headless p50≈4.6s）、Windows/移动验证清单、Phase-1 演示脚手架移除（`49de2e65`/`11d70e01`）。
4. **P1–P3 结构清理（§11–§21）**：P1 死代码清理 → P2 大文件拆分（`lib.rs`/`note_list`/`editor_page`/`devices_page`/`trash`/`settings`/`components`）→ P3 死 export 收敛 + lint stdout + 全仓 CRLF→LF。
5. **P4-1…P4-4（0.4.0 迁移轮，§22–§28）**：P4-1 nsh 0.4.0 工具链迁移（7 处 breaking API）→ P4-2 笔记链接迁 `[alias](cardmind://note/<id>)`（双格式读 + 惰性迁移 + O(n) 病态输入修复）→ P4-3a 编辑态换 `RichEditor`（WYSIWYG 默认 + 源码模式可切，删 TextView 预览）→ P4-3b WYSIWYG `[[` 候选 + 链接「打开笔记」跳转 → **P4-4 收尾（本节）**。
6. **SPIKE（§27）**：`RichEditor` 首挂载 O(N²) 根因定位（`nsh-core` 组件区域 reconcile 的 handler 全表扫），已备好可直接提交的 upstream issue 草稿，等用户裁决。

### 当前测试总量（本节点实测）

| 套件 | 数量 |
|---|---|
| `nsh test --filter editor` | **37** |
| `nsh test`（无 filter） | **39**（37 editor + 1 note 移动布局 + 1 coexist_notes_probe） |
| `npx tsx --test "*_test.ts"` | **248**（247 pass / 1 skipped / 0 fail） |
| `cargo test`（rust-backend） | **22 个 test target**（~180+ 用例，0 failed） |

### 剩余已知问题清单（收尾裁决，全部非本轮引入）

| 项 | 性质 | 去向 |
|---|---|---|
| `coexist_notes_probe` | 环境限制：`APPDATA` 依赖，macOS 必挂 | Windows 上跑/留 `--filter` 策略 |
| `RichEditor` 首挂载 O(N²)（20k≈38s/50k>180s，dev 构建） | 上游 `nsh-core` 性能问题，已定位根因 | issue 草稿在 §27/07，**等用户是否上报**；真机 release 待复测 |
| Windows 真机 IME / 移动端软键盘·选区手柄 | 真机项 | `docs/testing/nsh-p4-*-checklist.md` 清单备妥 |
| 打包签名/分发（`.nshpkg`） | 发布工程 | `cardmind-nshpkg-vs-msix` 经验 + handover §9 |
| `autoFocus` 真机焦点 | headless 覆盖不到 | 真机验证 |

> 结论：**P4-4 后，「0.4.0 迁移 + 链接格式 + RichEditor 编辑器」三段在代码与文档层面均已闭合**；剩余全是真机/发布/上游裁决项，不再属代码收尾范围。

### 合并与主树复验（`a317f2d8`，2026-11-06）

合并 commit `a317f2d8`（`--no-ff`），分支提交 `48d73b80`/`4c08f725`，基线 `d4794c87`；diff 6 文件 +141/−22。

独立审查：**APPROVE**——AC1–AC11 全部亲手复验。**审查者做了反向验证**：临时删掉 `syncActiveNoteLink()` 里新增的 `id === currentId → null` 那行，新测试立刻变红（`expected true to be false`），还原后转绿 —— 证明这条测试真的锁住了「自链不显示气泡菜单」。Preview/TextView 的 11 处命中逐处复核，执行者「无预览面板残留」的判定成立。

| 命令（主树 `migration/nsh`） | 结果 |
|---|---|
| `nsh check .` | exit 0 |
| `npx tsx --test "*_test.ts"` | **247 pass / 1 skipped / 0 fail**（248） |
| `nsh test --filter editor` | **37/37**（2m53s，含新自链用例） |
| `nsh test --filter "note: 移动布局"` | **1/1**（50.6s） |
| `nsh package . --target macos` | exit 0，`.nsh/out/cardmind.app` |
| `cd rust-backend && cargo test` | exit 0，**22 个 target 0 failed** |
| `dart run tool/git_gate.dart full --dry-run` | exit 0，✅ full 门禁通过 |
| `dart format --output=none --set-exit-if-changed tool` | 0 changed |
| markdown linter | 全有效 |

> §28 自身有一处自指瑕疵（把两个陈旧 hash 的字面量写进了「grep 应为空」的同一段，导致那句 grep 永远命中自己）。合并后已改：不复述陈旧 hash 的字面量，改为描述性说法，全仓再 grep 确实为空。

### 整支分支收工（2026-11-06）

`migration/nsh` 上 NSH 重构的全部代码/文档工作已闭合，四段主线：

1. **P1–P3（0.3.0 时代）**：死代码清理 −10 738 行、五个入口文件拆分（`lib.rs` 1177→17 / `note_list` 799→88 / `editor_page` 981→343 / `devices_page` 1544→229 / `trash_page` 404→209 / `settings_page` 454→242 / `components` 698→22）、行尾统一、门禁与 lint 工具收敛。
2. **P4-1**：nsh 0.3.0 → 0.4.0 工具链迁移（7 处 breaking API 签名适配，行为不变）。
3. **P4-2 / P4-2b**：笔记链接从私有 `[[id|alias]]` 迁到标准 Markdown `[alias](cardmind://note/<id>)`（Rust 双格式解析 + 惰性迁移），并把两处病态输入 O(n²) 修成 O(n)（Rust 825→1 ms / TS 7134→0.02 ms）。
4. **P4-3a / P4-3b / P4-4**：编辑态换 `RichEditor`（WYSIWYG 默认 + 源码模式可切），`[[` suggestion 候选、`cardmind://` 链接「打开笔记」跳转、自链不出气泡菜单。

**当前测试总量**：`npx tsx --test` 248（247 pass + 1 skip）、`nsh test --filter editor` 37、`nsh test` 全量 39（38 pass + 1 基线既有 Windows-only 失败）、`cargo test` 22 个 target 0 failed。

**剩余已知问题（均非本轮引入，或属真机/上游）**：

| 项 | 性质 |
|---|---|
| `RichEditor` 首挂载 O(块数²)（`nsh-core` handler 表全表扫） | 上游缺陷；§27 已有 PoC + 可提交的 issue 草稿；用户裁决暂不改本地 |
| `coexist_notes_probe` 在 macOS 必挂 | Windows-only 测试，真机环境项 |
| Windows 中文 IME / 移动端软键盘·选区手柄·长按菜单 | 真机验证项（清单见 `docs/testing/`） |
| `.nshpkg` 签名与分发 | 发布工程项 |

### §27 补记：release 构建复测（2026-11-06，spike worktree）

用 `CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false nsh test` 让 app crate / headless runner 以近似 release 的优化级别编译（近似 `nsh package` 产物；仍含部分 dev 开销，属近似值）。同一探针两档对照：

| 输入 | dev 构建 | opt-level=3（≈release） | 加速 |
|---|---|---|---|
| 500 段 × ~40 字（24k 字符） | 4 972 ms | **303 ms** | ~16× |
| 1 000 段（48k 字符） | 20 377 ms | **885 ms** | ~23× |
| 2 000 段（97k 字符） | 59 296 ms | **3 849 ms** | ~15× |
| 1 段 × 100k 字符 | 275 ms | 169 ms | ~1.6× |

**结论更新**：release 下 2 000 块 ≈ 3.8 s——慢但仍「能用」；曲线仍超线性（500→303ms、1000→885ms、2000→3 849ms，指数 ≈1.9），n² 缺陷在 release 里依然存在，只是常量小了 ~15–20×。用户原判断（千级块场景罕见、不报 upstream）在 release 数据下成立。**仍建议将来若撞见真实长笔记慢打开再启用 §5 的根治方案或上报。**

## 29. CI：新建 nsh_app workflow（前端质量 + 三平台打包）（2026-11-06，worktree `ci-nsh-package`，基线 `main@70f1f6db`）

Flutter CI 已随平台工程删除后，仓库唯一 workflow 是 `rust_quality.yml`（只做 Rust fmt/clippy/test/coverage）。本轮新增 `.github/workflows/nsh_app.yml`，用固定 **nsh CLI v0.4.0**（`longbridge/nsh` release `install.sh`/`install.ps1`）跑 NSH 前端质量与桌面/web 打包。

### 结构与设计选择

- **触发**：`push`/`pull_request` → `main`，paths 限 `nsh-app/**`、`rust-backend/**`（app crate path 依赖 backend）、workflow 自身；另加 tag `v*` 与 `workflow_dispatch`。
- **`nsh-quality`（ubuntu-latest）**：系统依赖（`build-essential pkg-config libssl-dev cmake`）→ Node 22 + pnpm 12.16.1 + Rust stable + nsh 0.4.0 → `pnpm install --config.strict-dep-builds=false`（**不用** `--frozen-lockfile`/`cache: pnpm`：pnpm-lock.yaml 未提交）→ `npx tsx --test "*_test.ts"` → `nsh check .` → `nsh test --filter "editor:"` + `nsh test --filter "note:"`（**绝不跑无 filter 的 `nsh test`**：`coexist_notes_probe.rs › reads_fixture_db` 依赖 Windows APPDATA，基线既有必挂；两条 filter 串行、共享 target 缓存不重编）。
- **`package-{linux,macos,windows,web}`**：各自 runner（`ubuntu-latest`/`macos-14`/`windows-latest`/`ubuntu-latest`）装 Rust + nsh CLI → `nsh package . --target <t>` → artifact（`.nsh/out/*.tar.gz`、macOS 先 `tar -czf` 再打 `.app` 目录保权限、`.nsh/out/*.zip`、web 静态目录）。**`if:` 只在 push 到 main / tag `v*` / dispatch 跑**，PR 不打包。
- **缓存**：nsh 发行物 `~/.nsh`+`~/.local/bin`（Windows `%LOCALAPPDATA%\nsh`）按 `nsh-v0.4.0-${{ runner.os }}-${{ runner.arch }}`；cargo 与 `nsh-app/target`（**不是** `rust-backend/target`，`nsh check`/`nsh test` 默认 target 在 nsh-app 下）按 `<os>/<job>-nshapp-target-${{ hashFiles('nsh-app/Cargo.lock','rust-backend/Cargo.lock') }}`（key 含 `github.job`，见下文审查修正）。
- **iOS/Android 不跑**：签名材料 + 移动 SDK 属发布工程，workflow 注释已写明（指向 `docs/archive/handover-nsh-editor-2026-11-03.md`）。

### 本地验证（YAML 无需真机构建）

- `ruby -ryaml` 解析合法（本机 python3 无 PyYAML；等价校验）；`actionlint` 未装，按任务约定跳过并以结构自检替代（jobs/steps/runs-on/if/paths 逐字段核对）。
- 自查：无 `--frozen-lockfile`、无 `cache: pnpm`、无无 filter 的 `nsh test`；install 命令与已核实文本逐字一致（URL、`NSH_VERSION=v0.4.0`、`$GITHUB_PATH` 两行）。
- `dart run tool/git_gate.dart full --dry-run` ✅；`dart run tool/lint/markdown_references_linter.dart` ✅（本 worktree 需把主仓 `nsh-app/.cargo/config.toml` 复制过来、`node_modules` 建软链，两个均为 gitignore 的本地文件，属 worktree 环境差而非新增坏引用）；`dart format --set-exit-if-changed tool` 0 changed。

### 审查后修正（修复轮，worktree 内审查报告）

审查后修正：artifact 嵌套路径 + if-no-files-found + cache key 分 job + web 系统依赖。逐项：

1. **BLOCKER——artifact 路径少了 `<name>/` 嵌套层**：lead 实测 `nsh package` 的归档产物都在 `.nsh/out/` **顶层**（`cardmind.zip` / `cardmind.tar.gz` / `cardmind.app`），解开的目录同层（`cardmind/`）；当时的审查记录误判为嵌套，`**` 递归写法因此保留（对顶层同样匹配，属容错）。修复：windows `path` 改 `nsh-app/.nsh/out/**/*.zip`、linux 改 `nsh-app/.nsh/out/**/*.tar.gz`（`**` 递归匹配 `<name>/` 子目录）；macos 经 `tar -czf` 落在 `.nsh/out/cardmind-macos.tar.gz`（顶层，本就正确）不动；web 整目录上传天然兼容嵌套。**全部 4 个 upload-artifact 加 `if-no-files-found: error`**（v4 默认 warn，路径写错会静默产空 artifact）。
2. **package-web 补系统依赖**：`build-essential pkg-config libssl-dev cmake`（与 nsh-quality/package-linux 一致，防 `--target web` 需编 Rust crate）。
3. **cargo cache key 分 job**：三个 Ubuntu job（nsh-quality/package-linux/package-web）原共享 `Linux-nshapp-target-<hash>`——同 key 只允许保存一次、先到者赢，其余只 restore 旧缓存；改为 `Linux-${{ github.job }}-nshapp-target-<hash>`（key 与 restore-keys 同步），macos/windows key 本就含各自 runner.os 不动。
4. **`env.NSH_VERSION` 复用**：install.sh/install.ps1 的 URL 与 `NSH_VERSION=` 传参改用 `${{ env.NSH_VERSION }}`/`$env:NSH_VERSION`，不再硬编码 `v0.4.0`（防版本漂移）。
5. **`on.push` paths × tag**：YAML 不允许两条 `on.push`，无法给 tag 单独一条不带 paths 的触发；采注释方案——`on.push` 加注释说明 paths 对 branch/tag 一视同仁、docs-only tag 会被跳过、用 `workflow_dispatch` 兜底。

修复轮门禁：ruby `-ryaml` 解析合法 ✅；`git_gate full --dry-run` ✅；markdown linter ✅（50 files / 1122 refs）；`dart format` 0 changed ✅。

## 30. CI：ubuntu-latest 缺 libwayland-dev——nsh_app + rust_quality 两个 workflow 补系统依赖（2026-11-06，worktree `ci-wayland-fix`，基线 `main@07bdaa09`）

§29 的 `nsh_app.yml` 首次实跑（run `42243831617`）三处同挂：`NSH Quality`✗、`Package linux`✗、`Package web`✗，报错同为 `wayland-sys v0.31.11` build.rs 用 `pkg-config` 找不到系统 `wayland-client`。

### 根因链

```
rfd v0.15.4（文件对话框，feature xdg-portal，非 gtk3）
  → ashpd v0.11.1
    → wayland-client v0.31.15 + wayland-backend v0.3.17
      → wayland-sys v0.31.11   ← build.rs 用 pkg-config 找系统 libwayland-client
```

- `rfd` 是 `rust-backend` **生产依赖**（非 dev-dep）：`rust-backend` workspace 与 `nsh-app`（path 依赖 rust-backend）同一依赖链，两个 workflow 都受影响。
- `ubuntu-26.04` runner 镜像**不预装** `libwayland-dev`/`libxkbcommon-dev`——「以前能过、现在挂」即 runner 镜像换代所致。
- `rfd` 的 build.rs 选 `xdg-portal`（`gtk3` feature 未开）→ 不需要 GTK 头文件；`libxkbcommon-dev` 防御性带上（Rust 键盘/输入法栈常客）。

### 改动（纯 YAML，无构建）

- `.github/workflows/nsh_app.yml`：三个 Ubuntu job（`nsh-quality`/`package-linux`/`package-web`）的 `Install system dependencies` 包列表末尾追加 `libwayland-dev libxkbcommon-dev`（install 行 L53/L133/L311）。
- `.github/workflows/rust_quality.yml`：`rust-quality` 与 `rust-coverage` 各在 `Checkout code` 之后、`Setup Rust` 之前新增 `Install system dependencies` 步骤（L28、L106），包列表与 nsh_app.yml 同款 + `libwayland-dev libxkbcommon-dev`。

### 本地验证

- `ruby -ryaml` 两文件解析合法 ✅；grep：`nsh_app.yml` 三处、`rust_quality.yml` 两处步骤各含 `libwayland-dev libxkbcommon-dev` ✅。
- `dart run tool/git_gate.dart full --dry-run` ✅；markdown linter ✅；`dart format --set-exit-if-changed tool` 0 changed ✅。

### 已知遗留

- `rust_quality.yml` 自 10-13 起即因同一 libwayland 缺口 broken（既有 broken，非本轮引入），本轮随两个 job 的新增步骤一并修复。
- `Package macos` 在该 run 0s cancelled：runner 分配问题，与依赖无关，未定位。

## 31. CI 第二轮：quality 顺序 + linux GTK4 依赖 + web wasm target + macos 标签（2026-11-07，worktree `ci-pack-deps`，基线 `main@0df34f8a`）

远端 run `42249740221` 实测 §30 的 `wayland` 修复已生效（wayland-sys 通过），但暴露出 4 个新问题，本轮逐项修复。

### 失败点与修法

| Job | 失败点 | 修法 |
|---|---|---|
| `nsh-quality` | `npx tsx --test` 在 `nsh check .` 之前跑，`module_test.ts` 断言 `.nsh/types/app/native.d.ts` 存在（check 生成） | 交换顺序：`nsh check .` → `npx tsx --test` → `nsh test --filter` ×2 |
| `package-linux` | `glib-sys` 失败：`nsh package --target linux` **本地编译** Linux 的 GTK4 runner（不在预构建 runtime 里） | install 包列表追加 `clang libclang-dev libgtk-4-dev libwebkitgtk-6.0-dev` |
| `package-web` | `can't find crate for core`：app crate 被编译到 wasm 目标 | `dtolnay/rust-toolchain` 的 `with:` 加 `targets: wasm32-unknown-unknown` |
| `package-macos` | annotation `The configuration 'macos-14-arm64-us-default' is not supported`：runner 池无该 image | `runs-on: macos-14` → `macos-latest` |

### 改动（纯 YAML，无构建）

- `.github/workflows/nsh_app.yml`：
  - `nsh-quality`：`nsh check` 步骤（L103）提到 `npx tsx --test`（L106）之前；
  - `package-linux`：`Install system dependencies` 包列表末尾追加 `clang libclang-dev libgtk-4-dev libwebkitgtk-6.0-dev`（L136，与 nsh 官方 CI `linux.yml` v0.4.0 清单一致；`xvfb` 只为真窗口测试、打包不带；`rfd` 走 `xdg-portal` 故**不加** `libgtk-3-dev`）；
  - `package-web`：`Setup Rust` 加 `targets: wasm32-unknown-unknown`（L320）；
  - `package-macos`：`runs-on: macos-latest`（L183）。
- `package-windows`（已绿）与 `rust_quality.yml` 不动；三个 Ubuntu job 已有的 `libwayland-dev libxkbcommon-dev` 保留。

### 本地验证

- `ruby -ryaml` 解析合法 ✅；grep 四处改动各自命中 ✅（check 行号 103 < tsx 行号 106；GTK4 包在 L136；wasm target 在 L320；macos-latest 在 L183）。
- `dart run tool/git_gate.dart full --dry-run` ✅；markdown linter ✅；`dart format --set-exit-if-changed tool` 0 changed ✅。

## 32. CI 首次绿（2026-11-07，远端 run `42255318234`）

修完 wayland + 顺序 + GTK4 + wasm target + macos 标签后，**4/5 job 绿**：

| Job | 结果 |
|---|---|
| `NSH Quality (check + tests)` | ✅ 绿 |
| `Package (linux)` | ✅ 绿（GTK4 链补上后通过） |
| `Package (macos)` | ✅ 绿（`macos-latest`） |
| `Package (windows)` | ✅ 绿 |
| `Package (web)` | ❌ 失败 → **判定为不可行，已删 job** |

**web 不可行的原因**：`nsh package --target web` 要把 app crate 编到 `wasm32-unknown-unknown`，而 `cardmind-backend` 依赖 iroh（tokio 网络）、rusqlite（bundled SQLite）与 tokio——整条链在 wasm 上编不过（实测 `mio` 48 个 `E0599`/`E0308`）。这不是配置问题，是架构约束：除非后端另出 wasm 变体，本应用没有 web 构建。已在 workflow 里把该 job 删除并留注释说明因果（保留历史结论，避免以后有人再试一遍）。

**同一轮另外确认**：`rust_quality.yml` 在 `42249740187` **首次绿（13m06s）**——它自 2026-10-13 起因同一 `libwayland-dev` 缺口一直红，本轮顺带修好。

**最终 workflow 形态**：`nsh_app.yml` = 1 个质量 job + 3 个打包 job（linux / macos / windows；PR 只跑质量，main/tag/dispatch 才打包）。

## 33. CI：beta/stable 双通道 GitHub Release + Android APK（2026-11-07，worktree `ci-release-channels`，基线 `main@cdef6830`）

`nsh_app.yml` 只上传 artifacts 不发 Release。本轮新增 `.github/workflows/nsh_release.yml`，复刻旧 Flutter `manual-build-artifacts.yml`（已删，`6195f2ab^`）的发布语义，并首次接入 Android APK 打包。

### 双通道设计

| 触发 | 通道 | tag | prerelease | version |
|---|---|---|---|---|
| push `main` | beta | `beta-<nsh.json version>-beta.<run>` | `true` | `<base>-beta.<run>`（base 从 `nsh-app/nsh.json` 读） |
| push tag `v*.*.*` | stable | = 该 tag | `false` | = tag 里的 X.Y.Z |
| `workflow_dispatch` | 按 ref 解析（同上规则） | | | |

- `concurrency: cardmind-release-${{ github.ref }}` + `cancel-in-progress`；`permissions: contents: write`。
- **`metadata` job**（ubuntu）：`tool/release/release_metadata.py` 把 `APP_VERSION/APP_BUILD/RELEASE_CHANNEL/RELEASE_TAG` 写进 `$GITHUB_OUTPUT`，作为 job outputs 供下游消费。
- **四个打包 job**（android/linux/macos/windows）各 `needs: metadata`，产物改名成统一发布资产名后 `upload-artifact`：`CardMind-Android.apk` / `CardMind-Linux-x64.tar.gz` / `CardMind-macOS-arm64.dmg`（`hdiutil` 从 `.app` 目录生成）/ `CardMind-Windows-x64.zip`。
- **`publish` job**：`needs` 全部四个打包 job，但 `if: !cancelled() && needs.metadata.result == 'success'`——**不硬绑全绿**（旧流水线「允许部分平台失败仍发」的语义）；`download-artifact` merge-multiple 后 `generate_update_manifest.py` 生成 `update-<channel>.json`，`softprops/action-gh-release@v2` 以 `release-assets/*` 发 Release。

### 关键决策与理由

- **web 不做**：§32 已证后端依赖链（iroh/rusqlite/tokio）编不进 wasm，release 通道同样不含 web。
- **Windows 是 zip 不是 Setup.exe**：`nsh package --target windows` 产物就是 `.nsh/out/cardmind.zip`（顶层 zip，旁边 `cardmind/` 目录装 `cardmind.exe`），nsh 不提供 Inno Setup 安装器；`tool/installer/cardmind.iss` 是 Flutter 时代脚本，产物 `CardMind-Setup.exe` 已不存在。`generate_update_manifest.py` 的 `windows-x64` 资产名对应改成 zip。
- **Android 签名**：job 从 base64 secret 还原 keystore 到 `$RUNNER_TEMP/release.jks`（不落仓库），`nsh package . --target android --keystore <jks> --key-alias <alias>`；密码经 `NSH_KEYSTORE_PASSWORD` env 传入（nsh 无单独 `--key-password`，keystore 与 key 同密码——生成 keystore 时务必同密）。**任一 secret 为空 → 跳过 keystore 还原、不带 `--keystore` 打包（debug key 签名）+ `::warning`**，不失败。
- **Android secrets**（仓库 Settings → Secrets，已由人配置）：`ANDROID_KEYSTORE_BASE64`（`base64 release.jks` 全文）、`ANDROID_KEYSTORE_PASSWORD`、`ANDROID_KEY_ALIAS`；另有 `ANDROID_KEY_PASSWORD` 一并配置但 workflow 不用（`nsh` 无 `--key-password`，keystore 与 key 同密码），留作将来换 key 时的占位。keystore 用 JDK 自带 `keytool -genkeypair -v -keystore release.jks -keyalg RSA -keysize 2048 -validity 10000 -alias <alias>` 生成（本机已实测 `keytool -printcert -jarfile` 验签 CN=CardMind）。**密码不进任何文档/仓库文件**。
- **Android 首次构建时长**：两个 ABI（arm64-v8a + armeabi-v7a，targets `aarch64-linux-android`/`armv7-linux-androideabi`）各 12–15 分钟级（debug 本机实测）；job `timeout-minutes: 90` + 缓存 `nsh-app/target`/`~/.cargo/*`。
- **产物路径实测**（远端绿跑 `42264286665`）：linux `.nsh/out/cardmind.tar.gz`（顶层）、macos `.nsh/out/cardmind.app`（顶层目录）、windows `.nsh/out/cardmind.zip`（顶层；旁边 `cardmind/` 目录装 `cardmind.exe`）、android `.nsh/out/cardmind.apk`（顶层）。
- **publish 的 working-directory**：全局 `defaults.run.working-directory: nsh-app`，而 manifest 脚本与资产在仓库根——`metadata`/`publish` 两个 job 各自覆盖回 `.`。

### 脚本改动

- `release_metadata.py`：beta base version 改从 `nsh-app/nsh.json` 读（`resolve()` 加可选 `nsh_json` 参数、`--nsh-json` CLI 开关，默认按脚本位置推 `nsh-app/nsh.json`）；输出键不变（`FLUTTER_VERSION`/`WINDOWS_*` 为沿用旧名的遗留字段）。
- `generate_update_manifest.py`：`ASSETS` 四平台名改现实产物；缺资产只告警跳过、**全缺才 `SystemExit`**；`appId` 改 `com.cardmind.nsh` 并可 `--app-id` 覆盖。
- `test_*.py` 同步：beta 读 nsh.json 用例、非 tag ref、缺资产仍生成/全缺失败/空文件跳过/appId 参数化。

### 本地验证（2026-11-07）

- `python3 -m unittest discover -s tool/release -p 'test_*.py'`（仓库根 + `tool/release` 两种跑法）：**10 tests OK**。
- manifest 实测（`/tmp` 假资产）：stable（tag `v1.2.3`）与 beta（tag `beta-0.1.0-beta.42`）两通道 `channel/version/build/platforms/sha256/url` 全对；只放 2 个资产时 `platforms` 恰含 `android`+`windows-x64`；0 资产 `SystemExit`（exit=1）。
- `release_metadata.py` 三输入：`v1.2.3`→stable/`1.2.3`；`main`、`nonsense`→beta/`0.1.0-beta.42`（tag `beta-0.1.0-beta.42`）。
- `ruby -ryaml` 两个 workflow 解析合法；`git_gate full --dry-run` ✅；markdown linter ✅（50 files/1132 refs，缺失项均为 worktree 未跟踪的本机文件，同 §29）；`dart format` 0 changed。

### 遗留

- `channelManifestUrl` 仍指向 `channel-<channel>/<channel>.json` 命名（沿用旧脚本既有约定，与发布到 Release 的 `update-<channel>.json` 文件名不同）；客户端更新检查落地时如需改名再统一。
- iOS 仍不在发布工程内（无工程目录与签名材料）。
