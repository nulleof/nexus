use super::{commands, files, protocol, state::*};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

const PROJECT_URL: &str = "https://chatgpt.com/g/g-p-project-fixture/project";
const FIRST_REVIEW: &str = "https://chatgpt.com/g/g-p-project-fixture/c/fixture-review-one";
const SECOND_REVIEW: &str = "https://chatgpt.com/c/fixture-review-two";

fn project_pending() -> Bridge {
    let mut state = proposed();
    super::continuation::bind(
        &mut state,
        PROJECT_URL,
        "https://chatgpt.com/c/test-fixture",
        true,
        100,
    )
    .unwrap();
    let goal = state.active_mut().unwrap();
    goal.approved_at = Some(120);
    goal.state = GoalState::Approved;
    let mut task = message(
        "ASSIGN_TASK",
        json!({"worker_id":"coder","prompt":"Implement the goal",
        "evidence_paths":["test.log"]}),
        "assignment",
    );
    task["task_id"] = json!("round-one");
    import(&mut state, task).unwrap();
    state.artifacts.push(Artifact {
        id: "proof".into(),
        project_id: state.project_id.clone(),
        goal_id: Some("calculator-v1".into()),
        task_id: Some("round-one".into()),
        producer: "repository".into(),
        filename: "test.log".into(),
        content_type: "text/plain".into(),
        size: 1,
        hash: "hash".into(),
        revision: "hash".into(),
        at: 140,
        recipient: "orchestrator".into(),
    });
    let goal = state.active_mut().unwrap();
    goal.tasks[0].state = TaskState::Completed;
    goal.state = GoalState::ReviewPending;
    goal.review_revision = Some("revision-one".into());
    goal.review_artifacts = vec!["proof".into()];
    super::continuation::queue(&mut state, 150).unwrap();
    state
}

fn project_report(state: &Bridge, status: &str) -> Value {
    let goal = state.active().unwrap();
    let mut report = json!({
        "capsule_id":state.active_conversation,"project_id":state.project_id,"goal_id":goal.id,
        "revision":goal.review_revision,
        "criteria":[{"id":"AC01","status":"PASS","reason":"Addition passed","evidence":["proof"]},
            {"id":"AC02","status":status,"reason":"Multiplication result checked","evidence":["proof"]}],
    });
    if status == "FAIL" {
        report["correction"] = json!({"worker_id":"coder","prompt":"Correct multiplication in scope"});
    }
    report
}

#[test]
fn project_binding_is_confirmed_and_normalizes_project_slug() {
    use super::continuation::*;
    let mut state = Bridge::new("calculator".into());
    let url = "https://chatgpt.com/g/g-p-aabbccddeeff11223344556677889900-name/project";
    let primary = "https://chatgpt.com/g/g-p-aabbccddeeff11223344556677889900/c/discussion-fixture";
    assert!(bind(&mut state, url, primary, false, 100).is_err());
    assert!(bind(&mut state, url, FIRST_REVIEW, true, 100).is_err());
    bind(&mut state, url, primary, true, 100).unwrap();
    bind(
        &mut state,
        url,
        "https://chatgpt.com/c/discussion-fixture",
        true,
        150,
    )
    .unwrap();
    assert_eq!(state.conversations.len(), 1);
    assert_eq!(
        state.conversations[0].membership,
        Verification::UserConfirmedWithMatchingLink
    );
    assert_eq!(
        state.continuation_capabilities().strategy,
        Strategy::AssistedProject
    );
    assert_eq!(
        select_strategy(
            true,
            &[Strategy::NewProjectConversation, Strategy::BranchInProject]
        ),
        Strategy::BranchInProject
    );
    assert_eq!(
        select_strategy(false, &[Strategy::BranchInProject]),
        Strategy::AssistedExisting
    );
    assert!(project_link("https://chatgpt.com.invalid/g/g-p-project-fixture/project").is_err());
}

#[test]
fn project_link_is_sufficient_to_save_identity_and_attach_conversation_later() {
    use super::continuation::*;
    let mut state = Bridge::new("calculator".into());
    bind(&mut state, PROJECT_URL, "", true, 100).unwrap();
    let primary = state.active_conversation.clone().unwrap();
    assert!(state.conversation.is_none());
    assert!(state.conversations[0].native_url.is_none());
    assert!(!state.continuation_capabilities().autonomous);
    assert_eq!(
        state.continuation_capabilities().blocked_reason,
        Some("NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE")
    );

    let mut restored: Bridge = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    let cross_project = "https://chatgpt.com/g/g-p-other-project/c/discussion-fixture";
    assert!(bind(&mut restored, PROJECT_URL, cross_project, true, 120).is_err());
    assert!(restored.conversation.is_none());
    let discussion = "https://chatgpt.com/g/g-p-project-fixture/c/discussion-fixture";
    bind(&mut restored, PROJECT_URL, discussion, true, 140).unwrap();
    bind(&mut restored, PROJECT_URL, "", true, 150).unwrap();
    assert_eq!(restored.active_conversation.as_deref(), Some(primary.as_str()));
    assert_eq!(restored.conversations.len(), 1);
    assert_eq!(restored.conversations[0].native_url.as_deref(), Some(discussion));
    assert_eq!(restored.native_project.unwrap().confirmed_at, 100);
}

#[test]
fn queued_capsule_is_exact_deterministic_and_survives_a_restart() {
    let mut state = project_pending();
    let id = state.active_conversation.clone().unwrap();
    let before = serde_json::to_vec(&state).unwrap();
    let mut restored: Bridge = serde_json::from_slice(&before).unwrap();
    super::continuation::queue(&mut restored, 400).unwrap();
    assert_eq!(before, serde_json::to_vec(&restored).unwrap());
    let capsule = state.conversations.last().unwrap().capsule.as_ref().unwrap();
    assert_eq!(capsule["approved_contract"]["criteria"][0]["id"], "AC01");
    assert_eq!(
        capsule["approved_contract"]["criteria"][0]["description"],
        "Addition works"
    );
    assert_eq!(
        capsule["remaining_budget"]["execution_seconds_at_preparation"],
        3570
    );
    assert_eq!(
        state.deliveries.last().unwrap().continuation_id.as_ref(),
        Some(&id)
    );
    assert!(
        super::continuation::confirm(&mut state, &id, "https://chatgpt.com/c/test-fixture", true, false)
            .is_err()
    );
    assert!(super::continuation::confirm(
        &mut state,
        &id,
        "https://chatgpt.com/g/g-p-other/c/fixture-review-one",
        true,
        false
    )
    .is_err());
    super::continuation::confirm(&mut state, &id, FIRST_REVIEW, true, false).unwrap();
    assert!(super::continuation::confirm(&mut state, &id, SECOND_REVIEW, true, false).is_err());
    assert_eq!(
        state.conversations.last().unwrap().native_url.as_deref(),
        Some(FIRST_REVIEW)
    );
}

#[test]
fn legacy_project_keeps_bindings_and_history_without_granting_an_implicit_write_scope() {
    use super::continuation::RoutingMode;
    let original = project_pending();
    let mut saved = serde_json::to_value(&original).unwrap();
    saved.as_object_mut().unwrap().remove("routing_mode");
    saved["goals"][0].as_object_mut().unwrap().remove("scope_baselines");
    saved["goals"][0]["contract"].as_object_mut().unwrap().remove("write_paths");
    let restored: Bridge = serde_json::from_value(saved).unwrap();
    assert_eq!(restored.routing_mode, RoutingMode::Auto);
    assert_eq!(restored.conversation, original.conversation);
    assert_eq!(restored.active_conversation, original.active_conversation);
    assert_eq!(restored.conversations.len(), original.conversations.len());
    assert_eq!(restored.native_project.unwrap().url, original.native_project.unwrap().url);
    assert!(restored.goals[0].scope_baselines.is_empty());
    assert!(restored.goals[0].contract.approved_write_paths().is_err());
}

#[test]
fn separate_project_reviews_preserve_contract_and_dispatch_rework_once() {
    use super::continuation::*;
    let mut state = project_pending();
    let first = project_report(&state, "FAIL").to_string();
    let path = Path::new(".");
    assert!(super::continuation::import(
        &mut state,
        path,
        FIRST_REVIEW,
        false,
        false,
        false,
        parse_report(&first).unwrap()
    )
    .is_err());
    import_review(&mut state, FIRST_REVIEW, &first);
    import_review(&mut state, FIRST_REVIEW, &first);
    assert_eq!(state.active().unwrap().tasks.len(), 2);
    assert_eq!(state.active().unwrap().tasks[1].spec.evidence_paths, ["test.log"]);
    assert_eq!(state.workers[0].thread.as_deref(), Some("retained-thread"));
    let first_id = state.active_conversation.clone();
    let goal = state.active_mut().unwrap();
    assert_eq!(goal.iteration, 2);
    assert_eq!(goal.reviews[0].conversation_id, first_id);
    goal.tasks[1].state = TaskState::Completed;
    goal.state = GoalState::ReviewPending;
    goal.review_revision = Some("revision-two".into());
    goal.review_artifacts = vec!["proof".into()];
    queue(&mut state, 180).unwrap();
    let record = state.conversations.last().unwrap();
    assert_eq!(record.previous_id, first_id);
    assert_eq!(
        record.capsule.as_ref().unwrap()["previous_review"]["criteria"][1]["status"],
        "FAIL"
    );
    let mut second = project_report(&state, "PASS");
    second["revision"] = json!("revision-one");
    assert!(super::continuation::import(
        &mut state,
        path,
        SECOND_REVIEW,
        true,
        false,
        false,
        parse_report(&second.to_string()).unwrap()
    )
    .is_err());
    second = project_report(&state, "PASS");
    second["goal_id"] = json!("unrelated");
    assert!(super::continuation::import(
        &mut state,
        path,
        SECOND_REVIEW,
        true,
        false,
        false,
        parse_report(&second.to_string()).unwrap()
    )
    .is_err());
    second = project_report(&state, "PASS");
    second["criteria"][0]["description"] = json!("Changed contract");
    assert!(parse_report(&second.to_string()).is_err());
    second = project_report(&state, "PASS");
    second["criteria"][0]["evidence"] = json!([]);
    assert!(super::continuation::import(
        &mut state,
        path,
        SECOND_REVIEW,
        true,
        false,
        false,
        parse_report(&second.to_string()).unwrap()
    )
    .is_err());
    let accepted = project_report(&state, "PASS").to_string();
    import_review(&mut state, SECOND_REVIEW, &accepted);
    assert_eq!(state.conversations.len(), 3);
    assert_eq!(state.active().unwrap().state, GoalState::Accepted);
    assert_eq!(state.active().unwrap().reviews.len(), 2);
    assert_eq!(state.conversations[2].reasoning, Verification::Unverified);
}

fn import_review(state: &mut Bridge, url: &str, input: &str) {
    let report = super::continuation::parse_report(input).unwrap();
    super::continuation::import(state, Path::new("."), url, true, false, true, report).unwrap();
}

fn message(kind: &str, payload: Value, id: &str) -> Value {
    json!({
        "protocol":"nexus-chatgpt/1","message_id":id,"project_id":"calculator",
        "goal_id":"calculator-v1","sender":"orchestrator","recipient":"bridge",
        "correlation_id":"acceptance-v1","type":kind,"payload":payload
    })
}

fn import(state: &mut Bridge, message: Value) -> Result<(), String> {
    for row in protocol::parse(&message.to_string())? {
        commands::apply(state, Path::new("."), row)?;
    }
    Ok(())
}

fn proposed() -> Bridge {
    let mut state = Bridge::new("calculator".into());
    state.conversation = Some("https://chatgpt.com/c/test-fixture".into());
    let goal = message(
        "CREATE_GOAL",
        json!({
            "objective":"Implement a calculator","scope":"calculator.mjs","write_paths":["calculator.mjs"],
            "criteria":[{"id":"AC01","description":"Addition works","method":"node --test","evidence":"test output"},
                {"id":"AC02","description":"Multiplication works","method":"node --test","evidence":"test output"}]
        }),
        "proposal",
    );
    import(&mut state, goal.clone()).unwrap();
    import(&mut state, goal).unwrap();
    assert_eq!(state.events.len(), 1);
    state.workers.push(Worker {
        id: "coder".into(),
        name: "Calculator worker".into(),
        thread: Some("retained-thread".into()),
        workspace: std::env::temp_dir(),
    });
    state
}

#[test]
fn strict_complete_protocol_only() {
    let valid = message("QUERY_STATUS", json!({}), "message");
    assert!(protocol::parse(&valid.to_string()).is_ok());
    let mut legacy = valid.clone();
    legacy["protocol"] = json!(concat!("codex", "orc", "/1"));
    let imported = protocol::parse(&legacy.to_string()).unwrap();
    assert_eq!(imported[0].protocol, "nexus-chatgpt/1");
    let mut invalid = valid.clone();
    invalid["unknown"] = json!(true);
    assert!(protocol::parse(&invalid.to_string()).is_err());
    invalid = valid.clone();
    invalid["payload"] = json!({"unknown":true});
    assert!(protocol::parse(&invalid.to_string()).is_err());
    invalid = valid.clone();
    invalid["protocol"] = json!("nexus-chatgpt/2");
    assert!(protocol::parse(&invalid.to_string()).is_err());
    assert!(protocol::parse(&json!([valid, valid]).to_string()).is_err());
    assert!(protocol::parse(&format!("Discussion: `{valid}`")).is_err());
    assert!(protocol::parse(&format!("```json\n{valid}\n```")).is_err());
    assert!(protocol::parse("\"req:README.md\"").is_err());
}

#[test]
fn rejection_rework_and_revision_are_bound_to_the_original_worker() {
    let mut state = proposed();
    let mut assignment = message(
        "ASSIGN_TASK",
        json!({"worker_id":"coder","prompt":"Implement addition and multiplication"}),
        "assign",
    );
    assignment["task_id"] = json!("round-1");
    assert!(import(&mut state, assignment.clone()).is_err());

    let goal = state.active_mut().unwrap();
    goal.approved_at = Some(unix_seconds());
    goal.state = GoalState::Approved;
    let mut cross_project = assignment.clone();
    cross_project["project_id"] = json!("unrelated");
    assert!(import(&mut state, cross_project).is_err());
    let mut worker_attempt = assignment.clone();
    worker_attempt["sender"] = json!("worker");
    assert!(import(&mut state, worker_attempt).is_err());
    import(&mut state, assignment).unwrap();

    let artifact = Artifact {
        id: "proof".into(),
        project_id: state.project_id.clone(),
        goal_id: Some("calculator-v1".into()),
        task_id: Some("round-1".into()),
        producer: "repository".into(),
        filename: "test.log".into(),
        content_type: "text/plain".into(),
        size: 100,
        hash: "fixture".into(),
        revision: "fixture".into(),
        at: unix_seconds(),
        recipient: "orchestrator".into(),
    };
    state.artifacts.push(artifact);
    let goal = state.active_mut().unwrap();
    goal.tasks[0].state = TaskState::Completed;
    goal.state = GoalState::ReviewPending;
    goal.review_revision = Some("revision-a".into());
    goal.review_artifacts = vec!["proof".into()];
    let mut decision = message(
        "SUBMIT_REVIEW",
        json!({"revision":"wrong","criteria":[
            {"id":"AC01","status":"PASS","reason":"Addition test passed","evidence":["proof"]},
            {"id":"AC02","status":"FAIL","reason":"Multiplication failed","evidence":["proof"]}
        ]}),
        "review-a",
    );
    assert!(import(&mut state, decision.clone()).is_err());
    decision["payload"]["revision"] = json!("revision-a");
    import(&mut state, decision).unwrap();
    assert_eq!(state.active().unwrap().state, GoalState::ReworkRequired);

    let mut rework = message(
        "REQUEST_REWORK",
        json!({"worker_id":"coder","prompt":"Fix multiplication"}),
        "rework",
    );
    rework["task_id"] = json!("round-2");
    import(&mut state, rework).unwrap();
    assert_eq!(state.active().unwrap().iteration, 2);
    assert_eq!(state.workers[0].thread.as_deref(), Some("retained-thread"));

    let goal = state.active_mut().unwrap();
    goal.tasks[1].state = TaskState::Completed;
    goal.state = GoalState::ReviewPending;
    goal.review_revision = Some("revision-b".into());
    goal.review_artifacts = vec!["proof".into()];
    import(
        &mut state,
        message(
            "ACCEPT_GOAL",
            json!({"revision":"revision-b","criteria":[
                {"id":"AC01","status":"PASS","reason":"Addition passed","evidence":["proof"]},
                {"id":"AC02","status":"PASS","reason":"Multiplication passed","evidence":["proof"]}
            ]}),
            "review-b",
        ),
    )
    .unwrap();
    assert_eq!(state.active().unwrap().state, GoalState::Accepted);
}

#[test]
fn restart_preserves_review_and_marks_unconfirmed_effects() {
    let mut state = proposed();
    import(&mut state, message("QUERY_STATUS", json!({}), "status")).unwrap();
    state.deliveries[0].state = DeliveryState::Prepared;
    let goal = state.active_mut().unwrap();
    goal.approved_at = Some(unix_seconds());
    goal.state = GoalState::Approved;
    let mut assign = message(
        "ASSIGN_TASK",
        json!({"worker_id":"coder","prompt":"Implement it"}),
        "assign",
    );
    assign["task_id"] = json!("round-1");
    import(&mut state, assign).unwrap();
    let goal = state.active_mut().unwrap();
    goal.tasks[0].state = TaskState::Running;
    goal.tasks[0].run_id = "gone".into();
    goal.tasks[0].turn_id = Some("known-turn".into());
    let mut restored: Bridge = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    assert!(restored.recover());
    assert!(!restored.recover());
    assert_eq!(restored.active().unwrap().state, GoalState::RecoveryRequired);
    assert_eq!(
        restored.active().unwrap().tasks[0].turn_id.as_deref(),
        Some("known-turn")
    );
    assert_eq!(restored.deliveries[0].state, DeliveryState::Uncertain);
}

#[test]
fn paths_and_chat_urls_are_scoped() {
    let root = std::env::temp_dir()
        .join(crate::project_id())
        .join("project space");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("readme.md"), "scope").unwrap();
    fs::write(root.join(".env"), "secret=fixture").unwrap();
    let root = fs::canonicalize(root).unwrap();
    assert!(files::resolve(&root, "readme.md").is_ok());
    for raw in [
        "../outside.txt",
        ".env",
        ".git/config",
        "readme.md:alt",
        "not-found.md",
        "C:/elsewhere",
        "//host/share",
    ] {
        assert!(files::resolve(&root, raw).is_err(), "{raw}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("readme.md"), root.join("alias.md")).unwrap();
        assert!(files::resolve(&root, "alias.md").is_err());
    }
    assert!(conversation("https://chatgpt.com/g/g-p-project/c/chat-id-1234?model=x").is_ok());
    for bad in [
        "https://chatgpt.com.evil.test/c/chat-id-1234",
        "https://me@chatgpt.com/c/chat-id-1234",
        "http://chatgpt.com/c/chat-id-1234",
        "https://chatgpt.com/share/chat-id-1234",
    ] {
        assert!(conversation(bad).is_err());
    }
    let _ = fs::remove_dir_all(root.parent().unwrap());
}
