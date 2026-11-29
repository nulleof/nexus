# Native Chat transport capability matrix

## Standalone Chat feasibility for 0.25.6

**Nexus transport: BLOCKED (`NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE`).** A ChatGPT Project is no longer required. The blocking capability is an authorized, repeatable return path carrying a completed Chat result or structured model callback to an external Nexus installation. Plugin-triggered review without a live compatible host also remains unproved.

### Live standalone experiment

On 2026-11-29, the signed-out browser at `chatgpt.com` advertised Chat page tools to the ChatGPT in-app browser's WebMCP client. The experiment sent only synthetic markers and used the site's normal composer checks. It used the observed WebMCP tool registrations rather than the MCP Apps `ui/message` message extension. No repository data or credentials were supplied.

1. `submit_conversation_message` returned `dispatched` before a conversation ID or answer was available. `get_conversation_state` then exposed streaming and finally `terminal: settled`, `outcome: complete` for `6b0c1ebc-44cc-83ea-83de-5dc3c190f133`. The JSON marker was visible in the ordinary Chat UI. The state tool returned only message identities, roles and completion flags. The content-diagnostics tool reported content existence and render status with `debugAvailable: false`. Neither returned the JSON payload.
2. `start_conversation` opened the native new-chat draft. Submitting another marker produced distinct conversation `6b0c1f09-0470-83ea-aab9-5961227b99bb`, a completed state and a second visible answer. Neither turn used a ChatGPT Project. Browser-observed guest URLs and IDs are evidence for this run. Durable signed-in links and reopening were outside this experiment.

### Integration paths

| Capability | Status | Evidence and dependency |
| --- | --- | --- |
| 1. Create an ordinary standalone conversation | PASS in browser | The page exposed new-chat navigation and two different ordinary Chat IDs. External Nexus access to this specific tool surface is unverified. |
| 2. Submit immediately | PASS in browser | Both WebMCP submissions returned `dispatched` and reached a completed Chat turn. `ui/message` documents `send: true` where the MCP App host advertises it. |
| 3. Client and OS support | BLOCKED for deployment | The extension reference lists desktop and mobile host support with limits. Its web column explicitly covers Work and excludes classic ChatGPT. Desktop support alone does not establish ordinary Chat mode or an external Windows desktop caller. |
| 4. Ordinary Chat versus Work | PASS for the browser experiment | The two test turns were ordinary Chat. MCP Events is documented for Work and dots. |
| 5. Plugin permissions | BLOCKED for live plugin test | Custom MCP requires an eligible authenticated client, an installed plugin and potentially workspace permission and confirmation. User-specific reads and writes require OAuth and server-side scope checks. The available browser session was signed out. |
| 6. Plugin UI lifecycle | BLOCKED for unattended flow | The MCP App exchanges `ui/message` with its host while mounted. The host capability advertisement is for the iframe. Entrypoints mount an instance in a supported host and provide no guaranteed background WebMCP UI after a tab or chat closes. |
| 7. External Nexus-to-plugin signaling | BLOCKED for ordinary Chat | A linked UI could read a scoped queue while alive through its MCP server. Chrome documents experimental WebMCP discovery and invocation. The OpenAI Chat tools were observed in the in-app browser. A supported Nexus bridge that can wake an ordinary Chat host and reliably use these tools was not established. |
| 8. Structured callback and full response | BLOCKED | OAuth-authenticated model-callable MCP tools are a candidate callback path. A tool call would carry declared model arguments and may require user confirmation. No installed test callback received a correlated result. `get_conversation_state` and content diagnostics returned metadata only. The experiment observed visible text for validation, never as a Nexus transport. |
| 9. Conversation identity | PASS in browser | The page reported actual guest IDs and matched observed URLs. Plugin `_meta["openai/session"]` is documented as an anonymized same-session correlation value. No permalink reconstruction from that field is supported. |
| 10. Automatically start the next review | BLOCKED | The second guest turn proves the browser can open and send in another ordinary chat while connected. It does not establish durable external orchestration after a worker finishes, or reattachment after host reload or plugin disconnection. |

Official references for the specific paths include the [MCP Extensions specification](https://github.com/openai/mcp-extensions/blob/main/docs/spec.md), [plugin host messaging](https://developers.openai.com/plugins/build/extensions), [MCP App UI lifecycle](https://developers.openai.com/plugins/build/chatgpt-ui), [ChatGPT custom MCP and confirmation](https://developers.openai.com/api/docs/guides/custom-mcp-server), [plugin authentication](https://developers.openai.com/plugins/build/auth), [plugin session metadata](https://developers.openai.com/plugins/reference), [MCP Events](https://developers.openai.com/plugins/build/mcp-events) and [Chrome WebMCP tooling](https://developer.chrome.com/docs/devtools/agents/webmcp-debugging).

The browser exposes a useful submit and completion-metadata path. Releasing a transport still requires proving how an authenticated Nexus installation receives a result for an issued turn and triggers another ordinary Chat turn under the host's permission and lifecycle rules. The desktop app keeps drafts and assisted diagnostics while that gate is blocked.

## Historical 0.25.5 project-bound investigation

Checked 2026-11-29 against the current official documentation and the tools exposed to this desktop session. **Autonomous native Chat transport: BLOCKED (`NATIVE_PROJECT_TRANSPORT_UNAVAILABLE`).** The smallest missing interface is a provider-authorized way to address a native Chat conversation in a specific ChatGPT Project, submit a turn from Nexus and obtain the completed response. Continuing an existing chat or creating one within that project would satisfy the destination requirement. The available desktop chat tools address Codex, and the Space tools address pages and spaces.

| Operation | Native Chat product | Authorized external automation for this project |
| --- | --- | --- |
| Bind and open a specific project | The user can open Projects in the sidebar. Nexus stores the user-confirmed project URL even before an optional conversation link is attached. | User-controlled navigation. No provider project membership check was established. |
| Create a new chat within the project | Supported in the project UI, including shared projects where the account can add chats. | The plugin message extension can target a new chat on supported hosts. Its schema has no project selector or membership guarantee. |
| Branch a project conversation | OpenAI documents manual branching and shows the branch alongside the source in the project. | No documented native Chat Project branching call was found. Codex App Server fork targets Codex threads. |
| Prepare an initial message | Nexus constructs the capsule and prepares the message for copying. | On supported plugin hosts, `ui/message` with `target: "new", send: false` opens an editable draft. It cannot address a specified project. |
| Attach initial evidence | The user can upload the files to the review conversation. Nexus stages them together. | Plugin messages support text, images, resource links and embedded resources on supported hosts. This does not establish an external scoped upload flow for a specified project. |
| Submit the initial message | The user submits it in the project conversation. | Plugin UI supports immediate submit where the host advertises support. Targets are active or new. No project-scoped submit guarantee or unattended trigger was found. |
| Select or verify Extra High | The native model picker exposes Extra High where account policy and model access allow it. | No effective reasoning control or authenticated per-turn verification interface for this use was found. Owner attestation is recorded separately from provider verification. |
| Receive the completed response | The user copies the finished structured response. | No documented native Chat completion subscription or external result reader was found. MCP Events covers Work and dots. |
| Receive generated artifacts | The user downloads supported files and imports them in Nexus. | Plugin file helpers apply to files exposed to the plugin. No documented feed for all generated files in the target native Chat conversation was found. |
| Verify project membership | The user checks the conversation in the project. A project-qualified URL can also be checked for consistency. | A matching URL supplies a local consistency check. Enterprise and Edu compliance access covers logs and metadata and supplies no project-scoped turn submission. |
| Start/resume Codex and observe execution | Codex uses its own threads and turns. | App Server documents thread start and resume, streamed progress, interruption and completion. Nexus uses this protocol for its local worker. |
| Native Chat-to-Codex and return handoff | ChatGPT Chat can use installed plugins subject to account and workspace controls. | A user-invoked MCP tool could supply scoped file context or accept a structured request. MCP Events currently supports Work and dots. The plugin UI bridge has an active/new target but no project selector or external completion contract. |

## Strategy disposition

- A, existing native conversation. Blocked for autonomy by external worker-event delivery and completed-response receipt.
- B, branch inside the native project. Supported as a user action. Blocked for autonomy by the absence of a documented project-scoped branch API and completed-response receipt.
- C, new native conversation inside the project. Supported as a user action. Plugin drafts and sends are narrower than the required workflow. Their contract cannot pin the destination project, verify Extra High or subscribe to completion.
- D, assisted. Available for a bound project or an existing single conversation. The project and conversation links, original contract, package and handoff state are persisted locally. Automated extraction through unofficial browser or private interfaces is outside the authorized scope.

The Conversations API stores Responses API conversations. Its create request has no native ChatGPT Project destination. Both consumer Terms of Use pages restrict automatic extraction of service output, so a browser output reader is outside the documented integration. A signed-in browser and a valid project link establish neither the missing contract nor provider permission for automated extraction. [Conversations API](https://developers.openai.com/api/reference/resources/conversations/methods/create) · [Terms of Use](https://openai.com/policies/terms-of-use/) · [Europe Terms of Use](https://openai.com/policies/eu-terms-of-use/)

[Projects in ChatGPT](https://help.openai.com/en/articles/10169521-projects-in-chatgpt) · [Plugin Extensions](https://developers.openai.com/plugins/build/extensions) · [Message extension schema](https://github.com/openai/mcp-extensions/blob/main/docs/spec.md#ui-message-extensions) · [MCP Events](https://developers.openai.com/plugins/build/mcp-events) · [Custom MCP in ChatGPT](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt) · [Compliance Platform](https://help.openai.com/en/articles/9261474-compliance-api-for-enterprise-customers) · [Native Chat model controls](https://help.openai.com/en/articles/20001354-gpt-6-and-other-models-in-chatgpt) · [ChatGPT file uploads](https://help.openai.com/en/articles/8555545-uploading-images-and-files-in-chatgpt) · [Codex App Server](https://developers.openai.com/codex/app-server/)

## Windows worker shell in the managed verification host

The installed npm binary (Codex CLI 0.172.0) authenticated and ran a real GPT-6.2 Sol High turn that edited the calculator fixture. The provider rejected shell commands in that turn with `app runtime provisioning service is unavailable; refusing helper fallback`. Nexus retained the inherited sandbox policy. The managed shell check remains blocked pending an available OpenAI provisioning service. The official App Server tests cover this failure mode for workspace-write permissions. [OpenAI App Server sandbox tests](https://github.com/openai/codex/blob/main/codex-rs/app-server/tests/suite/v2/windows_sandbox_setup.rs)
