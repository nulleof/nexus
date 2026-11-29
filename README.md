# CodexOrc

CodexOrc is a Windows 11 x64 desktop app for coordinating a native ChatGPT Project or an existing ChatGPT conversation with local Codex workers. It uses the Nexus project, chat, account and worktree interface. Files, goals, evidence and delivery history are stored locally.

## Install and bind a project

1. Run the unsigned `CodexOrc_0.25.2_x64-setup.exe` installer and launch **CodexOrc** from the Start menu. Windows needs WebView2, Git for Windows and access to the official Codex CLI.
2. Sign into Codex with ChatGPT. Reuse the official CLI sign-in with **Current Codex sign-in**, or configure a dedicated Codex profile in **Agents and connections**. The app checks the signed-in model catalog for GPT-6.2 Sol and High.
3. Create a project in the sidebar and select the root of a local Git repository.
4. Open **ChatGPT** in the CodexOrc header. Enter the primary discussion conversation URL. Expand **Bind existing ChatGPT project**, enter the copied project URL and confirm that the primary conversation appears inside it. Save the project binding. For single-conversation mode, save only the conversation using **Save**.
5. Create a worker or bind an existing Nexus worker chat. A separate Git worktree is available when creating a worker. Give ChatGPT the project and worker IDs and use the [initialization instructions](prompts/PROJECT_INIT.md).
6. Import the completed `CREATE_GOAL` JSON and approve the displayed contract once. Import `ASSIGN_TASK` and any downloaded ChatGPT files it references. CodexOrc dispatches the task and shows live progress.
7. For a project review, choose **Copy request and open ChatGPT**. Start or branch a review conversation inside the opened project, select **Extra High** if available, paste the prepared message and attach the staged files using **Open attachment folder**. Send the message. For single-conversation mode, use the original outbox workflow in the saved conversation.
8. Paste the review conversation link and ChatGPT's complete structured reply into the same pending review card. Confirm project membership and record any effort or attachment checks you made. Choose **Import review and continue**. CodexOrc validates the reply and dispatches any in-scope correction to the existing worker. Open **Project conversation history** to see earlier review links.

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
