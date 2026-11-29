# Acceptance

CodexOrc is **PARTIALLY DELIVERED**. Full acceptance requires independent native Chat review and unattended continuation. See [BLOCKERS.md](BLOCKERS.md).

| Gate | Status | Evidence |
| --- | --- | --- |
| G01 Windows build | PASS | Tauri built the x64 release and NSIS bundle. |
| G02 Install and launch | PASS | Windows installed the bundle and started its native WebView2 window. Closing the window kept the tray process alive. The uninstaller removed the disposable installation. |
| G03 Nexus project and worker functionality | PASS | The installed app created a project and a worker chat in the calculator repository and ran real Codex. |
| G04 Codex authentication | PASS | The installed App Server returned the existing official ChatGPT account. A fresh sign-in interaction was outside this smoke run. |
| G05 GPT-6.2 Sol and High | PASS | The live catalog listed GPT-6.2 Sol with High and the real App Server thread response verified both settings. |
| G06 Existing native Chat conversation | NOT_VERIFIED | No existing native project conversation was supplied for the acceptance run. The saved original-link path was exercised with a fixture identity. |
| G07 Native Chat Extra High | NOT_VERIFIED | Native selection can be attested by the owner. The app has no provider API for its effective setting. |
| G08 ChatGPT to Codex task | NOT_VERIFIED | Two fixture commands dispatched to real Codex. The native Chat side was not present. |
| G09 Codex to ChatGPT result | NOT_VERIFIED | A real worker result and review package were prepared in the installed app. Neither was sent to a native conversation. |
| G10 ChatGPT to Codex file | NOT_VERIFIED | The native picker staged the fixture document byte for byte, and real Codex read its heading. No actual native Chat artifact was supplied. |
| G11 Codex to ChatGPT file | NOT_VERIFIED | The installed outbox prepared five result and evidence attachments. Upload into a native conversation was not observed. |
| G12 ChatGPT file request | NOT_VERIFIED | An imported fixture request staged the intended local file once and rejected traversal. No real native Chat request was supplied. |
| G13 Visible live progress | PASS | The installed WebView displayed the GPT-6.2 Sol worker, the Running state, and streamed text during round two. |
| G14 No additional model for monitoring | PASS | Heartbeat checks read local state and App Server events. No model call is used to monitor progress or completion. |
| G15 Independent ChatGPT rejection | BLOCKED | The acceptance fixture produces a real failure. No independent native Chat review was observed. |
| G16 Unattended rework | BLOCKED | The native Chat response must be imported by the owner. |
| G17 Existing worker context | PASS | Both real turns used thread `01a2264f-5f14-7700-89f0-5981a8117cf7` with distinct turn IDs. |
| G18 Independent ChatGPT acceptance | BLOCKED | Requires a real native reviewer and the blocked autonomous handoff. |
| G19 Multiple workers and isolation | PASS | Two real Codex turns overlapped in distinct Git worktrees. One continued to completion after the other was interrupted. |
| G20 Recovery and deduplication | PASS | A duplicate file request created one delivery. After restarting the installed app, the original thread resumed, the accepted goal and pending delivery remained, and the app refused an unconfirmed resend of the uncertain delivery. |
| G21 Permissions and cancellation | NOT_VERIFIED | The installed app rejected traversal and a Windows junction and received the actual interrupted turn status. Automated permission tests passed. A new protected action prompting for live user approval was not exercised. |
| G22 Automated tests | PASS | 38/38 frontend test files and 124/124 Rust tests passed. |
| G23 Local commits | PASS | Implementation commit `50f9874` and App Server lifecycle commit `e588a6e` descend from the pinned Nexus baseline. |
| G24 Autonomous end to end | BLOCKED | Current supported native Chat capabilities do not provide resume-on-completion, external message delivery or response completion events for a bound native Chat. |

## Installed calculator run

Windows 11 build 26200 with WebView2 ran the unsigned NSIS installer. SHA-256 of the installer is `22ADC0B6A8916B996F5504B82DCF59B422052658C978D683AF335492E22E8DB6`.

Round 1 turn `01a2264f-61d6-77c2-8aca-0d5a97ae7802` implemented the controlled failure. Node.js returned exit 1. Addition passed and multiplication returned 0 instead of 6. A fixture review rejected AC02. Round 2 turn `01a22650-c58b-7660-a423-e5664fd92627` fixed multiplication. The same Node.js test command returned exit 0 with both tests passing. The isolated repository recorded fixture commit `8e40034`. The fixture supplied the review messages and did not contact native ChatGPT.

After restarting, the original worker completed turn `01a22651-9a1e-7c51-a8fa-b53716557195`. Codex confirmed interruption of concurrent turn `01a22651-9c06-7f83-bf7d-9c172b3b5de3` in the other worktree.

The executable protocol fixture is in [scripts/smoke-installed.mjs](scripts/smoke-installed.mjs).
