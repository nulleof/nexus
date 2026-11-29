# Architecture

The pinned Nexus baseline provides the Tauri 2 shell, React project tree and chat UI, local project storage, worktrees, native account profiles, permission cards, and the Codex App Server stream decoder. CodexOrc adds an assisted ChatGPT workspace and a Rust bridge in `app/src-tauri/src/codexorc`.

The bridge uses the Nexus project ID as its isolation key. A project root and linked Git worktrees provide worker working directories. The bridge validates each rooted file request, rejects links and sensitive path components, and stages immutable content-addressed files in LocalAppData. The same process owns project state, registered worker runs, and delivery acknowledgments.

An imported command batch is checked for version, shape, project, source, role, goal, task and correlation. The owner approves a visible goal contract before task assignment can start. A dependency-aware scheduler starts workers only on disjoint workspaces with the configured concurrency limit. The controller enforces wall time and review iteration limits. Codex tool requests use explicit approval and Windows contains scoped worker processes in a Job Object.

Codex account discovery, model catalog, thread start/resume, turn status, usage, and interruption use the installed App Server protocol. The bridge resolves GPT-6.2 Sol from the live catalog, verifies High in the thread response, and correlates terminal events with the persisted thread and turn. The native goal stores the worker objective in a paused state so the project scheduler controls turn and review boundaries. The Product Goal is accepted independently through a structured review of its evidence.

The bridge saves project snapshots atomically under `%LOCALAPPDATA%\CodexOrc\orchestration`. Known Codex turns can be reconciled from persisted App Server history after interruption. An uncertain Chat delivery requires a human check before a resend. The Windows shell can hide in the tray. Quit ends local execution and preserves pending state for recovery.

The original native conversation is opened in the official ChatGPT surface. Assisted transfers have explicit import, prepare, and acknowledgment actions. There is no additional model in the protocol parser, scheduler, or status monitor. See [BLOCKERS.md](BLOCKERS.md) for the native Chat capability boundary.
