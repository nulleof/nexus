# CodexOrc

CodexOrc is a Windows 11 x64 desktop app for coordinating an existing ChatGPT conversation and local Codex workers. It uses the Nexus project, chat, account and worktree interface. Files, goals, evidence and delivery history are stored locally.

## Install and bind a project

1. Run the unsigned `CodexOrc_0.25.1_x64-setup.exe` installer and launch **CodexOrc** from the Start menu. Windows needs WebView2, Git for Windows and access to the official Codex CLI.
2. Sign into Codex with ChatGPT. Reuse the official CLI sign-in with **Current Codex sign-in**, or configure a dedicated Codex profile in **Agents and connections**. The app checks the signed-in model catalog for GPT-6.2 Sol and High.
3. Create a project in the sidebar and select the root of a local Git repository.
4. Open **ChatGPT** in the CodexOrc header. Paste the existing conversation URL from its native ChatGPT project, save, and choose **Open ChatGPT**. Pick **Extra High** in the native composer and record your check in CodexOrc.
5. Create a worker or bind an existing Nexus worker chat. A separate Git worktree is available when creating a worker. Give ChatGPT the project and worker IDs and use the [initialization instructions](prompts/PROJECT_INIT.md).
6. Import the completed `CREATE_GOAL` JSON and approve the displayed contract once. Import `ASSIGN_TASK` and any downloaded ChatGPT files it references. CodexOrc dispatches the task and shows live progress.
7. Prepare the review delivery in the ChatGPT outbox. Paste its text and attach the selected files in the original conversation. Confirm delivery in CodexOrc. Import ChatGPT's completed review and any corrective task.

Native Chat handoffs require user action. The review loop uses the same Codex thread for corrections. See the [native Chat capability matrix](BLOCKERS.md).

Each local project uses one Git repository root and its bound worktrees. Final technical verification and commits inside the connected repository are owner-controlled.

## Develop and build

Install Node.js 22 or newer, a current stable Rust MSVC toolchain, and Visual Studio C++ Build Tools with a Windows SDK. Run the development or production command from the repository root.

```powershell
pwsh -File ./scripts/dev-windows.ps1
pwsh -File ./scripts/build-windows.ps1
```

The build writes the installer to `app/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. Use Windows **Installed apps** or the installed uninstaller to remove the application. Closing the window hides it to the tray. **Quit CodexOrc** exits and saves recoverable state.

```powershell
npm.cmd --prefix app test
npm.cmd --prefix app run format:check
npm.cmd --prefix app run build
cargo test --manifest-path app/src-tauri/Cargo.toml --lib
node scripts/probe-codex.mjs
```

[Specification](CODEXORC_SPEC.md) · [Architecture](ARCHITECTURE.md) · [Protocol](PROTOCOL.md) · [Acceptance](ACCEPTANCE.md) · [Nexus attribution](UPSTREAM.md)
