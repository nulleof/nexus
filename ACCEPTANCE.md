# Acceptance

Overall disposition: **PARTIALLY DELIVERED**. Native Chat automation is blocked by the capabilities documented in [BLOCKERS.md](BLOCKERS.md). The target requires actual independent native Chat review and unattended continuation.

| Gate | Status | Evidence |
| --- | --- | --- |
| G01 Windows build | PASS | Tauri built the x64 release and NSIS bundle. |
| G02 Install and launch | PASS | Windows installed the bundle and started its native WebView2 window. |
| G03 Nexus project and worker functionality | PASS | The installed app created a project and a worker chat in the calculator repository and ran real Codex. |
| G04 Codex authentication | PASS | The installed App Server returned the existing official ChatGPT account. A fresh sign-in interaction was outside this smoke run. |
| G05 GPT-6.2 Sol and High | PASS | The live catalog listed GPT-6.2 Sol with High and the real App Server thread response verified both settings. |
| G06 Existing native Chat conversation | NOT_VERIFIED | No existing native project conversation was supplied for the acceptance run. The saved original-link path was exercised with a fixture identity. |
| G07 Native Chat Extra High | NOT_VERIFIED | Native selection can be attested by the owner. The app has no provider API for its effective setting. |
| G08 ChatGPT to Codex task | NOT_VERIFIED | A fixture replaced native Chat output. Codex execution and local dispatch are exercised independently. |
| G09 Codex to ChatGPT result | NOT_VERIFIED | The prepared review outbox is implemented. Native conversation delivery requires an owner handoff in a real chat. |
| G10 ChatGPT to Codex file | NOT_VERIFIED | The desktop import path is implemented. Transfer from an actual native Chat artifact remains unverified. |
| G11 Codex to ChatGPT file | NOT_VERIFIED | Staging is implemented. Uploading to the original native conversation requires an owner handoff. |
| G12 ChatGPT file request | NOT_VERIFIED | The protocol accepts scoped requests. A real native Chat request has not been exercised. |
| G13 Visible live progress | NOT_VERIFIED | The App Server sends correlated progress. Installed UI progress verification is pending. |
| G14 No additional model for monitoring | PASS | Heartbeat checks read local state and App Server events. No model call is used to monitor progress or completion. |
| G15 Independent ChatGPT rejection | BLOCKED | The acceptance fixture produces a real failure. No independent native Chat review was observed. |
| G16 Unattended rework | BLOCKED | The native Chat response must be imported by the owner. |
| G17 Existing worker context | NOT_VERIFIED | The app binds a resumable Codex thread. Final round-two runtime verification is pending. |
| G18 Independent ChatGPT acceptance | BLOCKED | Requires a real native reviewer and the blocked autonomous handoff. |
| G19 Multiple workers and isolation | NOT_VERIFIED | Nexus worktree tests pass. Parallel operation with multiple live workers requires a dedicated run. |
| G20 Recovery and deduplication | NOT_VERIFIED | Internal state recovery and duplicate-message tests pass. Installed restart verification is pending. |
| G21 Permissions and cancellation | NOT_VERIFIED | Backend access and permission regressions pass. Live interruption and Windows junction cases require additional evidence. |
| G22 Automated tests | PASS | 38/38 frontend test files and 124/124 Rust tests passed. |
| G23 Local commits | NOT_VERIFIED | Implementation commit is pending. |
| G24 Autonomous end to end | BLOCKED | Current supported native Chat capabilities do not provide resume-on-completion, external message delivery or response completion events for a bound native Chat. |

The installed-app fixture is in [scripts/smoke-installed.mjs](scripts/smoke-installed.mjs). Fixture commands imitate the content a user imports from ChatGPT. Real Codex turns and real Node.js test output verify the implementation side.
