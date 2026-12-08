# Siskin UI Interaction Migration Plan

> **Status:** Approved-for-planning; implementation requires switching out of Plan mode.
>
> **Scope:** Migrate the native GPUI page shell and interaction architecture to the final
> `docs/design/index.html` design. This plan deliberately stops before real model inference,
> Siskin Agent task execution, and external Provider adapters.
>
> **Primary design contracts:**
>
> - `docs/design/index.html` — final interactive visual baseline
> - `docs/design/siskin-v1-redesign.md` — IA and behavioral specification
> - `.claude/skills/siskin-ui-redesign/SKILL.md` — mandatory UI workflow and constraints
>
> **Current baseline:** branch `master`, HEAD `b8a8e64`. The working tree already contains
> extensive user changes and untracked UI/Agent files. Do not reset, rebase, delete, or
> overwrite them. Every implementation step must review its own diff against this baseline.

---

## 0. Objective and Definition of Done

### Objective

Replace the current hybrid terminal/Agent sidebar UI with the approved terminal-first workspace:

```text
62px app header
├── 236px session navigation
└── main canvas
    ├── 43px workspace tab strip
    ├── 42px project/path toolbar
    ├── terminal pane tree by default
    └── opt-in 315px Inspector
        ├── Assistant
        ├── Tasks
        └── Changes
```

The result must look and behave like the final HTML page, while retaining existing real terminal
behavior: PTY, VT rendering, IME, tabs, pane trees, terminal search, OSC 133 command history,
and read-only Git review.

### Definition of Done for this migration

1. The default desktop view is a full-width terminal canvas with no permanent AI/Git panel.
2. The native header, session rail, tab strip, project toolbar, status bar, and Inspector align
   visually and spatially with `docs/design/index.html` at the reference viewport.
3. The Inspector is explicitly opened and has mutually exclusive Assistant, Tasks, and Changes
   views. It never displays all three surfaces simultaneously.
4. Every visible state is truthful:
   - Shell command status is labelled as OSC 133/shell state.
   - Siskin Agent is labelled as an independent runtime, not a model or external CLI.
   - External Provider discovery is not labelled as an enabled Adapter.
5. Settings is a real page under the persistent header and follows the final settings IA.
6. Model, API key, and actual Agent execution controls are **not** claimed functional unless their
   secure runtime implementation exists. This migration may show configuration UI states only.
7. Every desktop state below has a freshly captured native screenshot and is compared to the HTML:
   light default terminal, dark terminal, Assistant Inspector, Tasks Inspector, Changes Inspector,
   Siskin Agent settings, External Providers settings, and narrow window.
8. `cargo fmt --check`, Clippy with warnings denied, full tests, build, structure check, and
   `git diff --check` pass.

### Explicitly out of scope

- Calling any model endpoint or persisting credentials.
- Sending prompts, project source, terminal output, or Git data to a model.
- Siskin Agent task execution, tool calls, permission approval, transcript persistence, or queues.
- External Provider adapters, external CLI lifecycle inference, or third-party config mutation.
- Automated installation beyond the existing reviewed plan mechanism.
- File editor/LSP/debugger, Git write operations, SSH client, or image terminal protocols.

---

## 1. Invariants

These invariants apply to every implementation step.

### Product invariants

- Siskin Agent, model, external Provider, shell command, project, session, tab, and pane remain
  separate typed concepts.
- An installed executable means only that PATH discovery found it.
- OSC 133 records only shell command state; they never become Agent lifecycle state.
- Native default UI remains terminal-first; opening contextual information never destroys terminal
  focus, selection, scroll position, or focused pane.
- Narrow windows hide the Inspector before shrinking the terminal to an unreadable width.
- Git review remains read-only (`status` and `diff` only).

### Security invariants

- UI does not call process, filesystem, network, or secret APIs directly.
- No UI control accepts arbitrary shell text for process execution.
- No API key/configuration form is wired to durable storage until a dedicated secure-storage design
  and implementation has been approved.
- No source or terminal context leaves the process automatically.
- All install actions show exact source, program, args, destination, side effects, confirmation,
  bounded logs, and recovery path before anything executes.

### Engineering invariants

- `domain/` remains pure; `app/` orchestrates; `io/` owns system boundaries; `ui/` renders.
- Existing non-UI user changes are preserved.
- Stable debug selectors cover every newly interactive element.
- Comments explain only non-obvious constraints or safety boundaries. Do not add file-header
  boilerplate, timestamp blocks, or narration of obvious rendering code.

---

## 2. Current-State Mapping

| Current surface | Current file(s) | Target replacement | Migration rule |
| --- | --- | --- | --- |
| Header | `src/ui/header.rs` | Final 62px header | Keep brand/theme actions; add project context and clear global action placement. |
| Session tabs | `src/ui/sidebar.rs` | 43px canvas tab strip | Tabs contain tabs only. Remove project breadcrumb/settings from this strip. |
| Current sidebar | `src/ui/sidebar.rs` | 236px session rail | Sessions are grouped; pane leaves must not appear as independent tabs. |
| Terminal shell | `src/ui/workspace.rs`, `terminal.rs`, `ui/mod.rs` | Canvas + 42px path toolbar | Preserve real pane rendering; recalculate exact grid geometry. |
| Agent sidebar | `src/ui/agent_sidebar.rs`, `assistant_panel.rs` | 315px opt-in Inspector | Replace old card/sidebar framing; tab views are mutually exclusive. |
| Session inspector | `src/ui/inspector.rs` | Remove/consolidate into Inspector | Avoid two competing right-side panel systems. |
| Task list | `src/ui/agent_sidebar.rs` | Inspector Tasks / Shell commands group | Keep OSC 133 data but rename and separate it from Agent task state. |
| Changes panel | `src/ui/changes_panel.rs` | Inspector Changes | Keep read-only Git operations and diff semantics. |
| Settings | `src/ui/settings/*.rs` | Persistent-header settings page | Reorder categories; create Siskin Agent vs External Providers split. |
| Agent Provider catalog | `src/domain/agent_catalog.rs`, `app/agent_providers.rs` | External Providers settings | Preserve discovery/install preview, but do not imply Adapter enabled. |

---

## 3. Implementation Sequence

All steps are serial unless explicitly marked otherwise. Do not begin the next step until its
visual and automated exit criteria are met.

### Step 1 — Freeze the final interaction contract

**Goal:** Convert the latest HTML interaction into an implementation-ready state inventory.

**Files to inspect/update**

- `docs/design/index.html`
- `docs/design/siskin-v1-redesign.md`
- `.claude/skills/siskin-ui-redesign/SKILL.md`
- Add `docs/design/native-state-matrix.md`

**Tasks**

1. List every final HTML interactive control, source state, target state, keyboard path, and
   disabled/empty/error state.
2. Eliminate duplicate or ambiguous controls from HTML before native work begins.
3. Confirm the settings pages contain complete product states, not “demo”, “coming soon”, or
   “being designed” language.
4. Document the exact interaction boundaries for unavailable runtime functions:
   configuration state is allowed; fake execution/result state is not.
5. Capture HTML screenshots at 1440×900 and 960×640 for each required page/state.

**Verification**

```bash
node --check /tmp/opencode/siskin-demo.js
# Start a local static server; open final HTML in a fresh tab.
git diff --check -- docs/design
```

**Exit criteria**

- State matrix and screenshots exist.
- HTML contains no unused icon-only action without an explicit user outcome.
- HTML contains no “Demo/演示/示例/正在设计” product text.
- User approves the final HTML state inventory.

**Rollback**

No Rust changes. Revert only design artifacts if approval changes.

---

### Step 2 — Introduce a typed Workspace UI state model

**Goal:** Make the final shell representable before moving views.

**Files**

- Add `src/domain/workspace_ui.rs`
- Update `src/domain/mod.rs`
- Update `src/app/mod.rs`, `src/app/state.rs`, `src/app/workspace_ops.rs`
- Add `src/tests/workspace_ui.rs`, register it in `src/tests/mod.rs`

**Tasks**

1. Define pure state for current project label/path, selected Inspector tab, Inspector open state,
   and workspace display mode.
2. Make mutually exclusive states impossible: Inspector is one container; Assistant/Tasks/Changes
   are its tabs, not parallel sidebars.
3. Preserve current pane focus separately from Inspector visibility.
4. Define pure transitions for opening/closing Inspector, selecting Inspector tabs, entering
   Settings, returning to terminal, and opening Siskin Agent configuration.
5. Do not add model/API key persistence or runtime execution state in this step.

**Tests first**

- Default state is terminal canvas + Inspector closed.
- Opening Inspector preserves active pane id.
- Selecting Tasks/Changes opens Inspector and selects exactly one tab.
- Closing Inspector retains prior pane focus.
- Entering Settings hides Inspector visually but retains its selected tab for restoration.

**Verification**

```bash
cargo test --locked workspace_ui --no-default-features
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

**Exit criteria**

- Typed state has no dependency on GPUI.
- Existing `AgentPanelState` is either migrated or clearly deprecated with no dual source of truth.

---

### Step 3 — Rebuild the terminal-first shell

**Goal:** Native default terminal view matches the HTML spatial contract.

**Files**

- `src/ui/header.rs`
- `src/ui/sidebar.rs`
- `src/ui/workspace.rs`
- `src/ui/mod.rs`
- `src/ui/terminal.rs`
- `src/tests/views.rs`, `src/tests/layout.rs`

**Tasks**

1. Build the exact shell hierarchy: 62px header, 236px session rail, 43px tab strip, 42px path
   toolbar, terminal canvas, status bar.
2. Header contains brand, project context, theme controls, settings action, and “New Agent” entry.
3. Session rail groups Siskin Agent, external agent sessions (empty until implemented), terminal
   sessions, and global actions; preserve session switching behavior.
4. Canvas tabs contain only tabs and tab actions. Project path never appears in tab strip.
5. Path toolbar contains cwd/breadcrumb, scrollback search, and Inspector opener only.
6. Recalculate `refresh_metrics` and terminal bounds using actual chrome sizes and conditional
   rail/Inspector widths. No legacy gutter constants or stale header offsets remain.
7. Preserve current terminal mouse, IME, grid, selection, scrollback, and pane split behavior.

**Tests first**

- Default native view has session rail, tabs, toolbar, terminal grid, no Inspector.
- Grid bounds begin below actual header/tab/toolbar and right of actual session rail.
- Session rail selection focuses correct tab/pane.
- New terminal inherits cwd and returns keyboard focus to terminal.
- At 960×640 Inspector is hidden before terminal content is squeezed.

**Desktop visual evidence**

- Light default terminal screenshot at reference viewport.
- Dark default terminal screenshot at reference viewport.
- 960×640 terminal screenshot.

**Verification**

```bash
cargo test --locked views layout panes session --no-default-features
cargo build --locked
python3 scripts/capture_window.py <window-id> /tmp/opencode/siskin-shell.png
```

**Exit criteria**

- Visual comparison matches HTML hierarchy and proportions.
- No black selected tabs, permanent right panel, mixed tab/breadcrumb row, or card-framed terminal.

---

### Step 4 — Replace the right-side panels with one Inspector

**Goal:** Build the 315px opt-in Inspector without competing legacy panels.

**Files**

- `src/ui/agent_sidebar.rs` → replace/rename to Inspector shell
- `src/ui/assistant_panel.rs`
- `src/ui/changes_panel.rs`
- `src/ui/inspector.rs` → merge/remove after migration
- `src/app/agent_sidebar.rs`
- `src/tests/agent_sidebar.rs`, `src/tests/git_changes.rs`, `src/tests/views.rs`

**Tasks**

1. Introduce one 315px Inspector shell with Assistant, Tasks, and Changes tabs plus close action.
2. Remove glass-card treatment, shadow, duplicated title bars, and permanent panel behavior.
3. Assistant tab is a truthful Siskin Agent configuration/context state only:
   no fake conversation, no model claim, no Git empty state.
4. Tasks tab visually groups:
   - Siskin Agent tasks: explicit “no tasks / runtime not configured” state;
   - Shell commands: current OSC 133 entries with clear source label.
5. Changes tab reuses read-only Git status/diff implementation.
6. Consolidate or remove old session inspector to eliminate duplicated right-side information
   architecture.

**Tests first**

- Inspector defaults closed.
- Tabs are mutually exclusive.
- Tasks tab labels shell state as OSC 133 command state.
- Changes tab retains existing non-repository, clean, list, diff, and untracked states.
- Assistant tab contains no Git state and no fake Agent transcript.

**Desktop visual evidence**

- Assistant configuration state screenshot.
- Tasks screenshot.
- Changes list and diff screenshots.

**Exit criteria**

- Exactly one right-side contextual container exists.
- `Ctrl+Shift+I` and visual Inspector action share the same transition.

---

### Step 5 — Rebuild Settings IA and native interactions

**Goal:** Settings match final HTML structure and all page interactions are native-client semantics.

**Files**

- `src/settings.rs`
- `src/ui/settings/mod.rs`
- `src/ui/settings/appearance.rs`
- `src/ui/settings/fonts.rs`
- `src/ui/settings/shell.rs`
- Add `src/ui/settings/agent.rs`, `src/ui/settings/providers.rs`, `src/ui/settings/about.rs` if
  needed to keep file limits clean
- `src/app/prefs_ops.rs`
- `src/tests/views.rs`, `src/tests/preferences.rs`

**Tasks**

1. Keep header visible on Settings and use a 236px settings category rail.
2. Final categories: General, Appearance, Terminal & Font, Siskin Agent, External Providers,
   Shortcuts, About & Diagnostics.
3. Implement native font picker using `cx.text_system().all_font_names()` plus existing mono font
   filtering and searchable selection. Do not use browser APIs.
4. Font choice applies immediately, recomputes terminal metrics/PTY size, and persists via existing
   preferences workflow.
5. Siskin Agent page contains complete configuration UI states only:
   runtime readiness, model dependency form, context policy, permission policy, task queue,
   diagnostics. Do not persist API keys or perform network calls in this UI-only migration.
6. External Providers page separates discovered executable, install plan availability, and Adapter
   state. Never label installed CLI as enabled adapter.
7. About & Diagnostics shows truthful version, configuration location, terminal backend, Git mode,
   and Siskin Agent configuration status.
8. Save labels use actual existing persistence state; no fake “saved” state.

**Tests first**

- System mono font list is searchable and selection updates active font/metrics.
- Settings page does not send arrow/input events to terminal.
- Siskin Agent settings never start external CLI.
- Provider install preview requires confirmed typed plan and uses no arbitrary shell text.
- Save label represents current window / saving / saved / failure truthfully.

**Desktop visual evidence**

- Appearance, Terminal & Font picker, Siskin Agent, Providers, and Diagnostics screenshots.

**Exit criteria**

- Every final HTML settings route has a native counterpart with a real or clearly constrained state.
- No “demo / example / in design” copy remains in production UI.

---

### Step 6 — Integrate final theme tokens and icon language

**Goal:** Native app matches HTML light/dark identity and meets contrast constraints.

**Files**

- `src/theme/palettes.rs`
- `src/theme/tests.rs`
- `src/theme/glass.rs`
- `src/ui/icons.rs`
- affected UI files

**Tasks**

1. Finalize Paper/Graphite palettes against final HTML tokens; do not modify a color in isolation.
2. Test text, cursor, accent, border, glass and terminal ANSI contrast at all supported opacity
   levels.
3. Map existing common actions to a consistent Lucide-like 1.5–2px stroke vocabulary in
   `src/ui/icons.rs`.
4. Replace mixed Unicode/emoji/fill icon usage on final surfaces; plain `+`, `×`, and text labels
   remain acceptable when they are clearer than icons.
5. Remove unapproved glass/shadow/card styling from terminal shell and Inspector.

**Verification**

```bash
cargo test --locked theme --no-default-features
cargo test --locked --no-default-features
cargo clippy --locked --all-targets -- -D warnings
```

**Exit criteria**

- All contrast and glass tests pass.
- Light/dark screenshots visually match final HTML tone and hierarchy.

---

### Step 7 — Desktop acceptance and cleanup

**Goal:** Prove the native UI matches the final HTML and remove transitional paths.

**Tasks**

1. Launch native app on X11/Wayland desktop and capture every required state.
2. Compare each capture with HTML at matching viewport. Record remaining deviation, owner, and
   reason; no untracked visual mismatch is accepted.
3. Remove obsolete Agent-sidebar and legacy Inspector code only after the new Inspector has full
   test coverage.
4. Update `README.md`, `docs/agent-sidebar.md`, `docs/git-changes.md`, and changelog to describe
   only shipped behavior.
5. Re-run full Definition of Done.

**Verification**

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --no-default-features
cargo build --locked
python3 scripts/check_structure.py --max-lines 400 --max-fn-lines 60
git diff --check
```

**Exit criteria**

- All required screenshots captured and reviewed.
- Full checks pass.
- No UI documentation claims unavailable Siskin Agent execution or Provider Adapter support.

---

## 4. Dependency Graph

```text
Step 1 (final contract)
  └─ Step 2 (typed workspace state)
       └─ Step 3 (terminal-first shell)
            └─ Step 4 (single Inspector)
                 ├─ Step 5 (settings IA)
                 └─ Step 6 (theme/icon polish)
                      └─ Step 7 (desktop acceptance + cleanup)
```

Steps 5 and 6 can proceed in parallel only after Step 4 is merged, provided separate branches or
worktrees are used and both rebase on the same Inspector/state contract before integration.

---

## 5. Plan Mutation Protocol

- **Insert a step:** Add an ID between dependencies (for example `4a`) and state which exit
  criterion caused the insertion.
- **Split a step:** Preserve its original invariants and redistribute each test/visual criterion.
- **Skip a step:** Document why its user-visible state is no longer required and remove related
  HTML state before removing native work.
- **Change scope:** Update both `docs/design/index.html` and this plan before changing Rust.
- **Discovery of unavailable runtime:** Keep UI truthful, mark it as out of scope, and do not use
  external Provider behavior as a substitute.
