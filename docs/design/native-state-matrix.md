# Native UI State Matrix

`docs/design/index.html` is the approved final interaction baseline. This
matrix translates every final page and transition into a native implementation
contract. It does not claim that model inference, Siskin Agent execution, or
external Provider adapters already exist.

## Shell

| State | Entry | Visible surface | Focus / keyboard | Exit / recovery |
| --- | --- | --- | --- | --- |
| Default terminal | Application launch, return from settings | Header, 236px session rail, 43px tabs, 42px path toolbar, terminal canvas | Active pane owns typing, selection, scrollback | Open Inspector, Settings, another session, split pane |
| Session selected | Click rail session, `Ctrl+Tab` | Selected rail row and active tab/pane | Selected pane owns terminal focus | Select another session |
| New terminal | Rail `+`, tab `+`, `Ctrl+Shift+N` | New tab and focused terminal | New PTY gets focus and inherits source cwd | Close session with existing confirmation semantics |
| Terminal search | Path-toolbar search, `Ctrl+Shift+F` | Scrollback search control over focused pane only | Search owns keys until close | Esc restores prior terminal focus |
| Narrow terminal | Window under Inspector threshold | Rail may compact; Inspector hidden; terminal stays readable | Active pane unchanged | Resize wide restores the previously opened Inspector tab; a closed Inspector stays closed |

## Inspector

| State | Entry | Visible surface | Truth source | Exit |
| --- | --- | --- | --- | --- |
| Closed | Default | No right panel | Workspace UI state | Inspector opener / `Ctrl+Shift+I` |
| Assistant | Header New Agent, Inspector opener | 315px Assistant tab | Siskin Agent runtime configuration/task state only | Close, Tasks, Changes, Settings |
| Tasks | Task count, Inspector Tasks tab | Agent task group plus separate Shell command group | Siskin runtime; OSC 133 command cache | Assistant, Changes, close |
| Changes | Inspector Changes tab | Git status list/diff | Existing read-only Git view | Assistant, Tasks, close |

### Assistant state contract

| Runtime state | Copy | Allowed action | Disallowed claim |
| --- | --- | --- | --- |
| Needs configuration | “Siskin Agent needs configuration” | Open Siskin Agent settings | Running model, fake transcript, external CLI fallback |
| Ready | Composer and selected context | Create Siskin Agent task | External Provider Adapter implied enabled |
| Running | Task summary, cancel, queue | Queue next prompt | Shell command state presented as Agent state |
| Waiting confirmation | Approval request and impact | Approve/reject | Silent command/file write |
| Completed/failed | Result/diagnostic | Continue/retry/copy diagnostic | Unverified outcome |

## Settings

| Category | Entry | Required final interactions | Persistence truth |
| --- | --- | --- | --- |
| General | Settings rail | Desktop integration, config location | Existing preference state |
| Appearance | Settings rail | Light/dark/system, accent, glass | Immediate preference application |
| Terminal & Font | Settings rail | Search system mono fonts, select font, change size, set shell | Font change recalculates PTY grid and persists existing settings |
| Siskin Agent | Settings rail / Assistant CTA | Runtime readiness, model endpoint/key/model id, tools, permissions, queue | No API key persistence/network call until secure runtime step exists |
| External Providers | Settings rail | PATH discovery, install preview, Adapter status | Installed CLI != enabled Adapter |
| Shortcuts | Settings rail | Read-only action/key matrix | Same action identifiers as command palette |
| About & Diagnostics | Settings rail | Version, config path, terminal backend, Git mode, Agent readiness | Local values only |

## Explicit action mapping

| HTML control | Native action/state transition | Existing basis |
| --- | --- | --- |
| Header project selector | `WorkspaceUi::project_switcher_open` (UI-only initially) | cwd/session data |
| Header New Agent | `WorkspaceUi::open_inspector(Assistant)` then Agent config/task decision | agent runtime state |
| Session rail | Select tab + restore focused pane | `select_session`, `restore_pane_focus` |
| Path toolbar Inspector icon | `WorkspaceUi::toggle_inspector` | replace `toggle_agent_sidebar` use for this surface |
| Inspector tabs | `WorkspaceUi::select_inspector_tab` | replaces split `AgentPanelTab`/session inspector ownership |
| Font selector | native system font picker/search | `cx.text_system().all_font_names`, `mono_fonts` |
| Model configuration | open controlled form; later secure storage and test connection | new runtime config, out of current UI-only scope |
| Provider install | typed audited plan preview | `InstallPlan`, `agent_install` |

## Screenshot checklist

The following states were verified in HTML on the current approved URL during
Step 1. Native implementation must capture the same states after each matching
step; browser HTML screenshots are a design reference, not native evidence.

- Light default terminal.
- Dark default terminal.
- Assistant Inspector configuration state.
- Tasks Inspector state.
- Changes Inspector state.
- Appearance settings.
- Terminal & Font settings and searchable system font picker.
- Siskin Agent configuration form.
- External Providers list.
- 960px narrow terminal.
