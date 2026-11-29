# Changelog

Short history of NEXUS Desktop. The original per-version notes (in Russian) are in [docs/history](docs/history).

## Unreleased

- Windows 0.25.7 isolates Product Director routing from Codex model selection. An unavailable product provider leaves the draft in place and shows its blocker. Registered workers and imported Codex sessions retain their execution route.
- Adds a separate ChatGPT Plan Usage sign-in and synthetic Responses API test for Windows. Live account verification is required before enabling the direct Product Director or its review loop.
- Fixes Windows Agent Browser setup by reusing native Node/npm discovery and the installed Google Chrome. The pinned Playwright runtime is installed on demand without downloading Chrome.
- Windows 0.25.6 makes both native Chat links optional in local bridge configuration. The standalone Chat feasibility report records browser submission and completion, and the unverified external return path. Assisted runs require an explicit write list and stop for human review when Git shows a scope violation.
- Windows 0.25.5 can save a ChatGPT Project link before a native chat exists and shows the transport blocker for autonomous use. The assisted Codex scheduler selects from the account's live model catalog using Nexus's server-side policy and the worker's explicit model preference.
- The fork’s Windows build uses the NEXUS name in the app and installer and offers Codex as its only execution provider.
- Fix: actions under long answers are visible again (the edge fade no longer clips them).
- An answer interrupted by quitting or restarting Nexus is no longer lost: on the next start it appears in its chat as a stopped answer with “Continue”.
- Answers and the team summary are split into paragraphs: each separate agent message starts a new block instead of running into one wall of text.
- Permission requests stand out: amber edge and glow while they wait.
- Fix: “New chat” and the project “+” work while another chat is answering.
- Separate branch per chat: «Parameters → Working copy → Separate branch (git worktree)» runs the chat's agents in its own `git worktree` (`NEXUS/worktrees/<chat>/<repo>`, branch `nexus/<title>-<id>`), so several chats can change one repository in parallel without touching the main checkout. Untracked local files listed in `.worktreeinclude` (`.env`, certificates…) are copied into each new worktree.
- «Changes» tab in the side panel: changed files with +/− counts and a coloured diff, against the branch start (worktree) or HEAD (project folder); commit, discard a file's uncommitted changes (second click confirms) and merge the chat branch into the main checkout (`--no-ff`, aborted cleanly on a conflict).
- «Terminal» tab: run commands in the chat's folder (its worktree when it has one) with streamed output, exit code, history (↑/↓) and Stop / Ctrl+C. Agents never use it.
- Message queue: a message written while an answer is being generated waits above the composer (Enter or «Queue») and is sent when the chat is free; queued messages can be edited, removed, or sent at once with «Interrupt and send», which stops the current answer and keeps its text.
- Branch a chat from any answer («Branch the chat»), and edit any earlier request: the edit continues in a new branch of the chat, the original stays as it was.
- Automations: prompts on a schedule (once, every N minutes, daily, on weekdays) in a project — in one chat or a new chat each run (optionally on its own git branch), in Discussion or Execution with permissions. They run while Nexus is open, count as a task source for working with the window closed, and appear in push notifications like other tasks.
- Skills: `SKILL.md` instructions offered to every agent, whatever the provider — Nexus's own, the project's (`.nexus/skills`, shared through git) and Claude Code's (`~/.claude/skills`). `/name` in a message passes the whole skill, so text-only models can follow it too.
- Memory: durable facts for all projects or one, given to every agent. Agents can only propose a fact (a `nexus-memory` block shown as a card); you decide whether to save it.
- `nexus` command and Nexus MCP server: `nexus ask / send / read / stop / automations` from a terminal or script, and `nexus mcp` for Claude Desktop, Claude Code, Codex and Cursor. Installed from «Channels → Local API»; uses the local API with the token from the Keychain. The local API gained `/v1/projects`, `/v1/chats`, `/v1/chats/<id>/messages`, `/v1/chats/<id>/stop` and `/v1/automations`.
- Fix: suggesting an MCP server for a request that mentions Jira, Linear, Notion… never ran (`suggestMcp` was not imported).
- Custom channels: connect any transport (WebRTC, Matrix, an internal messenger…) as a plugin — an executable that talks line-delimited JSON over stdin/stdout. Protocol: docs/CHANNEL_PLUGINS.md.
- Fix: “Model” and “Parameters” work again in a new (draft) chat; the choice is applied when the first message creates the chat.
- Fix: Claude now asks for permission in the chat (Jira and other MCP tools, file writes) instead of being refused silently.
- Cleaner question card; padding in the expanded “Preparing the answer” strip.

## 0.25.1 — 2026-11-16
- Fix: the MCP tab was empty; its progress now shows in the activity strip.
- The browser panel opens only when the agent acts on a page, not when it just looks at an empty tab.
- Spacing between MCP preset buttons.

## 0.25.0 — 2026-11-16

- MCP presets for Linear, Notion, Sentry, Supabase, Vercel, Asana and Airtable; when a request mentions a service (or a Jira issue key) that is not connected, Nexus adds its server and offers to connect it in one click.
- MCP servers in “Agents and connections”: connect Atlassian (Jira, Confluence) or any remote MCP server once, sign in through the provider's page, and every agent gets its tools (each call confirmed in the chat).
- Answer details show what tools returned and when a tool was refused or failed.
- Fix: short replies like “1” or “yes” are routed by the task they answer, so Auto no longer hands a tool task (Jira, fixing code) to local Qwen.
- Fix: Codex requests to use MCP tools (Atlassian/Jira and others) now show a permission card instead of being refused silently.
- Chat import no longer brings in Nexus's own agent runs (“You are NEXUS…”, “Original user task:”, Codex context blocks); such chats imported earlier are cleaned up when the import dialog opens.

## 0.24.1 — 2026-11-16

- Account names (Personal, Work…) can be renamed: click the name on the account card.

## 0.24.0 — 2026-11-16

- Telegram: answers appear live while being written (private chats), and the bot has a button menu — keyboard for the main actions, buttons to pick a project, agent and mode and to allow or deny agent requests.
- The projects sidebar slides in and out; tree branches unfold smoothly.
- Downloads and checks in “Agents and connections” stay visible after leaving their page or closing the dialog, with progress and a way back.

## 0.23.0 — 2026-11-16
- Within a provider, the account with the most usage limit left answers.
- Model ratings can be shared with the team through the project folder (`.nexus/model-ratings/`, counts only); teammates' ratings feed Auto routing for that project.
- Auto learns from you: answers you rate, thank for or move on from count for the model; corrections and later “this does not work” count against it. Among equal candidates the choice is probabilistic (Thompson sampling), so lower-ranked models still get second chances.
- Verified catalog agents (Copilot, Kimi, Cline, Amp, OpenCode and others) take part in Auto as equals; your ratings decide how often they are used.
- Fix: the routing arbiter now actually receives the tree's shortlist at send time.
- Projects can be deleted from their menu (second click confirms); files in the project folder are not touched.
- Frosted glass on messages, the composer and the projects panel (solid when the system asks for reduced transparency or more contrast).
- The scene background is drawn in WebGL with sub-level smoothing: no more rings in the dark gradient; blurred mist and rays no longer show as a mosaic.
- New answering effect: a smooth arc of light with travelling pulses from the persona to the message, and a turning aurora rim with a soft glow around the message being written (replaces the jagged lightning).
- Smooth motion everywhere: state transitions on buttons, tabs and fields, dialogs and menus animate in, the side panel slides in, new messages rise into place; respects “Reduce motion”.
- Side panel icon buttons share one quiet style; browser tabs match the panel tabs.

## 0.22.0 — 2026-11-15
- Files named in answers without their folder, with a partial path or with an example path open anyway: the match closest to the project root opens, other matches are clickable, and a note says when the exact path did not exist.
- Interface languages: English, Russian, Spanish, German, French, Portuguese, Simplified Chinese and Japanese. The macOS language is used by default (English if it is not supported); a language picker sits at the bottom of the sidebar.
- New app icon, drawn in the macOS 26 squircle shape so Tahoe shows it without the grey plate; README banner and screenshot.
- AGENTS.md, CHANGELOG and release notes are now written in English.
- Import from Claude Code and Codex brings the conversations too: each session becomes a chat of the project (your messages and the agent's text answers; tool calls, injected context and keys are left out). Importing again adds only new sessions; already added projects can be picked to import their chats.
- Auto model choice no longer defaults to Opus: inside a group of close benchmark scores the cheaper tariff wins (subscription models now use their card tariff instead of “unknown”), then the higher score; before, the tie was broken by model ID, so Opus beat a better-scoring Sonnet.
- Routing arbiter: at send time a cheap model (local Qwen, else Claude Haiku or the Codex budget model on the account with most limit left) checks what kind of work the request is and picks from the tree's shortlist; any failure keeps the tree's choice.
- Balance spreads the load: close candidates are weighed by tariff and remaining limit; exhausted agents are skipped. In the execution modes, plain conversation is open to text-only models too.
- Folders in the sidebar can be deleted; their chats and subfolders move one level up.
- Chat history dissolves at the top and bottom edges instead of a dark band (no fade at the very top), and the blur under messages still works.
- Visual cleanup: no neutral grey left in the theme, primary buttons (send, connect, import, choose model) use one accent glass style, no noise textures anywhere; gradients are designed to stay smooth in 8 bits (hue-shifting scene, light-glass messages, near-opaque chrome and dialogs, no faint glows or large shadows); a banding meter for screenshots is in docs/tools.
- Model picker: the list and the model details scroll separately; “Choose this model” is at the top right of the details.
- Sidebar scrollbar appears only when the list overflows and sits at the panel edge; on the start screen the goals block and the connections panel share the right edge.

## 0.21.0 (14 November 2026)
- First public builds: macOS (Apple Silicon and Intel, signed with Developer ID and notarized) and a Windows preview.
- Windows preview: chat with Codex / Claude Code / ACP agents, projects, files and history. Not available on Windows yet: the chat browser for agents, iMessage, macOS notifications and the native file picker; API keys need the macOS Keychain, so API connections are macOS-only for now.
- Chat browser: each chat has its own invisible Chrome with tabs and sign-ins; the side panel opens when an agent uses it, with a live view, clicks and typing; a preview while the panel is hidden. All agents (Claude, Codex, ACP, API) use it through one confirmation gateway.
- Side panel with files: paths in answers and attachments open on the right (code with lines, Markdown, sandboxed HTML, CSV, JSON, images, PDF, media).
- Execution modes: “Execution · with permissions” by default and “Execution · without permissions”.
- Notifications at the top of the window, one card surface with background blur, minimap instead of the scrollbar, scroll fades, project icons, draft new chats, import of projects from Claude Code and Codex, native file/folder pickers, iMessage setup buttons.
- The “Tools” window folded into the chat (task plan next to the paperclip) and project settings (remembered permissions).

## 0.21 (November 2026, earlier work)
- Task channels: Telegram, Discord, Slack, email (IMAP/SMTP), iMessage, GitHub Issues, Linear, a local HTTP API for Siri / Shortcuts, ntfy push and macOS notifications, background mode. See `app/CHANNELS_V021.md`.
- Channel security: random one-time permission codes, no bare "yes" answers from email/trackers, DMARC or aligned DKIM required for email, LAN API limited to discussion mode, API connection limit and request deadline.
- Chat: answer variants and regenerate, edit last request, per-chat drafts, chat search (⌘F), chat list search (⌘K), keyboard shortcuts, day separators, bookmarks, export to Markdown, code highlighting, Mermaid diagrams and chart widgets in answers (charts load on demand), minimap, adjustable text size.
- Projects: context sources (folders, files, links, notes, images) can be set when a project is created; up to 200 sources.
- UI review fixes: crash when opening connections from a chat, composer selectors hidden on narrow windows, fixed-size dialogs, two-step confirmation for destructive actions, consistent composer chips.
- Model selection: Claude Code aliases resolve to exact versions (unless settings override them), coding tasks use the AA Coding Agent Index of the same agent, the model card fills data extraction (GDP.pdf), tool reliability (AutomationBench-AA) and speed; Anthropic default fallback no longer excludes results; short plain questions skip ratings. See `docs/MODEL_BENCHMARKS.md`.
- Auto executors: in Auto, composite requests are split into parts and each part goes to the model rated best for its kind of work, at its own reasoning depth; new per-chat “Auto / Single agent / Team”. Claude Fable 5.2 added to Claude Code by exact ID (CLI 2.1.321+, Auto only with the Quality priority). See `app/UNIFIED_CHAT_V020.md`.
- Repository: English README, CI, single test runner, unused persona assets removed.

## 0.20 (November 2026)
- Unified chat with streaming, Stop / Continue, model and reasoning depth chosen independently with Auto, permission and question cards in the chat.
- Projects, folders, sub-chats, archive and trash; paged history.
- One connections dialog with catalog and accounts; Antigravity ACP, Gemini API, Grok API, local Qwen via Ollama, Goose, custom ACP agents; API keys in Keychain.
- Discussion / Execution modes, rule-based and AI planning, Team mode, post-run verification with one fix attempt.
- WebGL particle portrait built from the Hi3D head scan, thinking lightning, glass UI.
- 0.20.1 Claude Code installer; 0.20.2 immediate refresh after install.

## 0.19 (November 2026)
- Model/account registry from real profiles; Claude statusLine quota and Codex cooldown blocks; failover across up to three accounts on limit errors only.
- 0.19.1 AI planner (validated JSON plan of 1–12 read-only steps) and dependency context between steps.

## 0.17
- Adaptive orchestrator MVP: deterministic decomposition, model tiers, plan preview, sequential read-only execution.
- 0.17.1 quota-aware routing; 0.17.2 project workspaces and chats, Codex runner fixes.

## 0.12 – 0.16
- Experiments with reading Claude usage: Chrome extension bridge (0.11), Accessibility collector (0.12–0.15, native Objective-C in 0.14, diagnostics in 0.15).
- 0.16 Claude Code statusLine collector, the approach that stayed; 0.16.1 parsing fixes.

## 0.6 – 0.9
- 0.6 install actions for npm agents and Aider, account status checks.
- 0.6.1 background sign-in for Claude Code and Codex with isolated profiles.
- 0.7 compact account cards, cancellable auth; 0.7.1 Codex device code flow; 0.7.2 device code parser fix; 0.7.3 Codex quota via `account/rateLimits/read`.
- 0.8 profile-aware task execution.
- 0.9 manual Claude usage snapshot from the web page.

## 0.4 – 0.5
- 0.4.4 Rust compile fixes; 0.5 agent and account manager with isolated profiles.
