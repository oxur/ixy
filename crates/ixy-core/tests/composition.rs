//! arc02 composition demonstration (B-7…B-11) — reproduced at arc scale.
//!
//! Drives the **public** `ixy-core` surface end-to-end over synthetic fixtures
//! (no real conversation content) and asserts the five arc-composition
//! properties. Each `#[test]` maps to one B-row. This is evidence for the arc
//! close; it does not itself close the arc.

use ixy_core::{
    CodeContext, CodeOutcome, CodeSidecar, Corpus, MessageId, MessageKey, MessageKind,
    NormalizedMessage, SessionId, Source, collect_compaction_bridges, extract_memory,
    extract_project, extract_session_meta, normalize_code_record, normalize_desktop_conversation,
};

// --- synthetic Code JSONL (kind variety + the compaction bridge + sidecars) ---
const CODE_USER: &str = r#"{"type":"user","uuid":"u1","parentUuid":null,"sessionId":"s1","cwd":"/home/x/proj","timestamp":"2026-06-01T00:00:00Z","message":{"role":"user","content":"hi"}}"#;
const CODE_ASSISTANT: &str = r#"{"type":"assistant","uuid":"a1","parentUuid":"u1","sessionId":"s1","cwd":"/home/x/proj","timestamp":"2026-06-01T00:01:00Z","message":{"role":"assistant","model":"claude-opus-4-8","content":[{"type":"text","text":"hello"}]}}"#;
const CODE_SYSTEM: &str = r#"{"type":"system","uuid":"sys1","parentUuid":"a1","sessionId":"s1","timestamp":"2026-06-01T00:02:00Z","subtype":"turn_duration"}"#;
const CODE_ATTACHMENT: &str = r#"{"type":"attachment","uuid":"att1","parentUuid":"a1","sessionId":"s1","timestamp":"2026-06-01T00:03:00Z","attachment":{"type":"file","content":"ctx"}}"#;
const CODE_BOUNDARY: &str = r#"{"type":"system","uuid":"bnd1","parentUuid":null,"logicalParentUuid":"tail1","sessionId":"s1","timestamp":"2026-06-01T00:04:00Z","subtype":"compact_boundary"}"#;
const CODE_POST: &str = r#"{"type":"assistant","uuid":"post1","parentUuid":"bnd1","sessionId":"s1","timestamp":"2026-06-01T00:05:00Z","message":{"role":"assistant","content":[{"type":"text","text":"resumed"}]}}"#;
const CODE_AI_TITLE: &str = r#"{"type":"ai-title","aiTitle":"Fix CI","sessionId":"s1"}"#;
const CODE_PR_LINK: &str = r#"{"type":"pr-link","prUrl":"http://pr/1","sessionId":"s1"}"#;
const CODE_LAST_PROMPT: &str =
    r#"{"type":"last-prompt","lastPrompt":"EXCLUDED-RESUME","sessionId":"s1"}"#;

const CODE_LINES: [&str; 9] = [
    CODE_USER,
    CODE_ASSISTANT,
    CODE_SYSTEM,
    CODE_ATTACHMENT,
    CODE_BOUNDARY,
    CODE_POST,
    CODE_AI_TITLE,
    CODE_PR_LINK,
    CODE_LAST_PROMPT,
];

// --- synthetic Desktop conversation (account + a branch; all Authored) ---
const DESKTOP_CONV: &str = r#"{"uuid":"conv-1","account":{"uuid":"acct-1"},"created_at":"2026-06-01T00:00:00Z","updated_at":"2026-06-01T02:00:00Z","chat_messages":[
{"uuid":"dm-root","parent_message_uuid":"00000000-0000-4000-8000-000000000000","sender":"human","content":[{"type":"text","text":"hi"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:00:00Z","updated_at":"2026-06-01T00:00:00Z"},
{"uuid":"dm-a","parent_message_uuid":"dm-root","sender":"assistant","content":[{"type":"text","text":"hello"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:01:00Z","updated_at":"2026-06-01T00:01:00Z"},
{"uuid":"dm-b1","parent_message_uuid":"dm-a","sender":"human","content":[{"type":"text","text":"e1"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:02:00Z","updated_at":"2026-06-01T00:02:00Z"},
{"uuid":"dm-b2","parent_message_uuid":"dm-a","sender":"human","content":[{"type":"text","text":"e2"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:03:00Z","updated_at":"2026-06-01T00:03:00Z"}
]}"#;

// --- synthetic entities ---
const PROJECT_JSON: &str = r#"{"uuid":"proj-1","name":"ixy","description":"d","prompt_template":"tmpl","docs":[{"uuid":"doc-1","filename":"n.md","content":"c","created_at":"2026-06-01T00:00:00Z"}]}"#;
const MEMORY_JSON: &str =
    r#"[{"account_uuid":"acct-1","conversations_memory":"m","project_memories":{"proj-1":"x"}}]"#;

// --- synthetic Code batch for the merge properties (same key, differing time) ---
const CODE_A: &str = r#"{"type":"assistant","uuid":"mA","parentUuid":null,"sessionId":"s9","timestamp":"2026-06-01T00:00:00Z","message":{"role":"assistant","content":[]}}"#;
const CODE_B_V1: &str = r#"{"type":"assistant","uuid":"mB","parentUuid":null,"sessionId":"s9","timestamp":"2026-06-01T00:00:00Z","message":{"role":"assistant","content":[]}}"#;
const CODE_B_V2: &str = r#"{"type":"assistant","uuid":"mB","parentUuid":null,"sessionId":"s9","timestamp":"2026-06-02T00:00:00Z","message":{"role":"assistant","content":[]}}"#;

/// Normalizes the main Code batch: returns the produced messages plus the
/// `(SessionId, CodeSidecar)` pairs (the caller supplies the session id, which
/// `CodeSidecar` does not carry — see the report note). All fixtures use `s1`.
fn main_code_batch() -> (Vec<NormalizedMessage>, Vec<(SessionId, CodeSidecar)>) {
    let bridges = collect_compaction_bridges(CODE_LINES);
    let ctx = CodeContext {
        source_file: "session.jsonl".to_string(),
        compaction_bridges: bridges,
        ..Default::default()
    };
    let mut messages = Vec::new();
    let mut sidecars = Vec::new();
    for line in CODE_LINES {
        match normalize_code_record(line, &ctx).expect("synthetic record normalizes") {
            CodeOutcome::Message(message) => messages.push(*message),
            CodeOutcome::Sidecar(sidecar) => {
                sidecars.push((SessionId::new("s1").expect("non-empty"), sidecar));
            }
            _ => panic!("unexpected CodeOutcome variant"),
        }
    }
    (messages, sidecars)
}

fn normalize_one_code(line: &str, ctx: &CodeContext) -> NormalizedMessage {
    match normalize_code_record(line, ctx).expect("synthetic record normalizes") {
        CodeOutcome::Message(message) => *message,
        _ => panic!("expected a message"),
    }
}

/// B-7 — both sources normalize into one `Corpus` of one `NormalizedMessage` type.
#[test]
fn b7_both_sources_into_one_corpus() {
    let (code_messages, _) = main_code_batch();
    let desktop_messages =
        normalize_desktop_conversation(DESKTOP_CONV).expect("desktop normalizes");

    let corpus: Corpus = code_messages.into_iter().chain(desktop_messages).collect();

    assert!(
        corpus.iter().any(|m| m.source() == Source::Code),
        "Code present"
    );
    assert!(
        corpus.iter().any(|m| m.source() == Source::Desktop),
        "Desktop present"
    );
    assert!(corpus.len() >= 2);
}

/// B-8 — sparse-union provenance is faithful per source, in one demo.
#[test]
fn b8_sparse_union_provenance() {
    let (code_messages, _) = main_code_batch();
    let code = code_messages
        .iter()
        .find(|m| m.id().as_str() == "a1")
        .expect("assistant present");
    let cp = code.provenance();
    assert!(cp.model().is_some(), "Code fills model");
    assert!(cp.project_cwd().is_some(), "Code fills cwd");
    assert!(cp.account().is_none(), "Code has no account");

    let desktop_messages =
        normalize_desktop_conversation(DESKTOP_CONV).expect("desktop normalizes");
    let dp = desktop_messages[0].provenance();
    assert!(dp.account().is_some(), "Desktop fills account");
    assert!(dp.model().is_none(), "Desktop has no model");
    assert!(dp.project_cwd().is_none(), "Desktop has no cwd");
}

/// B-9 — dedup (idempotent), monotonic (retain), newer-`updated` wins.
#[test]
fn b9_dedup_monotonic_newer_wins() {
    let ctx = CodeContext {
        source_file: "s.jsonl".to_string(),
        ..Default::default()
    };
    let a = normalize_one_code(CODE_A, &ctx);
    let b_v1 = normalize_one_code(CODE_B_V1, &ctx);
    let b_v2 = normalize_one_code(CODE_B_V2, &ctx);

    let mut corpus = Corpus::new();
    corpus.merge(vec![a.clone(), b_v1.clone()]);
    let baseline = corpus.len();
    assert_eq!(baseline, 2);

    corpus.merge(vec![a.clone(), b_v1.clone()]); // same batch again
    assert_eq!(corpus.len(), baseline, "re-merge is idempotent");

    // A later batch omits A and carries a newer B.
    corpus.merge(vec![b_v2.clone()]);
    let key_a = MessageKey::new(Source::Code, MessageId::new("mA").expect("non-empty"));
    let key_b = MessageKey::new(Source::Code, MessageId::new("mB").expect("non-empty"));
    assert!(corpus.get(&key_a).is_some(), "A retained (monotonic)");
    assert_eq!(
        corpus.get(&key_b).expect("B present").updated(),
        b_v2.updated(),
        "newer B won"
    );
    assert_eq!(corpus.len(), baseline, "still exactly two keys");
}

/// B-10 — non-lossy: every message and every entity carries a `raw_ref`.
#[test]
fn b10_non_lossy_raw_ref() {
    let (code_messages, sidecars) = main_code_batch();
    let desktop_messages =
        normalize_desktop_conversation(DESKTOP_CONV).expect("desktop normalizes");
    let corpus: Corpus = code_messages.into_iter().chain(desktop_messages).collect();

    for message in corpus.iter() {
        let raw_ref = message.raw_ref();
        assert!(!raw_ref.locator().as_str().is_empty(), "message locator");
        assert!(matches!(raw_ref.source(), Source::Code | Source::Desktop));
    }

    let project = extract_project(PROJECT_JSON).expect("project extracts");
    assert!(
        !project.raw_ref().locator().as_str().is_empty(),
        "project raw_ref"
    );

    let memories = extract_memory(MEMORY_JSON).expect("memory extracts");
    assert!(
        !memories[0].raw_ref().locator().as_str().is_empty(),
        "memory raw_ref"
    );

    let metas = extract_session_meta(sidecars).expect("session meta folds");
    assert!(
        metas
            .iter()
            .all(|m| !m.raw_ref().locator().as_str().is_empty()),
        "session-meta raw_ref"
    );
}

/// B-11 — full taxonomy: all three kinds, the re-homed bridge, the three
/// entities, and an excluded sidecar absent from the fold.
#[test]
fn b11_taxonomy_kinds_bridge_entities_exclusions() {
    let (code_messages, sidecars) = main_code_batch();

    // All three MessageKinds appear among the Code messages.
    assert!(
        code_messages
            .iter()
            .any(|m| m.kind() == MessageKind::Authored)
    );
    assert!(
        code_messages
            .iter()
            .any(|m| m.kind() == MessageKind::Context)
    );
    assert!(code_messages.iter().any(|m| m.kind() == MessageKind::Event));

    // The post-compaction message threads across the boundary to the pre-compaction
    // tail (not to the Event boundary itself).
    let post = code_messages
        .iter()
        .find(|m| m.id().as_str() == "post1")
        .expect("post-compaction message present");
    assert_eq!(
        post.thread().parent_id().map(MessageId::as_str),
        Some("tail1"),
        "re-homed across the compaction boundary"
    );

    // The three entities extract.
    assert_eq!(
        extract_project(PROJECT_JSON).expect("project").docs().len(),
        1
    );
    assert_eq!(extract_memory(MEMORY_JSON).expect("memory").len(), 1);

    // An excluded sidecar is present in the raw pairs but absent from the entity.
    assert!(
        sidecars
            .iter()
            .any(|(_, s)| matches!(s, CodeSidecar::LastPrompt(_))),
        "last-prompt present in raw pairs"
    );
    let metas = extract_session_meta(sidecars).expect("session meta folds");
    let s1 = metas
        .iter()
        .find(|m| m.session_id().as_str() == "s1")
        .expect("session s1 meta");
    assert_eq!(s1.title(), Some("Fix CI"), "kept: ai-title");
    assert_eq!(s1.pr_links().len(), 1);
    assert_eq!(s1.pr_links()[0], "http://pr/1", "kept: pr-link");
    // The excluded last-prompt content never surfaces in the entity.
    assert!(
        !format!("{s1:?}").contains("EXCLUDED-RESUME"),
        "excluded sidecar must not leak into SessionMeta"
    );
}
