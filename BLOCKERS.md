# Native Chat continuation capability matrix

Checked 2026-11-29 against current provider documentation and the installed Codex integration. An authenticated native Chat project was requested for live verification. The installed Codex App Server exposes Codex threads and notifications. The available local chat tools also target Codex, and no authorized native Chat Project transport was exposed in this environment.

| Operation | Native Chat product | Authorized external automation for this project |
| --- | --- | --- |
| Open a specific project | The user can open Projects in the sidebar. CodexOrc can open the original project URL supplied by the user. | User-controlled navigation. No project discovery or access verification API was established. |
| Create a new chat within the project | Supported in the project UI, including shared projects where the account can add chats. | The plugin message extension can target a new chat on supported hosts. Its schema has no project selector or membership guarantee. |
| Branch a project conversation | OpenAI documents manual branching and shows the branch alongside the source in the project. | No documented native Chat Project branching call was found. Codex App Server fork targets Codex threads. |
| Prepare an initial message | CodexOrc constructs the capsule and prepares the message for copying. | On supported plugin hosts, `ui/message` with `target: "new", send: false` opens an editable draft. It cannot address a specified project. |
| Attach initial evidence | The user can upload the files to the review conversation. CodexOrc stages them together. | Plugin messages support text, images, resource links and embedded resources on supported hosts. This does not establish an external scoped upload flow for a specified project. |
| Submit the initial message | The user submits it in the project conversation. | Plugin UI supports immediate submit where the host advertises support. Targets are active or new. No project-scoped submit guarantee or unattended trigger was found. |
| Select or verify Extra High | The native model picker exposes Extra High where account policy and model access allow it. | No effective reasoning control or authenticated per-turn verification interface for this use was found. Owner attestation is recorded separately from provider verification. |
| Receive the completed response | The user copies the finished structured response. | No documented native Chat completion subscription or external result reader was found. MCP Events covers Work and dots. |
| Receive generated artifacts | The user downloads supported files and imports them in CodexOrc. | Plugin file helpers apply to files exposed to the plugin. No documented feed for all generated files in the target native Chat conversation was found. |
| Verify project membership | The user checks the conversation in the project. A project-qualified URL can also be checked for consistency. | A matching URL is not provider verification. The shared project compliance controls mentioned by OpenAI do not provide a suitable per-conversation membership API for this workflow. |

## Strategy disposition

- A, existing native conversation. Blocked for autonomy by external worker-event delivery and completed-response receipt.
- B, branch inside the native project. Supported as a user action. Blocked for autonomy by the absence of a documented project-scoped branch API and completed-response receipt.
- C, new native conversation inside the project. Supported as a user action. Plugin drafts and sends are narrower than the required workflow. Their contract cannot pin the destination project, verify Extra High or subscribe to completion.
- D, assisted. Available for a bound project or an existing single conversation. The project and conversation links, original contract, package and handoff state are persisted locally. Automated extraction through unofficial browser or private interfaces is outside the authorized scope.

[Projects in ChatGPT](https://help.openai.com/en/articles/10169521-projects-in-chatgpt) · [Plugin Extensions](https://developers.openai.com/plugins/build/extensions) · [Message extension schema](https://github.com/openai/mcp-extensions/blob/main/docs/spec.md#ui-message-extensions) · [MCP Events](https://developers.openai.com/plugins/build/mcp-events) · [Native Chat model controls](https://help.openai.com/en/articles/20001354-gpt-6-and-other-models-in-chatgpt) · [ChatGPT file uploads](https://help.openai.com/en/articles/8555545-uploading-images-and-files-in-chatgpt) · [Codex App Server](https://developers.openai.com/codex/app-server/)

## Windows worker shell in the managed verification host

The installed npm binary (Codex CLI 0.172.0) authenticated and ran a real GPT-6.2 Sol High turn that edited the calculator fixture. The provider rejected shell commands in that turn with `app runtime provisioning service is unavailable; refusing helper fallback`. CodexOrc retained the inherited sandbox policy. The managed shell check remains blocked pending an available OpenAI provisioning service. The official App Server tests cover this failure mode for workspace-write permissions. [OpenAI App Server sandbox tests](https://github.com/openai/codex/blob/main/codex-rs/app-server/tests/suite/v2/windows_sandbox_setup.rs)
