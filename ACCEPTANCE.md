# Acceptance

## ChatGPT Plan Usage and provider isolation for Windows 0.25.7

| Gate | Status | Evidence |
| --- | --- | --- |
| 1. Official authentication | BLOCKED | The Windows sign-in screen and signed-out guard are verified. Live user consent, granted plan scope, account catalog, a completed streamed response and another request after restart still require an eligible account. The probe is available in **ChatGPT → ChatGPT Plan Usage**. |
| 2. Product conversation | BLOCKED | The direct Product Director is gated by Gate 1. The synthetic test has no conversation history or repository access. |
| 3. Autonomous loop | BLOCKED | No live direct Product Director has issued a handoff or reviewed a real worker result for this release. The existing Codex worker and assisted review runs are documented below. |
| 4. Recovery and isolation | NOT_VERIFIED | Local regressions cover duplicate review dispatch, project scope, missing evidence, interrupted streams and worker Auto and manual overrides. Real OAuth refresh, revocation and recovery need Gate 1. The C7 semantic scope limitation remains. |
| 5. Installed Agent Browser | PASS | After an NSIS update from 0.25.6, the installed app found Node 24.11.1, npm 11.6.2 and Chrome. A controlled registry 503 failed cleanly. Retry resolved and loaded Playwright MCP 0.0.85 in an isolated path containing spaces, Cyrillic and Japanese characters. Chrome opened a controlled local page, shut down and saved the tab. After a Nexus restart, the app reused the runtime with zero npm requests. |
| 6. Provider isolation | PASS | The installed app checked bound and unbound projects and rejected Auto, explicit Codex and regeneration on product chats before recording a message. An explicitly registered worker resolved to `CODEX_WORKER`. Frontend regression tests also cover new drafts, restored chats and continuation with both blocked Product Director identities. |

Automated checks passed for 38 JavaScript test files, 137 Rust unit tests, frontend formatting and the production Vite build. The installed test entrypoints are `--windows-plan-routing`, `--windows-browser` and `--windows-browser-restart` in [scripts/smoke-installed.mjs](scripts/smoke-installed.mjs). See [BLOCKERS.md](BLOCKERS.md) for the official authorization steps and Preview constraints.

The unsigned x64 NSIS package `NEXUS_0.25.7_x64-setup.exe` was built with SHA-256 `30F00BD44911AEEC8042D87C84FBC83BE05AA8B1DF163C570088983B6AD9013E`.

## Standalone Chat and scope acceptance for Windows 0.25.6

**Autonomous delivery: BLOCKED.** Project membership belongs to Nexus. The live [transport spike](BLOCKERS.md#standalone-chat-feasibility-for-0256) verified two ordinary standalone guest Chat turns through the in-app browser's WebMCP tools. The return payload and unattended next-turn paths for an external Nexus installation are still blocked.

| Check | Status | Evidence |
| --- | --- | --- |
| E1–E3 Nexus starts a standalone conversation, submits it, and real Chat responds | BLOCKED | In the separate browser experiment, native WebMCP dispatched two turns and both generated real ordinary Chat answers. No deployed Nexus adapter requested the turns. |
| E4–E5 Structured result reaches Nexus and is correlated | BLOCKED | The page returned dispatch, real message IDs and terminal state. It did not return the synthetic JSON as a tool payload. No authenticated model-callable callback was exercised. |
| E6 Second standalone conversation | PASS in browser | `start_conversation` and submission produced a different guest conversation ID and completed answer. Provider access from an unattended Nexus process remains unverified. |
| E7 No ChatGPT Project link | PASS | Both browser turns were standalone, and the Nexus settings contract permits both native URLs to be absent. |
| F1 Create a local Nexus project without a ChatGPT Project | PASS | Project storage and bridge configuration use the local project ID. The optional links have independent defaults and existing bindings round-trip. |
| F2–F6 Product discussion, no writes during discussion, explicit authorization, and native handoff | BLOCKED | The browser marker exchange exercised transport only. There is no verified native result channel for discovery or authorization. The Windows product draft guard preserves the draft and launches no Codex fallback. |
| F7–F10 Automatically select, launch, show progress, and collect execution | BLOCKED for autonomous flow | Local execution and the existing router have separate verification. No Chat-authenticated handoff could trigger these steps. |
| F11–F16 Automatic standalone review, correction, final acceptance, and unified timeline | BLOCKED | No native result channel or unattended review turn exists in Nexus. Assisted reviews and a local capsule cannot establish Chat acceptance or a native logical timeline. |
| G Standalone continuity with a fresh Chat for each turn | BLOCKED | Two independent guest chats were observed. No cross-conversation product decision, authorization, milestone or criterion was transferred by Nexus. |
| H Interleave isolated projects and reject malformed or cross-project callbacks | BLOCKED | There is no production callback handler to exercise. Local protocol, rooted-path and review revision tests are separate checks. |
| I1 Restart recovery | PASS locally | The release executable recovered two diagnostic reviews, both verified model selections and the original worker thread. Rust recovery tests mark uncertain turns for reconciliation. |
| I2–I3 Plugin disconnection and expired authorization | BLOCKED | The available Chat browser was signed out and no authenticated callback connection was mounted. |
| I4–I5 Duplicate callbacks and unavailable physical chats | BLOCKED | Assisted imported review duplicates are rejected locally. No live native callback or replacement conversation recovery is implemented. |
| I6–I7 Interrupted execution and missing artifacts | PASS locally | Rust recovery retains the known turn ID without redispatch. Missing or out-of-scope evidence paths are rejected locally. |
| I8 Automatic Codex routing | PASS locally | The release executable selected `gpt-6.2-sol` with `medium` effort for both isolated implementation and correction turns. The router and catalog regression tests pass. |
| I9 Manual Codex model overrides | PASS locally | The Rust catalog tests preserve valid model selection and reject unavailable explicit overrides. |
| I10 Existing project migration | PASS locally | Migration tests preserve the native project and conversation history while defaulting the local route to `AUTO`. Legacy contracts remain readable without granting write scope. |
| I11 JavaScript and Rust regression suites | PASS | 38 JavaScript test files and 134 Rust unit tests passed. Frontend formatting and production build passed. |
| C7a Verify an explicit write set against Git | PASS locally | The real Git test covers dirty initial checkouts, authorized changes across iterations, untracked and staged changes, and commits that later restore a protected file. In the release executable, a fixture-created out-of-scope file stopped the goal for human review after a real Codex turn. The bridge staged no task artifacts and created no review delivery. |
| C7b Full enforcement of semantic implementation scope | FAIL | Git checks run after edits. The App Server sandbox provides the preventive repository boundary and read-only dispatch when the approved list is empty. The check cannot prove semantic limits inside an approved file or detect activity outside Git-visible state. |
| Windows x64 NSIS package | PASS | Standard Tauri build produced unsigned `NEXUS_0.25.6_x64-setup.exe`. SHA-256 `C55F03F4ECDDD9E86DC33D91013FD2B805E8F20FD600677C5D81338D9552D050`. The release executable launched in isolated WebView2 profiles. |

The first worker in each checkout needs a clean Git baseline. Changes beyond the allowlist stop the goal for human review and are left in place for inspection. Missing structured scope prevents approval or dispatch. See the [protocol](PROTOCOL.md) and [project settings schema](schema/nexus-project-settings.schema.json).

The Windows positive fixture used thread `01a22766-185c-7e23-b59a-cb667b5505a3`. The host test observed AC02 fail after `01a22766-1d87-7701-9c76-46bfc5c258cd`, then both tests passed after `01a22766-ef69-7610-b58c-a5fac5cf3f98`. The fixture committed `9ecf315`. The separate negative fixture added `outside-scope.txt` after turn `01a22766-29c7-7351-bb0c-6df23dc5be7e` began. The task ended in `ERROR` and the goal in `HUMAN_REQUIRED`. Both profiles first saved the standalone preference with no provider links. Local reviews in the positive run came from the fixture and supplied no evidence of native Chat acceptance.

## ChatGPT-first requirements for Windows 0.25.5

**Overall: BLOCKED.** Full acceptance requires real ChatGPT Chat and Codex sessions with zero manual transfers. The [transport gate](BLOCKERS.md) prevents Nexus from submitting and receiving a completed turn in a specific native ChatGPT Project. Local tests and assisted fixtures cover the worker and recovery components only.

| Check | Status | Evidence |
| --- | --- | --- |
| A1 Save the project without a conversation link | PASS | The bridge test `project_link_is_sufficient_to_save_identity_and_attach_conversation_later` round-trips persisted state and retains the same logical ID when a conversation is later attached. This is a local binding check. |
| A2–A4 Start native Chat in the bound project and keep discussion read-only | BLOCKED | The primary composer requires the native transport. The Windows draft guard rejects the automatic send, retains the draft, and starts no Codex chat for a blocked bound project. |
| A5–A7 Authorize the agreed scope and automatically dispatch the native handoff | BLOCKED | The available handoff is a manually imported response. A local approval and fixture message cannot establish end-to-end acceptance. |
| A8–A9 Observe an automatic worker and completed implementation | BLOCKED | The native handoff cannot start the requested run. Existing standalone Codex execution is covered independently. |
| A10–A13 Deliver results, obtain an independent review, correct and reach acceptance | BLOCKED | No supported native Chat return channel or completed-response reader was established. |
| B1–B4 Force a new conversation, deliver the context and evidence and initiate review | BLOCKED | No exposed integration can create the conversation inside the bound native project and submit the review turn. The existing reviewed fixture only proves local capsule construction. |
| B5–B10 Verify continuity, correction, acceptance, membership and a unified timeline | BLOCKED | The project transport and native completed responses are required to exercise all six checks. |
| C1 Restart during implementation | PASS | The local recovery test `restart_preserves_review_and_marks_unconfirmed_effects` preserves the known turn ID and marks the interrupted run for reconciliation without redispatching it. Native end-to-end recovery is blocked. |
| C2 Restart during review | PASS | Local capsules round-trip and reproduce the exact reservation. A prepared delivery with unknown receipt becomes `UNCERTAIN`. Native review recovery is blocked. |
| C3 Missing prior native Chat conversation | BLOCKED | Nexus keeps the project and capsule, but automatic creation of a new native conversation in that project is unavailable. |
| C4 Expired native authentication | BLOCKED | The native connection and its authentication state are unavailable to Nexus. |
| C5 Missing evidence | PASS | Local path tests reject a missing file and the assisted protocol rejects missing artifact references before dispatch. Native artifact exchange is blocked. |
| C6 Unsupported integration capabilities | PASS | The capability command reports `autonomous: false` and `NATIVE_PROJECT_TRANSPORT_UNAVAILABLE`. The composer test verifies that no Codex chat is created as a substitute. |
| C7 Unauthorized scope expansion | FAIL | The assisted path gates work on an approved contract and constrains its repository root. The permitted change scope inside that root is free text in the worker prompt. The bridge lacks an independent check that can reject every materially expanded correction. |
| C8 Duplicate handoffs | PASS | The local review test imports the same response twice and records one correction. Native response deduplication remains blocked. |
| C9 Interrupted sessions | PASS | The local recovery test retains the known turn and does not repeat an uncertain execution. Native Chat interruption remains blocked. |
| C10 Incorrect project binding | PASS | Local tests reject a different project-qualified ChatGPT link and a spoofed domain. Provider membership verification is blocked. |
| D1–D2 Auto for implementation and correction | PASS | The isolated Windows fixture completed both real Codex turns. Auto selected `gpt-6.2-sol` with `medium` effort for each. The correction request came from a fixture review. |
| D3 Preserve existing routing | PASS | The frontend routing regression tests pass. The background worker reuses the server-side complexity, tier, and Codex selection policy on the configured account. |
| D4–D5 Explicit overrides and unavailable model fallback | PASS | `worker_routes_supported_effort_and_preserves_manual_choices` verifies compatible Auto fallback, and rejects unavailable explicit models and unsupported manual effort. These are local cases. |
| D6–D7 Effective settings and restart | PASS | App Server confirmed both settings. The restarted executable recovered both turn records, the confirmed settings and the existing thread. The WebView displayed the restored review history. |
| D8–D9 No fixed model and no manual selection required | PASS | Worker routing defaults to Auto using the live catalog. Codex CLI compatibility no longer requires a specific model or depth. |
| Native Chat Extra High | BLOCKED | The native model picker documents Extra High where available. No supported connector verified the effective setting for a native turn on this account. |
| Windows x64 NSIS package | PASS | The standard `scripts/build-windows.ps1` command produced the unsigned `NEXUS_0.25.5_x64-setup.exe`. SHA-256 `C2D0739FA6CF68B9CDB124B902BCEEAA475247D9C004C2AC60E70A2EA9572F81`. |
| Automated regression suite | PASS | 38 JavaScript test files, 132 Rust tests, frontend formatting and the production frontend build passed. |

The 0.25.5 Windows executable opened a real WebView2 window and saved a project-only link in an isolated profile. The separate official Codex App Server catalog probe returned a ChatGPT account and ten catalog entries. It was a read-only probe of the Codex catalog.

The first packaged smoke launch hit a workspace-routing discovery timeout before a Codex turn. A new isolated profile with a Git working directory at launch progressed through both turns on `01a2274d-cc38-7cc1-aeef-73966b5cd879`. Turn `01a2274d-d080-72c0-aa4f-3273610f36ff` produced the planned multiplication failure. Turn `01a2274e-cfd8-7031-ab66-8c48eb273c5d` corrected it. The host fixture runner observed the first failure and both final passes. The fixture recorded commit `2e57523`, staged five evidence files and imported deterministic review decisions. Restart restored both reviews and their worker settings with no duplicate deliveries. The smoke test used artificial ChatGPT project links and did not exercise NSIS installation, ChatGPT Chat, or live manual model overrides.

## Historical Windows diagnostics

The Windows ChatGPT coordination workflow is **PARTIALLY DELIVERED**. Full acceptance requires independent native Chat review and unattended continuation. See [BLOCKERS.md](BLOCKERS.md).

| Gate | Status | Evidence |
| --- | --- | --- |
| G01 Windows build | PASS | Tauri built the x64 release and NSIS bundle. |
| G02 Install and launch | PASS | Windows installed the bundle and started its native WebView2 window. Closing the window kept the tray process alive. The uninstaller removed the disposable installation. |
| G03 Nexus project and worker functionality | PASS | The installed app created a project and a worker chat in the calculator repository and ran real Codex. |
| G04 Codex authentication | PASS | The installed App Server returned the existing official ChatGPT account. A fresh sign-in interaction was outside this smoke run. |
| G05 GPT-6.2 Sol and High | PASS | The live catalog listed GPT-6.2 Sol with High and the real App Server thread response verified both settings. |
| G06 Existing native Chat conversation | NOT_VERIFIED | An authenticated native project and primary conversation were requested. Binding and restoration were exercised with fixture identities. |
| G07 Native Chat Extra High | NOT_VERIFIED | Native selection can be attested per review conversation. The app has no provider API for the effective setting. |
| G08 ChatGPT to Codex task | NOT_VERIFIED | An initial assignment and a corrective task derived from a fixture review dispatched to real Codex. Native Chat delivery was not exercised. |
| G09 Codex to ChatGPT result | NOT_VERIFIED | The installed app prepared an actual worker result, capsule and review package. Native Chat receipt was not observed. |
| G10 ChatGPT to Codex file | NOT_VERIFIED | The native picker staged the fixture document byte for byte, and real Codex read its heading. No actual native Chat artifact was supplied. |
| G11 Codex to ChatGPT file | NOT_VERIFIED | The installed outbox prepared five result and evidence files and opened their collection folder. Upload into a native conversation was not observed. |
| G12 ChatGPT file request | NOT_VERIFIED | An imported fixture request staged the intended local file once and rejected traversal. No real native Chat request was supplied. |
| G13 Visible live progress | PASS | The installed WebView displayed the GPT-6.2 Sol worker, the Running state, and streamed text during round two. |
| G14 No additional model for monitoring | PASS | Heartbeat checks read local state and App Server events. No model call is used to monitor progress or completion. |
| G15 Independent ChatGPT rejection | BLOCKED | The live Codex fixture produced a real failure. Project-scoped delivery and receipt remain blocked for autonomous rejection. An owner-mediated native rejection was not exercised. |
| G16 Unattended rework | BLOCKED | Importing the native response requires the owner. The local correction is automatically scheduled once validation succeeds. |
| G17 Existing worker context | PASS | Both real turns used thread `01a2264f-5f14-7700-89f0-5981a8117cf7` with distinct turn IDs. |
| G18 Independent ChatGPT acceptance | BLOCKED | Actual independent native acceptance remains unverified in assisted mode and blocked for the autonomous cycle. |
| G19 Multiple workers and isolation | PASS | Two real Codex turns overlapped in distinct Git worktrees. One continued to completion after the other was interrupted. |
| G20 Recovery and deduplication | PASS | A duplicate file request created one delivery. After restarting the installed app, the original thread resumed, the accepted goal and pending delivery remained, and the app refused an unconfirmed resend of the uncertain delivery. |
| G21 Permissions and cancellation | NOT_VERIFIED | The installed app rejected traversal and a Windows junction and received the actual interrupted turn status. Automated permission tests passed. A new protected action prompting for live user approval was not exercised. |
| G22 Automated tests | PASS | 38/38 frontend test files and 128/128 Rust tests passed for the Windows provider release. |
| G23 Local commits | PASS | Implementation commit `50f9874` and App Server lifecycle commit `e588a6e` descend from the pinned Nexus baseline. |
| G24 Autonomous end to end | BLOCKED | Available plugin targets cannot pin a new conversation to the bound project. No authorized native Chat completion and result interface was established. |

## Installed calculator run

Windows 11 build 26200 with WebView2 ran the unsigned NSIS installer. SHA-256 of the installer is `22ADC0B6A8916B996F5504B82DCF59B422052658C978D683AF335492E22E8DB6`.

Round 1 turn `01a2264f-61d6-77c2-8aca-0d5a97ae7802` implemented the controlled failure. Node.js returned exit 1. Addition passed and multiplication returned 0 instead of 6. A fixture review rejected AC02. Round 2 turn `01a22650-c58b-7660-a423-e5664fd92627` fixed multiplication. The same Node.js test command returned exit 0 with both tests passing. The isolated repository recorded fixture commit `8e40034`. The fixture supplied the review messages and did not contact native ChatGPT.

After restarting, the original worker completed turn `01a22651-9a1e-7c51-a8fa-b53716557195`. Codex confirmed interruption of concurrent turn `01a22651-9c06-7f83-bf7d-9c172b3b5de3` in the other worktree.

## Project continuation acceptance

| Gate | Status | Evidence |
| --- | --- | --- |
| PC01 Project-first binding | PASS | Installed app bound a fixture project and its primary conversation after explicit confirmation. The original single-conversation API remains available. |
| PC02 Conversation chain and deduplication | PASS | The installed fixture retained the primary and two review records with links between rounds. Reimporting the first result dispatched one correction in total. |
| PC03 Deterministic context capsule | PASS | A Rust test reproduced the stored package after serialization. The live worker fixture generated a capsule with the exact approved contract, revision and evidence. |
| PC04 Actual native project membership | NOT_VERIFIED | The installed app rejected a conflicting project URL. A qualified link still requires explicit confirmation. Membership of a real native chat was not observed. |
| PC05 Separate native conversation review | NOT_VERIFIED | The two separate imported links and responses in the installed test were fixtures. No real ChatGPT reviewer was connected. |
| PC06 Cross-conversation acceptance continuity | PASS | The installed fixture retained the approved contract, earlier rejection and original worker. It refused an obsolete revision before importing the final fixture review. |
| PC07 Automatic local rework after import | PASS | Importing a test rejection with a correction launched a second real GPT-6.2 Sol High turn on the original thread without a separate rework command. |
| PC08 Restart recovery | PASS | After restart, the installed app recovered the project reference, three conversation records, two correlated reviews and the original Codex thread. |
| PC09 Assisted versus autonomous classification | PASS | The installed capability check returned `ASSISTED_PROJECT` with `autonomous: false`. No native provider response was synthesized as evidence. |

### Installed 0.25.2 project run

The unsigned x64 installer installed, launched, stayed in the tray on window close, restarted and uninstalled. Installer SHA-256 is `4CF0D726FB79F6636565378AC16BDB3DA0F83A5AF4B9D3B3CA91998D938CFAEB`.

Real Codex turn `01a22698-1c0e-7492-8300-e0054affbc32` failed AC02 and staged five files. Importing a fixture rejection scheduled turn `01a22699-4ed2-7052-9302-2bc82d9d1329` in the same thread `01a22698-18c7-7210-a111-e835d356c82a`. The corrected implementation passed both tests. The isolated calculator commit is `8b8c9fd`. The two native conversation references and reviews were fixture data. Extra High for both records remained `UNVERIFIED`.

The executable fixture uses `--project` followed by `--project-restart` in [scripts/smoke-installed.mjs](scripts/smoke-installed.mjs).

## Manual operations per assisted project review

The normal first-attempt walkthrough has 12 required operations for a review with evidence. In Nexus, copy the request and open the project, open the attachment folder, paste the conversation link, confirm membership, paste the completed response and import it. In ChatGPT, open a separate chat or branch, paste the request, attach the staged files together, submit, copy the conversation link and copy the completed response.

Selecting Extra High in ChatGPT and attesting it in Nexus add two operations. Attesting that the prepared attachments were sent adds one. The full walkthrough therefore has 15 operations. This is a workflow count. Native account clicks have not been measured in a live ChatGPT project. One-time binding, optional early conversation recording, evidence follow-ups and recovery are additional.

## Windows Codex provider acceptance for 0.25.3

| Scenario | Status | Evidence |
| --- | --- | --- |
| Standard Windows Node.js and per-user setup | PASS | The packaged application found Node.js v24.11.1 and `C:\Program Files\nodejs\npm.cmd` and queried the configured npm prefix. The test ran with a non-elevated token. |
| Compatible native CLI and existing authentication | PASS | The Start menu launch connected OpenAI Codex through the catalog action. It reused the existing executable and the current official sign-in without queuing an installer. The same check passed with the official npm `codex.cmd` shim on PATH and with a native npm-installed executable located through a custom `.npmrc` prefix outside PATH. |
| Fresh npm-installed Codex and Unicode paths | PASS | Starting with no discoverable Codex, the packaged app installed official `@openai/codex` 0.172.0 in a per-user prefix containing spaces, Cyrillic and Japanese characters, refreshed discovery and reused the existing sign-in. |
| Missing npm | PASS | A packaged test profile with Node and no npm displayed the repair instructions for the npm component. |
| Failure, cancellation and retry | PASS | The controlled registry first returned HTTP 503, then held a request for cancellation, then redirected to the official npm registry. The same application session completed the subsequent retry. |
| Signed-out App Server catalog | PASS | With an empty Codex configuration, the installed npm binary exposed GPT-6.2 Sol High and reported that OpenAI sign-in was required. A new device-login flow was outside this credential-preservation check. |
| Real worker and rework | PASS | The installed app ran two real GPT-6.2 Sol High turns on the same thread. The independent fixture runner observed AC02 fail, then both tests pass. The app staged five artifacts and dispatched one correction after importing the fixture review twice. |
| Restart and project state | PASS | Restarting from the Start menu restored the conversation chain, two review records and the original worker. No duplicate deliveries were present. |
| Shell commands inside the worker on the verification host | BLOCKED | OpenAI's Windows provisioning service rejected the worker shell. The independent fixture runner launched Node for the acceptance checks. See [BLOCKERS.md](BLOCKERS.md). |

The installed fixture uses the `--windows-provider-existing`, `--windows-provider-fresh` and `--windows-provider-no-npm` modes in [scripts/smoke-installed.mjs](scripts/smoke-installed.mjs). Each uses a disposable app data folder. The failure fixture controls npm responses on loopback. The successful download comes from the official npm registry. The Start menu shortcut and application package were produced by NSIS.

The unsigned x64 installer SHA-256 is `F967A45DEDC95DD1CBC772815BD30540621635AE8F7BE561B0D51804A324C87B`. The regression suite passed 38 frontend suites and 128 Rust tests.

The `--project-host-tests` fixture recorded turns `01a226e2-05a8-7572-a369-9f536755e0c6` and `01a226e3-3f6d-7bd1-9ef0-84495ec1f08f` on thread `01a226e2-038f-7ab3-ade3-24152ef94dfd`. It verified the preserved acceptance contract and restored the state with `--project-restart`. The ChatGPT links and reviews were fixtures.
