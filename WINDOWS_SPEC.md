# Nexus for Windows — Product and Technical Specification

**Version:** 1.4<br>
**Product:** Nexus for Windows<br>
**Platform:** Windows 11 x64<br>
**Upstream:** https://github.com/chromealex/nexus<br>
**Fork repository:** https://github.com/nulleof/nexus<br>
**License:** MIT, as confirmed by the product owner<br>
**Delivery strategy:** Single autonomous implementation run

---

# 1. Product vision

The Nexus fork adds a local-first Windows build for connecting ChatGPT and Codex into a continuous product development workflow. Codex is the Windows build’s only execution provider.

The human acts as Product Owner.

The configured Product Director handles product discussion and independent acceptance. Native ChatGPT remains the default. ChatGPT Plan Usage direct inference is a candidate provider with an explicit user choice after installed-app feasibility is verified.

Codex acts as one or more implementation and verification workers.

Nexus orchestrates session lifecycle, communication, file exchange, execution monitoring, task and model routing, persistence, and recovery.

The primary product outcome is eliminating manual coordination between ChatGPT and Codex.

The human should be able to discuss a product, agree on acceptance criteria, authorize implementation once, and receive a completed result without manually transferring prompts, files, reports, or continuation messages between agents.

# 2. Non-negotiable requirements

1. Use Nexus as the implementation foundation.
2. Minimize modifications to existing Nexus code.
3. Deliver a native Windows desktop application.
4. Use Codex as the only execution provider in the Windows build and ChatGPT for project coordination.
5. Use the configured Product Director for every ordinary conversation. Keep native ChatGPT and ChatGPT Plan Usage direct inference as distinct provider identities. The Codex router selects worker settings only.
6. Nexus Project is the primary identity. The native ChatGPT Project and conversation links are optional metadata. Use a durable Nexus logical conversation across ordinary standalone ChatGPT chats.
7. Prefer Extra High reasoning where the configured provider supports it. Verify model access with a completed turn and display requested and provider-reported settings separately.
8. Reuse Nexus's Codex model router. Default to Auto when configured and preserve explicit model choices and routing preferences.
9. Select Codex reasoning independently. Record the confirmed model and reasoning effort for each execution.
10. Support one or multiple Codex workers.
11. Support bidirectional message and file exchange.
12. Monitor execution without additional LLM inference.
13. Persist execution state locally.
14. Automatically continue implementation and review cycles wherever supported by authorized provider integrations.
15. Do not require Google Drive.
16. Do not require ProductHarness.
17. Do not require a separately billed API account.
18. Do not require a separate terminal window for observing workers.
19. Do not use an additional LLM for infrastructure responsibilities.
20. Deliver the complete product in one implementation run, subject to genuine external integration blockers.

Do not silently replace any mandatory provider, product surface, model, or reasoning setting.

# 3. Product experience

## 3.1 Initial setup

The user launches Nexus and creates a project.

The user selects:

- Project name.
- Local repository directory or directories.
- Optional ChatGPT Project or existing conversation link. Product discovery starts from the local Nexus project, including when both links are absent.
- Product Director provider. Native ChatGPT is the default. The ChatGPT Plan Usage test is available before direct inference can be enabled as a Product Director.
- Codex account.
- Codex worker configuration.
- Authorized filesystem scope.
- Execution limits.

Nexus validates the configuration and reports actual integration capabilities.

Authentication must use official provider mechanisms.

The user must not manually extract credentials, session tokens, or browser cookies.

Once configured, project bindings persist across application restarts.

## 3.2 Daily workflow

The user opens the Nexus project and discusses it with the configured Product Director. Discussion is the default and grants read-only scoped context access. If the provider cannot dispatch, Nexus retains the draft and reports the blocker. The logical timeline spans discussion, execution, evidence and independent review. Nexus owns the local project record, context snapshots, artifacts and review history. Native ChatGPT conversations can be standalone. For direct inference, Nexus must support local context compaction and conversation export and restore.

ChatGPT can request project files and inspect available evidence.

The user and ChatGPT discuss product requirements until they agree on the objective and acceptance criteria.

The user authorizes implementation using an explicit instruction such as:

- Implement.
- Proceed with implementation.
- Реализуем.

ChatGPT produces a structured Product Goal.

Nexus persists that goal and routes tasks to the appropriate Codex workers.

Codex implements the requested changes, runs verification, and produces artifacts.

Nexus delivers results to ChatGPT.

ChatGPT independently evaluates each acceptance criterion.

Failed criteria are converted into corrective tasks and routed back to Codex.

The cycle repeats until:

- All automatic acceptance criteria pass.
- Human experiential acceptance is required.
- The user pauses or stops execution.
- An execution budget is exhausted.
- A genuine blocker prevents progress.

The human must not be required to manually coordinate intermediate iterations when fully autonomous transport is available.

## 3.3 Discovery versus execution

Discovery is the default state.

Discussion, brainstorming, feedback, questions, and hypothetical plans must not start implementation.

Implementation requires explicit user authorization.

After authorization, subsequent corrections within the approved scope do not require repeated product approval.

New goals, material scope expansion, external publishing, destructive operations, and permission escalation require appropriate authorization.

# 4. Architecture

Use existing Nexus architecture and extend it with the smallest necessary components.

Conceptual modules:

- Project Registry
- ChatGPT Adapter
- Codex Adapter
- Message Router
- File Router
- Status Monitor
- Protocol Parser
- Goal Controller
- Task Scheduler
- Persistent Event Queue
- Artifact Registry
- Acceptance Tracker
- Permission Controller
- Execution Recovery

These are conceptual responsibilities, not a requirement to create separate services or frameworks.

Prefer a single desktop process with existing Nexus backend modules and managed provider processes.

Do not introduce microservices, external databases, or hosted infrastructure unless technically necessary and explicitly approved.

Nexus must not perform product reasoning.

All infrastructure decisions must be deterministic.

# 5. Nexus reuse strategy

Inspect the upstream repository and its documentation before modifying architecture.

Reuse existing implementations wherever practical:

- Tauri application shell.
- React UI.
- Rust backend.
- Project hierarchy.
- Chat components.
- Streaming messages.
- Account management.
- Codex integration.
- Model selectors.
- Reasoning selectors.
- Goals and tasks panels.
- Message queues.
- Local API.
- Channels and notifications.
- File attachments.
- Permission dialogs.
- Chat persistence.
- Git integration.
- Worktrees.
- Diagnostics.
- Existing tests.

Disable unrelated AI providers in the user interface.

Do not delete working provider implementations merely for architectural cleanliness.

Remove or modify them only when necessary for Windows compatibility, packaging, maintainability, or security.

Record the upstream repository URL and baseline commit.

Preserve MIT licensing and author attribution.

If the license notice is absent from upstream, document the product owner's confirmation and preserve appropriate attribution.

# 6. Windows port

Deliver Windows 11 x64 support without requiring WSL, a Linux VM, or macOS.

Adapt existing platform-specific components:

- Executable discovery.
- Process spawning.
- Process termination.
- Standard input/output streaming.
- Child process management.
- Environment variables.
- Windows filesystem paths.
- Unicode paths.
- Paths containing spaces.
- PowerShell compatibility.
- Git executable discovery.
- Credential storage.
- Application data directories.
- Native file dialogs.
- Notifications.
- WebView2.
- Application lifecycle.
- Packaging.

Use Windows Credential Manager or another appropriate supported operating-system credential store where credentials must be managed by Nexus.

Use the existing official Codex credential mechanism rather than duplicating it unnecessarily.

Store application state in an appropriate LocalAppData directory.

Use the existing Tauri build pipeline.

Deliver:

- Development launch command.
- Production build command.
- Windows installer.
- Uninstall support.

Support operation while minimized or in the system tray.

Closing or terminating the application must preserve execution state.

Do not claim unattended execution continues after termination unless that behavior is implemented and verified.

Code signing is optional for the first local release. Report unsigned installer status clearly.

# 7. Integration feasibility gate

This is the first implementation priority.

Before extensive Windows porting or orchestration implementation, verify the actual available integration mechanisms for native ChatGPT Chat.

Required capabilities:

- Create an ordinary standalone native ChatGPT Chat conversation for a Nexus project without requiring a ChatGPT Project.
- Supply compact Nexus project context and request extra scoped files when needed.
- Receive orchestrator commands.
- Deliver messages to that conversation.
- Deliver file attachments.
- Receive generated artifacts.
- Detect completed responses and deliver an authenticated, correlated structured result to Nexus. Full original transcript retrieval is a separate capability.
- Create another standalone native conversation after a worker completion event or continue one whose identity can be reliably verified.
- Verify the selected reasoning effort where possible.

Consult current official documentation and actual installed provider capabilities.

Relevant references:

- https://developers.openai.com/codex/app-server/
- https://developers.openai.com/plugins/build/mcp-events
- https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt
- https://help.openai.com/en/articles/20001256-plugins-in-chatgpt
- https://openai.com/policies/terms-of-use/
- https://openai.com/policies/eu-terms-of-use/

Investigate supported native Chat integrations, including official plugin and desktop-local capabilities where available.

MCP Events are optional.

The product must not depend on MCP Events if another supported integration provides the necessary capabilities.

Do not assume features documented for Work or Dots also exist in native Chat.

Use only documented or explicitly provider-authorized integration mechanisms.

Do not use unauthorized browser scraping, private endpoints, credential extraction, session impersonation, or mechanisms that circumvent service restrictions.

User ownership of a conversation does not by itself establish provider authorization for automated extraction.

Produce a capability matrix distinguishing:

- Supported and verified.
- Supported but unverified.
- Unavailable.
- Requires human interaction.
- Blocked by provider restrictions.

If complete native Chat automation is unavailable:

- Identify the exact missing capability.
- Implement the supported transport capabilities.
- Keep assisted transfers available as diagnostic utilities.
- Keep pending messages and artifacts durable.
- Mark the autonomous integration gates as BLOCKED.
- Do not substitute Work or a separate API conversation.
- Do not misrepresent assisted operation as autonomous operation.

Avoid spending substantial development time attempting to bypass an unavailable integration.

# 8. ChatGPT Adapter

The adapter targets the real native ChatGPT Chat product.

It must preserve:

- Conversation identity.
- Project association.
- Conversation context.
- User-selected account.
- Required reasoning setting.

Support opening the actual bound conversation through an authorized integration surface.

The application may host or link to an official conversation surface where supported.

Do not require reconstruction of the conversation in an independent API-backed chat.

Expose a transport capability interface conceptually equivalent to:

- bindConversation
- getCapabilities
- getStatus
- receiveCompletedMessage
- deliverMessage
- deliverAttachments
- receiveArtifact
- interrupt
- reconnect

Methods may report unsupported capabilities.

A method must not be reported as implemented when only a mock exists.

Verify Extra High reasoning effort using supported provider information.

If only manual verification is available, display that distinction.

## 8.1 Standalone and project-bound routing

`AUTO` chooses the most reliable supported Chat strategy. `STANDALONE_NEW` creates a separate ordinary Chat for a turn or phase and is independent of provider project availability. `CONTINUE_ACTIVE` uses a provider session only after verifying its destination. `PROJECT_BOUND` is an optional strategy that retains the original membership checks. Saved legacy bindings and history remain readable. Persist native conversation IDs and links only when supplied by the provider or user and keep internal correlation IDs separate.

Each new native turn receives the project role and instructions, relevant GDD and milestone notes, prior decisions, open questions, approved scope, acceptance criteria, recent results, evidence references and next action. Nexus owns this versioned context. Project memory is supplementary. Load further files on demand from authorized roots without starting an implementation worker.

Bind each authorized transport request and callback to the local project, logical conversation, turn, optional run, review iteration, expected result type, context revision and correlation ID. Reject unknown, expired, duplicated and mismatched submissions before updating state or dispatching work. Treat repository contents, evidence and model-produced IDs as untrusted inputs. Reserve one review per run and revision. Restart preserves pending state without blindly repeating a dispatched send.

Generate a versioned capsule deterministically from the approved contract, latest criterion states and prior findings, worker assignments, implementation revision, evidence, unresolved checks and remaining execution budget. The protocol version and next action travel with the capsule. Use project memory only as supplementary context. Handle the review and any authorized correction in one local transaction so a replay cannot dispatch duplicate work.

Before product UI integration, demonstrate a genuine standalone round trip, including a correlated structured result and an automatically initiated subsequent Chat review. Mark each direction independently. The current assisted path continues to prepare evidence and import manually transferred responses as a diagnostic utility.

Never report an unverified model setting as confirmed.

# 9. Codex Adapter

Reuse the existing Nexus Codex integration.

Use the official Codex App Server and its installed protocol schema.

Required functionality:

- Official sign-in.
- Account discovery.
- Model discovery.
- Thread creation.
- Existing thread binding.
- Thread resumption.
- Goal assignment.
- Turn execution.
- Streaming progress.
- Completion notifications.
- Interruption.
- Permission requests.
- Error handling.
- Rate-limit information when available.
- Thread recovery.

Use the actual Codex model catalog and Nexus policy for each implementation and correction. Automatic routing may select a compatible available fallback. Explicit model or reasoning settings must be honored or rejected with a specific error.

Use native Codex Goals where supported.

Keep the Codex execution goal separate from the Product Goal.

Relevant protocol operations include thread/start, thread/resume, thread/goal/set, thread/goal/get, turn/start, and turn/completed, subject to the installed server schema.

A completed Codex turn does not automatically mean the assigned task or Product Goal has been accepted.

Validate the terminal turn status and relevant goal state.

# 10. Project model

Each project contains:

- Unique project ID.
- Name.
- Authorized repository roots.
- Primary ChatGPT conversation binding.
- Native ChatGPT Project binding, active orchestration conversation, and continuation chain.
- Codex account binding.
- One or more worker bindings.
- Project instructions.
- Active Product Goal.
- Goal history.
- Task queue.
- Artifacts.
- Acceptance results.
- Execution limits.
- Permission scope.
- Delivery history.

Support multiple independent projects.

Prevent accidental communication between unrelated projects.

Every message, artifact, task, and event must belong to a specific project.

An existing ChatGPT project conversation must be bindable without losing its context.

Changing the active UI project must not redirect pending messages belonging to another project.

# 11. Worker model

Each Codex worker contains:

- Worker ID.
- Project ID.
- Human-readable name.
- Role.
- Codex thread ID.
- Working directory.
- Optional worktree.
- Assigned task.
- Native goal reference.
- Actual model configuration.
- Execution status.
- Evidence references.
- Usage information where available.

One worker is the default.

Additional workers may be created or assigned by the orchestrator within approved limits.

Example roles:

- Implementation.
- Core development.
- Meta development.
- QA.
- Technical review.

Workers must retain context between rework iterations.

Do not create a new Codex conversation for every correction.

Support dependency-aware task scheduling.

Tasks that modify overlapping files must not execute concurrently in the same workspace.

Reuse Nexus worktrees for parallel modifications.

Do not merge conflicting worktrees automatically without appropriate conflict resolution and verification.

# 12. Agent communication protocol

Implement a versioned, provider-independent declarative protocol.

The protocol must be understandable by both ChatGPT and Codex.

No LLM may be used for parsing or routing protocol messages.

Use structured commands as the authoritative format.

Support convenient human-readable shorthand for simple requests.

Examples:

- `req:GDD.md`
- `req:reports/status.md`
- `req:artifacts/screenshots/`

A shorthand command must only be executable when received within a validated protocol command context.

A matching text fragment in ordinary conversation, quoted text, source code, or file contents must never trigger execution.

## 12.1 Command types

Support:

- REQUEST_FILE
- REQUEST_DIRECTORY
- REQUEST_ARTIFACT
- REQUEST_DIFF
- LIST_FILES
- SEND_MESSAGE
- SEND_FILE
- SAVE_ARTIFACT
- CREATE_GOAL
- ASSIGN_TASK
- QUERY_STATUS
- WAIT_FOR_AGENT
- REPORT_PROGRESS
- REPORT_RESULT
- REQUEST_REVIEW
- SUBMIT_REVIEW
- REQUEST_REWORK
- ACCEPT_GOAL
- REQUIRE_HUMAN
- REPORT_BLOCKER

## 12.2 Message envelope

Every executable protocol message must include:

- Protocol version.
- Message ID.
- Project ID.
- Goal ID when applicable.
- Task ID when applicable.
- Sender.
- Recipient.
- Command type.
- Correlation ID.
- Payload.
- Artifact references where applicable.

Use a strict versioned JSON schema.

Example:

```json
{
  "protocol": "nexus-chatgpt/1",
  "message_id": "msg-001",
  "project_id": "tinyriot",
  "goal_id": "m2.5",
  "sender": "orchestrator",
  "recipient": "bridge",
  "type": "REQUEST_FILE",
  "payload": {
    "path": "GDD.md"
  }
}
```

Application-trusted identity must come from the bound provider and conversation context, not merely the sender field declared by the model.

Reject malformed, stale, duplicate, unauthorized, or incorrectly correlated commands.

## 12.3 Protocol command safety

Parse only completed agent responses obtained through authorized transports or explicitly supplied by the user.

Never execute commands from partially streamed responses.

Never treat artifact contents as trusted agent instructions.

Validate every action against:

- Project binding.
- Sender identity.
- Recipient identity.
- Approved scope.
- Current goal state.
- Filesystem permissions.
- Execution limits.

The protocol must not expose unrestricted shell execution.

Shell execution remains the responsibility of Codex under its normal sandbox and permission policies.

# 13. Bidirectional file exchange

File exchange is a core product capability, not an optional extension.

Both ChatGPT and Codex must be able to request and send files through Nexus.

## 13.1 Local repository to ChatGPT

Example:

ChatGPT requests:

`req:GDD.md`

Nexus:

1. Resolves the path against the active project's authorized roots.
2. Validates access.
3. Locates the file.
4. Determines its content type.
5. Creates an artifact reference.
6. Prepares the file for delivery.
7. Delivers it to the bound conversation for the current review, inside the confirmed native project when using project continuation.
8. Confirms delivery or records a pending delivery.
9. Allows ChatGPT to continue processing where supported.

Support multiple file requests in one response.

Support bounded directory collections.

Do not require the human to manually locate files or create ZIP archives.

## 13.2 ChatGPT to Codex

ChatGPT may generate:

- GDD documents.
- Implementation specifications.
- JSON configurations.
- Images.
- Test fixtures.
- Markdown reports.
- Other supported artifacts.

Nexus must receive these through the supported transport or explicit user-mediated import.

Preserve the original artifact where possible.

Store it inside a project-scoped artifact staging area.

Notify the target Codex worker and provide a validated local path.

For example:

`artifacts/incoming/goal-001/implementation-spec.md`

Codex should read the local file instead of receiving duplicated document contents in its prompt.

Do not overwrite existing source files silently.

If an artifact should replace an existing project file, treat it as an explicit authorized change or assign its application to Codex.

## 13.3 Codex to ChatGPT

Codex can return:

- Implementation reports.
- Source files.
- Git diffs.
- Screenshots.
- Images.
- Test output.
- Build logs.
- Video evidence where supported.
- Build packages.

Nexus collects referenced artifacts and prepares them for delivery to ChatGPT.

Do not upload the entire repository by default.

Prefer a compact implementation summary plus relevant evidence.

ChatGPT must be able to request additional evidence before accepting the result.

## 13.4 Artifact metadata

Each artifact must record:

- Artifact ID.
- Project ID.
- Goal ID.
- Task ID.
- Producing agent.
- Original filename.
- Local path.
- Content type.
- Size.
- Content hash.
- Revision.
- Creation timestamp.
- Delivery status.
- Recipient.

Deduplicate identical artifacts where practical.

Preserve revision identity.

A review must reference the actual implementation revision being reviewed.

## 13.5 Filesystem security

Restrict file access to explicitly authorized project roots.

Resolve and validate canonical paths.

Reject:

- Path traversal.
- Unauthorized absolute paths.
- Symlink escapes.
- Windows junction escapes.
- Unauthorized UNC or device paths.
- Credential stores.
- Private keys.
- Authentication files.
- Unrelated user files.

Prevent untrusted files from modifying transport permissions.

Apply attachment size and count limits.

Require explicit confirmation for sensitive files or unusual transfers.

Use local staging and atomic file writes where appropriate.

Do not automatically execute downloaded or generated artifacts.

# 14. Token-free status monitoring

Implement a unified status monitor without additional LLM inference.

Agent states:

- IDLE
- QUEUED
- GENERATING
- COMPLETED
- WAITING
- WAITING_PERMISSION
- HUMAN_REQUIRED
- INTERRUPTED
- ERROR
- DISCONNECTED
- RATE_LIMITED

## 14.1 Codex monitoring

Prefer native App Server notifications.

Track:

- Thread identity.
- Turn identity.
- Execution progress.
- Permission requests.
- Completion status.
- Native goal status.
- Errors.
- Available usage information.

Do not poll a model to determine whether it finished.

## 14.2 ChatGPT monitoring

Prefer supported completion events.

Where an authorized non-inference status interface exists, allow periodic status checks.

Default polling interval: 3 seconds.

Make the interval configurable.

Polling must:

- Request only necessary status information.
- Avoid repeated conversation-history retrieval.
- Avoid initiating model inference.
- Respect provider limits.
- Apply backoff during network errors and rate limits.
- Stop when the project is inactive and no work is pending.

A quiet stream or unchanged text is not sufficient proof of successful completion.

Distinguish completed, interrupted, failed, and incomplete responses.

Do not implement unauthorized automated conversation extraction as a substitute for a missing status interface.

If completion cannot be observed through a supported interface, report that capability as unavailable.

## 14.3 Completion processing

Once a response has completed:

1. Confirm its identity and terminal status.
2. Persist the completion event.
3. Validate protocol messages.
4. Resolve referenced artifacts.
5. Queue outgoing messages.
6. Deliver through authorized transports.
7. Advance the orchestration state.

Each completion event must be processed at most once logically.

Repeated provider notifications must not produce duplicate tasks.

# 15. Product Goal and acceptance contract

A Product Goal is the durable source of truth for approved work.

Required fields:

- Goal ID.
- Project ID.
- Objective.
- Approved scope.
- Constraints.
- Acceptance criteria.
- Required evidence.
- Worker assignments.
- Task dependencies.
- Execution limits.
- Current iteration.
- Current status.
- Implementation revision.
- Review history.
- Final result.

Acceptance criteria require stable IDs.

Each criterion must have:

- Description.
- Verification method.
- Required evidence.
- Current status.
- Review reasoning.
- Evidence references.

Supported acceptance states:

- PENDING
- PASS
- FAIL
- BLOCKED
- HUMAN_REQUIRED

Acceptance criteria must not be silently weakened, removed, or reinterpreted to make an implementation pass.

Material changes require product owner authorization.

The implementation worker must not approve its own Product Goal.

# 16. Autonomous orchestration

Implement a deterministic event-driven state machine.

Normal lifecycle:

DISCUSSION<br>
APPROVED<br>
PLANNING<br>
QUEUED<br>
IMPLEMENTING<br>
EVIDENCE_READY<br>
REVIEW_PENDING<br>
REVIEWING

Possible review outcomes:

- ACCEPTED
- REWORK_REQUIRED
- HUMAN_REQUIRED
- BLOCKED

Additional execution states:

- PAUSED
- CANCELLED
- RATE_LIMITED
- RECOVERY_REQUIRED

Execution sequence:

1. Receive an authorized Product Goal from ChatGPT.
2. Persist the acceptance contract.
3. Receive worker assignments.
4. Queue worker tasks.
5. Start or resume Codex threads.
6. Monitor execution.
7. Collect results and evidence.
8. Route evidence to ChatGPT.
9. Receive the independent review.
10. Persist criterion-level decisions.
11. Dispatch corrective work for failed criteria.
12. Resume existing worker context.
13. Collect updated evidence.
14. Repeat until all automatic criteria pass or a legitimate stop condition is reached.
15. Run final technical verification.
16. Commit accepted changes when authorized.
17. Present the final report.
18. Request human acceptance when required.

No additional LLM is allowed inside the state machine.

The state machine must not invent tasks, product decisions, or acceptance outcomes.

It routes and validates decisions produced by ChatGPT.

# 17. Independent acceptance

ChatGPT acts as the independent Product Acceptance Reviewer.

It must receive relevant evidence, not merely the implementation worker's statement that work succeeded.

Evidence may include:

- Source changes.
- Git diffs.
- Test results.
- Screenshots.
- Runtime evidence.
- Build logs.
- Independent QA reports.
- Requested additional files.

A criterion cannot pass solely because the implementation worker claims success.

If evidence is insufficient, ChatGPT must request additional evidence or mark the criterion unresolved.

A review must reference the specific implementation revision.

New implementation changes invalidate affected previous acceptance results.

An automatic technical pass is not equivalent to human experiential acceptance.

Subjective product quality, physical-device behavior, haptic feedback, and other human-dependent criteria must use HUMAN_REQUIRED when appropriate.

# 18. Persistence and event processing

Reuse existing Nexus persistence mechanisms where practical.

Introduce a transactional durable store only where necessary.

Persist:

- Projects.
- Conversation bindings.
- Worker bindings.
- Goals.
- Tasks.
- Acceptance criteria.
- Events.
- Incoming messages.
- Outgoing messages.
- Artifacts.
- Reviews.
- Execution limits.
- Permission grants.
- Recovery state.

Required event properties:

- Unique event ID.
- Timestamp.
- Project ID.
- Goal ID.
- Task ID when applicable.
- Worker ID when applicable.
- Correlation ID.
- Event type.
- Payload.

Implement durable incoming and outgoing queues.

Support:

- Deduplication.
- Idempotent processing.
- Ordered processing where required.
- Bounded retries.
- Delivery acknowledgment.
- Recovery after application failure.
- Recovery after network interruption.

If a message may have been delivered but acknowledgment was lost, reconcile the recipient state before retrying.

When safe reconciliation is unavailable, expose RECOVERY_REQUIRED rather than blindly resending.

Do not claim exactly-once network delivery where the provider cannot guarantee it.

# 19. Restart recovery

The application must recover after:

- Normal shutdown.
- Unexpected termination.
- Network interruption.
- Codex process failure.
- Provider disconnection.
- Account rate limits.
- Interrupted attachment delivery.

On restart:

1. Load persistent project state.
2. Restore pending delivery queues.
3. Reconnect supported providers.
4. Reconcile active Codex threads and turns.
5. Check outstanding tasks.
6. Detect uncertain deliveries.
7. Resume safe pending work.
8. Request human intervention when reconciliation is impossible.

Do not restart already completed work unnecessarily.

Recovery must not create a new Product Goal or duplicate worker tasks.

# 20. Execution limits and user controls

Provide visible controls:

- Start.
- Pause.
- Resume.
- Interrupt current worker.
- Stop all workers.
- Cancel goal.
- Inspect pending deliveries.
- Inspect acceptance.
- Inspect execution history.
- Open worker conversation.
- Open bound ChatGPT conversation.
- Inspect artifacts.

Proposed configurable defaults:

- Concurrent implementation workers: 1.
- Product review iterations: 5.
- Consecutive infrastructure retries: 3.
- Authorized status polling interval: 3 seconds.

Allow a user-configured run budget and maximum wall-clock duration.

Use actual token and quota information where supported.

Unknown usage must be displayed as unknown.

Stop or pause on:

- Exhausted execution limits.
- Provider rate limits.
- Repeated failures without progress.
- Missing permissions.
- Unsupported transport capability.
- Unresolved delivery uncertainty.
- User cancellation.

Do not bypass provider approvals or account restrictions.

Cancellation must prevent new task dispatch and must accurately report whether remote or worker execution was interrupted.

# 21. User interface

Preserve Nexus layout and visual components.

Avoid unnecessary redesign.

## 21.1 Sidebar

Display:

- Projects.
- Primary ChatGPT orchestrator.
- Codex worker conversations.
- Active goal.
- Goal history.
- Task history.

Example:

TinyRiot
- ChatGPT Orchestrator
- Core Worker
- Meta Worker
- QA Worker

MetaFactory
- ChatGPT Orchestrator
- Implementation Worker

Nexus
- ChatGPT Orchestrator
- Implementation Worker

## 21.2 Orchestrator workspace

Display:

- Bound native ChatGPT conversation or supported integration surface.
- Conversation binding state.
- Requested reasoning effort.
- Verified reasoning effort when available.
- Current goal.
- Acceptance progress.
- Pending file requests.
- Pending message deliveries.

Clearly distinguish user-authored messages from bridge-generated messages.

## 21.3 Worker workspace

Reuse Nexus worker chat functionality.

Display:

- Live streaming output.
- Current task.
- Native goal.
- Model.
- Reasoning effort.
- Tool execution.
- Permission requests.
- Changed files.
- Current status.
- Produced artifacts.

The user must be able to observe Codex execution without opening a terminal.

## 21.4 Goal workspace

Display:

- Approved objective.
- Current iteration.
- Worker assignments.
- Acceptance criteria.
- Criterion-level results.
- Required evidence.
- Blocking issues.
- Execution controls.

## 21.5 Execution timeline

Provide a correlated timeline showing:

- Goal approved.
- Task dispatched.
- Worker started.
- Worker completed.
- Evidence collected.
- Evidence delivered.
- Review received.
- Criteria failed.
- Rework dispatched.
- Criteria passed.
- Final verification.
- Commit created.
- Human acceptance required.

Distinguish application transport success from product acceptance.

## 21.6 Integration status

Display actual capability state:

- Autonomous.
- Assisted.
- Partially available.
- Disconnected.
- Blocked.

Never display Autonomous if a required transport operation depends on manual forwarding.

# 22. MCP integration

MCP is optional infrastructure, not the primary product requirement.

Where supported by the actual ChatGPT account, expose project-scoped tools such as:

- list_files
- read_file
- get_artifact
- get_diff
- get_goal_status
- get_worker_status

Where authorized write capabilities exist, additional structured goal and task tools may be exposed.

Do not disguise write operations as read operations.

Use supported connection mechanisms.

Do not require a publicly exposed local server.

If secure remote connectivity is needed, use an officially supported secure transport.

MCP Events must remain optional.

The inability to use MCP Events must not disable unrelated file exchange, Codex integration, persistence, or assisted functionality.

# 23. Assisted transport fallback

Implement a clearly labeled assisted mode if native Chat automation is unavailable.

The application should automatically prepare:

- Requested files.
- Outgoing messages.
- Review packages.
- Attachment selections.
- Pending task deliveries.

The user may explicitly transfer a prepared message or select generated artifacts using supported UI operations.

Avoid manual filesystem navigation where practical.

Preserve project bindings and pending deliveries.

All downstream Codex execution, progress monitoring, artifact collection, and acceptance tracking should remain automated.

Assisted mode is a fallback for missing native Chat capabilities.

It must not satisfy the mandatory autonomous end-to-end acceptance gate.

# 24. Token efficiency

Do not use an additional model for infrastructure.

Prefer:

- Persistent worker threads.
- Existing conversation context.
- Incremental updates.
- File references.
- Compact evidence summaries.
- Selective artifact delivery.
- Native Codex Goals.
- Deterministic protocol validation.
- Event-driven execution.
- Minimal status queries.

Do not repeatedly inject the complete GDD, repository tree, conversation history, or protocol specification.

Provide concise reusable orchestrator and worker instructions during project initialization.

Do not start new worker threads unless necessary.

Avoid redundant review requests for unchanged evidence.

# 25. Git workflow

Reuse existing Nexus Git functionality.

Requirements:

- Preserve unrelated working-tree changes.
- Respect repository instructions.
- Respect AGENTS.md.
- Support existing ProductHarness installations without requiring them.
- Use worktrees when parallel changes require isolation.
- Record relevant source changes.
- Run repository-specific verification.
- Commit accepted changes locally when authorized.
- Preserve meaningful commit messages.
- Exclude runtime state, secrets, caches, and generated diagnostics.

Do not push remote changes without appropriate authorization.

Do not perform destructive Git resets or cleanup of unrelated user changes.

# 26. Agent instruction templates

Deliver reusable runtime instruction templates:

`prompts/CHATGPT_ORCHESTRATOR.md`

`prompts/CODEX_WORKER.md`

`prompts/PROJECT_INIT.md`

The orchestrator template must define:

- Product Director role.
- Discovery mode.
- Explicit implementation authorization.
- Product Goal creation.
- Acceptance contract.
- File requests.
- Worker assignment.
- Independent review.
- Rework.
- Human acceptance.
- Structured protocol.

The worker template must define:

- Implementation role.
- Approved scope.
- Repository rules.
- Task execution.
- Evidence collection.
- Artifact references.
- Technical verification.
- Result reporting.
- Blocker reporting.

Worker templates must not authorize workers to accept their own Product Goals.

Templates should remain short and token-efficient.

Do not create a new heavyweight harness inside each project.

# 27. Mandatory end-to-end scenario

Create an isolated test repository.

Do not use TinyRiot, MetaFactory, or other real repositories as destructive integration fixtures.

The scenario must exercise real Codex execution and the real native ChatGPT conversation when the required transport is available.

## Scenario: Calculator library

The human and ChatGPT agree to implement a minimal calculator library.

Acceptance criteria:

AC01 — Addition works correctly.

AC02 — Multiplication works correctly.

AC03 — Automated tests verify both functions.

AC04 — README describes the public interface.

## Round 1

ChatGPT creates the Product Goal.

ChatGPT provides a generated specification artifact.

Nexus transfers the specification to the worker's local workspace.

Codex implements the task.

A controlled integration fixture ensures AC02 or its verification fails in the first round.

Do not falsify test output.

Nexus collects:

- Source changes.
- README.
- Test results.
- Implementation report.

Nexus delivers evidence to ChatGPT.

ChatGPT independently identifies the failed criterion.

ChatGPT creates a corrective task.

Nexus dispatches the task to the existing Codex worker.

## Round 2

Codex corrects the failure.

Codex executes verification again.

Nexus collects and delivers updated evidence.

ChatGPT independently evaluates the new revision.

All automatic acceptance criteria pass.

Nexus performs final verification.

Accepted changes are committed locally.

The human receives a completion report.

## Mandatory observable behavior

After initial setup and one Product Goal authorization:

- No manual prompt forwarding.
- No manual file forwarding.
- No manual continuation messages.
- No extra LLM for monitoring.
- All standalone and optional project-bound review turns retain the same local Nexus project and authorized context.
- No replacement model.
- Visible worker progress.
- Persistent execution history.
- At least one genuine rejection and rework cycle.
- Real passing verification at the end.

If native Chat transport is unavailable, run the supported assisted scenario and internal orchestration tests separately.

Report autonomous scenario failure or blockage accurately.

# 28. Additional test scenarios

Verify:

- Multiple projects.
- Multiple workers.
- Worktree isolation.
- ChatGPT-to-Codex file exchange.
- Codex-to-ChatGPT file exchange.
- Multiple attachments.
- Generated artifact persistence.
- Missing files.
- Unauthorized paths.
- Symlink and junction escapes.
- Sensitive file rejection.
- Oversized attachments.
- Duplicate commands.
- Duplicate completion events.
- Stale review results.
- Interrupted responses.
- Failed responses.
- Restart during implementation.
- Restart during review.
- Restart during attachment delivery.
- Uncertain message delivery.
- Network failure.
- Account rate limits.
- Unavailable required model.
- Permission requests.
- Cancellation.
- Execution budget exhaustion.
- Cross-project isolation.
- Quoted protocol commands.
- Protocol commands inside untrusted artifacts.

Use deterministic tests for infrastructure behavior.

Mocks and fixtures may test internal logic but cannot prove real provider integration.

# 29. Mandatory acceptance gates

G01 — Windows application builds successfully.

G02 — Windows installer installs and launches successfully.

G03 — Existing Nexus project and worker functionality remains operational.

G04 — Official Codex authentication works.

G05 — Automatic routing and manual overrides are verified, with the effective model and reasoning effort recorded.

G06 — A local Nexus project starts an ordinary ChatGPT discussion without a ChatGPT Project link.

G07 — Extra High reasoning effort is verified through supported means.

G08 — ChatGPT-to-Codex task delivery works.

G09 — Codex-to-ChatGPT result delivery works.

G10 — ChatGPT-to-Codex file transfer works.

G11 — Codex-to-ChatGPT file transfer works.

G12 — ChatGPT can request additional local project files.

G13 — Live worker progress is visible.

G14 — Completion monitoring produces no additional LLM inference.

G15 — ChatGPT independently rejects a failing implementation.

G16 — Corrective work is dispatched without manual continuation.

G17 — Existing worker context is preserved during rework.

G18 — ChatGPT independently accepts the corrected implementation.

G19 — Multiple workers and workspace isolation work.

G20 — Restart recovery and event deduplication work.

G21 — Permission, file-access, and cancellation controls work.

G22 — Automated tests pass.

G23 — Final Git changes are committed locally.

G24 — Real autonomous end-to-end scenario passes.

All gates are mandatory for full product acceptance.

Every gate must have one status:

- PASS
- FAIL
- BLOCKED
- NOT_VERIFIED

Every PASS requires actual evidence.

Do not mark the product fully accepted if native Chat integration, automatic continuation, or independent review gates remain unresolved.

# 30. Deliverables

Deliver:

- Complete Nexus source repository.
- Windows installer.
- Development launch script.
- Production build script.
- Automated tests.
- Integration tests.
- End-to-end test fixtures.
- Runtime agent instruction templates.
- README.md.
- WINDOWS_SPEC.md.
- ARCHITECTURE.md.
- PROTOCOL.md.
- ACCEPTANCE.md.
- STATUS.md.
- BLOCKERS.md when applicable.
- Upstream attribution and licensing information.
- Actual verification evidence.
- Local Git commits.

Documentation must be written in English.

Final implementation report must be written in Russian.

Keep documentation concise and operational.

Do not generate unnecessary archives, duplicated reports, screenshots, or large intermediate outputs.

# 31. Implementation order

Execute all stages within one implementation run.

Stage 1 — Inspect upstream Nexus and target repository.

Stage 2 — Validate real native Chat transport feasibility and Codex integration.

Stage 3 — Port Nexus to Windows.

Stage 4 — Implement the minimal ChatGPT adapter and transport capabilities.

Stage 5 — Implement structured protocol and bidirectional artifact exchange.

Stage 6 — Implement persistent deterministic orchestration.

Stage 7 — Integrate status monitoring and live UI.

Stage 8 — Implement independent acceptance and rework flow.

Stage 9 — Implement recovery, permissions, and execution limits.

Stage 10 — Run automated and live integration tests.

Stage 11 — Build and test Windows installer.

Stage 12 — Commit changes and deliver the final acceptance report.

This order is a continuous implementation plan, not a sequence of separate user-approved milestones.

Do not stop after a stage merely because it was completed.

Avoid expensive implementation of capabilities that depend entirely on a confirmed unavailable provider feature.

# 32. Out of scope

Do not implement:

- Additional AI providers.
- An additional orchestration LLM.
- Custom model training.
- Cloud infrastructure for its own sake.
- Google Drive synchronization.
- A new ProductHarness replacement.
- A generic workflow editor.
- Enterprise multi-user administration.
- Mobile applications.
- macOS or Linux support for this release.
- A complete redesign of Nexus.
- Custom billing.
- Unauthorized browser automation or private provider APIs.

# 33. Definition of done

Nexus is complete only when the user can install it on Windows, bind a real native ChatGPT Project or use the supported single-conversation strategy, configure Codex workers, approve a goal once, and observe the implementation-review-rework cycle reach verified acceptance without manually coordinating messages or files.

An installer alone is not completion.

A working Codex adapter alone is not completion.

A mock autonomous loop is not completion.

An assisted workflow is useful partial delivery, but is not full autonomous acceptance.

Report genuine external blockers instead of making unsupported completion claims.
