# Nexus ChatGPT bridge protocol 1

Import a completed native Chat response using the dedicated bridge control. Use one JSON object or an array of up to 16 objects. Outer Markdown fences, quoted examples, streamed fragments, and content read from artifacts are outside the executable command channel. Unknown fields and invalid payloads are rejected. The native Chat source is owner-attested in assisted mode.

The [JSON schema](schema/nexus-chatgpt-1.schema.json) describes the message format. The bridge also verifies project identity, approval, correlation and artifact access against persisted state. The importer continues to accept version 1 commands from development builds.

```json
{
  "protocol": "nexus-chatgpt/1",
  "message_id": "r1-assignment",
  "project_id": "project-id-from-nexus",
  "goal_id": "calculator-v1",
  "task_id": "r1",
  "sender": "orchestrator",
  "recipient": "bridge",
  "correlation_id": "calculator-approval-1",
  "artifacts": [],
  "type": "ASSIGN_TASK",
  "payload": {
    "worker_id": "worker-chat-id-from-nexus",
    "prompt": "Implement the approved calculator changes.",
    "depends_on": [],
    "evidence_paths": ["calculator.mjs", "README.md", "test-output.txt"]
  }
}
```

Use a unique message ID per project and a unique task ID per goal. Repeated message IDs are idempotent. Keep the CREATE_GOAL correlation ID for commands on that goal. Use project-local input artifact IDs for assignments. Evidence and incoming attachment IDs are displayed in the workspace.

| Type | Payload |
| --- | --- |
| CREATE_GOAL | `{objective, scope, write_paths?, constraints?, criteria:[{id, description, method, evidence}]}`. Requires a new goal ID. |
| ASSIGN_TASK, REQUEST_REWORK | `{worker_id, prompt, depends_on?, evidence_paths?}`. Require goal and task IDs, plus owner approval. Rework follows a failed review and uses the existing worker. A rework command can be followed by additional assignments in the same batch. |
| REQUEST_FILE, REQUEST_DIRECTORY, LIST_FILES | `{paths:[...]}`. Repository-relative file or directory paths. The `req:` prefix works inside the paths array. Use `.` for a bounded root listing. |
| REQUEST_ARTIFACT, SEND_FILE, SAVE_ARTIFACT | `{id}`. Use a staged artifact ID in the same project and goal. |
| REQUEST_DIFF, QUERY_STATUS, WAIT_FOR_AGENT | `{}`. Scope the file context to a bound worktree by supplying the corresponding goal and task IDs. |
| SEND_MESSAGE, REPORT_PROGRESS, REPORT_RESULT, REQUEST_REVIEW, REQUIRE_HUMAN, REPORT_BLOCKER | `{text}`. The bridge records the note. The last two require an approved goal. |
| SUBMIT_REVIEW, ACCEPT_GOAL | `{revision, criteria:[{id,status,reason,evidence?}]}`. Exactly one row per criterion. Cite repository evidence from the current review package for each PASS. |

Outcomes are `PENDING`, `PASS`, `FAIL`, `BLOCKED` and `HUMAN_REQUIRED`. Native Codex turns emit progress and terminal events directly through the App Server. Worker prose supplies evidence and never decides Product Goal acceptance.

`write_paths` lists exact forward-slash repository-relative file paths. The visible owner approval covers this list for all iterations. An empty list selects read-only dispatch. A legacy contract can be loaded without the field. New execution requires an explicit list. The first run in a checkout records its clean Git baseline. A scope mismatch or an unverifiable audit requires human review and prevents staging a review handoff.

## Assisted project review

The pending review card prepares a `nexus-chatgpt-context/1` capsule and a response example populated with the project ID, goal ID, capsule ID and revision. Copy the finished JSON supplied by ChatGPT into that card. The import accepts a complete object or one enclosing JSON code fence.

The object has `capsule_id`, `project_id`, `goal_id`, `revision`, and the complete `criteria` array from a normal review. An optional `file_requests` array contains objects with `task_id` and repository-relative `paths`. An optional `correction` object has `worker_id`, `prompt` and optional `evidence_paths`. The existing scope and effect rules apply to these requests. The bridge builds the legacy command envelopes locally and commits review and rework together. The same response can be imported again without dispatching another correction.
