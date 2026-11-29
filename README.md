# Nexus

This is a fork of [Nexus by chromealex](https://github.com/chromealex/nexus). The Windows 11 x64 build uses Codex for repository work. The target product uses ChatGPT Chat for discussion and acceptance, with Nexus owning project membership and continuity across standalone chats. A ChatGPT Project link is optional.

**Autonomous ChatGPT Chat orchestration is blocked.** The browser experiment verified standalone submission and completion metadata. An authenticated structured result path into Nexus and unattended review initiation are still unverified. See the [transport capability matrix](BLOCKERS.md) and [acceptance results](ACCEPTANCE.md).

## Install and use the diagnostic bridge

1. Run the unsigned Windows x64 installer and launch **NEXUS** from the Start menu. The installer registers NEXUS as a separate app from the development build. The Windows build requires WebView2 and Git for Windows. If Codex CLI is absent, install the official Windows Node.js LTS distribution with npm (Node.js 22 or later).
2. Open **Agents and connections** and choose the primary action on **OpenAI Codex**. Nexus reuses a compatible CLI and its current official sign-in when available. Otherwise it installs the official npm package in the current user's local app data and prompts for the official sign-in. The app checks the Codex App Server and its model catalog.
3. Create a project in the sidebar and select the root of a local Git repository.
4. Open **ChatGPT** in the Nexus header. Under **Bind existing ChatGPT project**, enter the project link, confirm it in ChatGPT, and save. The conversation link is optional for binding. If you use manual handoffs, you can add the primary discussion conversation later after checking its membership. To use the legacy single-conversation diagnostics, save just the conversation with **Save**.
5. Create a worker or bind an existing Nexus worker chat. A separate Git worktree is available when creating a worker. Give ChatGPT the project and worker IDs and use the [initialization instructions](prompts/PROJECT_INIT.md).
6. Import the completed `CREATE_GOAL` JSON with an exact `write_paths` list and approve the displayed contract once. Use an empty list for read-only work. Start the goal from a clean checkout. Import `ASSIGN_TASK` and any downloaded ChatGPT files it references. Nexus dispatches the task and shows live progress.
7. For a project review, choose **Copy request and open ChatGPT**. Start or branch a review conversation inside the opened project, select **Extra High** if available, paste the prepared message and attach the staged files using **Open attachment folder**. Send the message. For single-conversation mode, use the original outbox workflow in the saved conversation.
8. Paste the review conversation link and ChatGPT's complete structured reply into the same pending review card. Confirm project membership and record any effort or attachment checks you made. Choose **Import review and continue**. Nexus validates the reply and dispatches any in-scope correction to the existing worker. Open **Project conversation history** to see earlier review links.

These diagnostics require user action for each native Chat handoff. Corrections reuse the same Codex thread. Each task runs the local Codex model policy against the configured account's catalog and displays the settings confirmed by that thread. To pin a worker model, select it in its Nexus chat. The bridge's reasoning preference is independent and defaults to Auto.

Each local project uses one Git repository root and its bound worktrees. Final technical verification and commits inside the connected repository are owner-controlled.

### Work on the Nexus repository from Nexus

Use a project whose working folder is the checkout you want to edit. The built-in **Nexus settings** chat has an application workspace. From that chat, select **Add project** and choose your Git checkout, or open the existing project for that folder in the sidebar. In its chat, choose **Execution · with permissions** and submit the task. Confirm tool permissions using the approval card when prompted. A path in a chat message or an answer to a clarification card leaves the workspace and permissions as configured.

If Codex reports that its Windows sandbox provisioning service is unavailable, Nexus marks the turn as interrupted and preserves the draft for retry. Check the Windows sandbox status in the Codex app and inspect the checkout before retrying because earlier actions in the turn may have succeeded.

### Windows CLI setup and diagnostics

Discovery checks the inherited PATH, official standalone location, Windows app aliases and npm's configured global prefix. New CLI installs use the `npm` subfolder of the Nexus data folder, which defaults to `%LOCALAPPDATA%\NEXUS\data`. An existing development data folder is reused when the new data folder is absent. Nexus refreshes discovery immediately and leaves the system PATH and npm configuration as configured by the user. The CLI continues to use its official credential store, including an explicit `CODEX_HOME`.

If setup fails, open the installation log on the Codex card. It reports the selected Node version, npm launcher, configured global prefix, install directory and verification failure. If it reports that `npm.cmd` is missing, repair the official Node.js installation with its npm component. Use the same catalog action to retry after resolving the logged issue.

## Develop and build

Install Node.js 22 or newer, a current stable Rust MSVC toolchain, and Visual Studio C++ Build Tools with a Windows SDK. Run the development or production command from the repository root.

```powershell
pwsh -File ./scripts/dev-windows.ps1
pwsh -File ./scripts/build-windows.ps1
```

The build writes the installer to `app/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. Use Windows **Installed apps** or the installed uninstaller to remove the application. Closing the window hides it to the tray. **Quit NEXUS** exits and saves recoverable state.

```powershell
npm.cmd --prefix app test
npm.cmd --prefix app run format:check
npm.cmd --prefix app run build
cargo test --manifest-path app/src-tauri/Cargo.toml --lib
node scripts/probe-codex.mjs
```

[Specification](WINDOWS_SPEC.md) · [Architecture](ARCHITECTURE.md) · [Protocol](PROTOCOL.md) · [Acceptance](ACCEPTANCE.md) · [Nexus attribution](UPSTREAM.md)
