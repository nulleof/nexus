use super::{commands, files, protocol, state::*};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn message(kind: &str, payload: Value, id: &str) -> Value {
    json!({
        "protocol":"codexorc/1","message_id":id,"project_id":"calculator",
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
            "objective":"Implement a calculator","scope":"calculator.mjs",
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
    let mut invalid = valid.clone();
    invalid["unknown"] = json!(true);
    assert!(protocol::parse(&invalid.to_string()).is_err());
    invalid = valid.clone();
    invalid["payload"] = json!({"unknown":true});
    assert!(protocol::parse(&invalid.to_string()).is_err());
    invalid = valid.clone();
    invalid["protocol"] = json!("codexorc/2");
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
