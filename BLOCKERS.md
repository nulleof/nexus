# External blockers

## Native Chat transport

MCP Events is documented for Work and dots. Chat plugins can supply tools inside an active chat, but the reviewed interfaces do not document a client API that can resume a specific existing native Chat conversation after an external worker event, send a new message or attachment to it, observe its terminal response, or read its effective reasoning effort.

| Capability | Status |
| --- | --- |
| Save and open an existing Chat conversation URL in the official surface | Requires human interaction |
| Preserve native project context by opening the exact original conversation | Supported, account-level verification pending |
| Invoke a connected Chat plugin tool during a human-initiated turn | Supported but unverified for this account |
| Receive completed structured output and generated files by explicit import | Requires human interaction |
| Deliver prepared messages and staged attachments to the same thread | Requires human interaction |
| Verify Extra High in the native model picker | Requires human interaction |
| Subscribe a native Chat conversation to worker completion and resume it | Unavailable in reviewed interfaces |
| Detect the terminal state of a specific native Chat response in the background | Unavailable in reviewed interfaces |
| Extract chats programmatically through unsupported browser or private interfaces | Blocked by provider restrictions |

Sources checked on 2026-11-29. [MCP Events](https://developers.openai.com/plugins/build/mcp-events), [Plugins in ChatGPT](https://help.openai.com/en/articles/20001256-plugins-in-chatgpt), [Custom MCP servers](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt), [OpenAI Terms of Use](https://openai.com/policies/terms-of-use/), [Europe Terms](https://openai.com/policies/eu-terms-of-use/), [Codex App Server](https://developers.openai.com/codex/app-server/).
