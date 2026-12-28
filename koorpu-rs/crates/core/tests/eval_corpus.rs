//! Native Rust runner for the committed `koorpu/evals/corpus/` evaluation suite
//! (ADR-0016 convergence gate). Executes dedupe and gate cases offline with zero
//! network or model calls.

use koorpu_core::{
    compute_dedupe_key, evaluate_posting_with_options, Candidate, GateVerdict, ScoringModel,
};
use serde_json::Value;
use std::path::PathBuf;

fn corpus_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("koorpu")
        .join("evals")
        .join("corpus")
        .join(name)
}

#[test]
fn eval_corpus_dedupe_cases_match_labels() {
    let raw = std::fs::read_to_string(corpus_path("dedupe.json")).expect("dedupe.json exists");
    let cases: Vec<Value> = serde_json::from_str(&raw).expect("valid dedupe.json");
    assert!(!cases.is_empty(), "dedupe corpus must be non-empty");

    let mut matched = 0usize;
    let mut total = 0usize;
    for case in &cases {
        let id = case["id"].as_str().unwrap_or("?");
        let expected_dup = case["labels"]["duplicate"].as_bool().expect("duplicate bool");
        let a = &case["pair"]["a"];
        let b = &case["pair"]["b"];
        let key_a = compute_dedupe_key(
            a["company"].as_str().unwrap_or(""),
            a["title"].as_str().unwrap_or(""),
            a["location"].as_str(),
            a["url"].as_str().unwrap_or(""),
        );
        let key_b = compute_dedupe_key(
            b["company"].as_str().unwrap_or(""),
            b["title"].as_str().unwrap_or(""),
            b["location"].as_str(),
            b["url"].as_str().unwrap_or(""),
        );
        let predicted_dup = key_a == key_b;
        total += 1;
        if predicted_dup == expected_dup {
            matched += 1;
        } else {
            eprintln!("dedupe diff [{id}] kind={}: expected={expected_dup}, got={predicted_dup}", case["kind"]);
        }
    }
    let accuracy = matched as f64 / total as f64;
    assert!(
        accuracy >= 0.85,
        "dedupe corpus accuracy dropped to {matched}/{total} ({:.1}%)",
        accuracy * 100.0
    );
}

#[test]
fn eval_corpus_gate_cases_enforce_hard_stops_and_flags() {
    let model = ScoringModel::from_embedded().expect("embedded scoring model loads");
    let raw = std::fs::read_to_string(corpus_path("gates.json")).expect("gates.json exists");
    let cases: Vec<Value> = serde_json::from_str(&raw).expect("valid gates.json");
    assert!(!cases.is_empty(), "gates corpus must be non-empty");

    let mut keep_matched = 0usize;
    let mut total = 0usize;
    for case in &cases {
        let id = case["id"].as_str().unwrap_or("?");
        let expected_keep = case["labels"]["keep"].as_bool().expect("keep bool");
        let c = &case["candidate"];
        let cand = Candidate {
            stage: c["stage"].as_str().unwrap_or("experienced").to_string(),
            skills: c["skills"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default(),
            locations: c["locations"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default(),
            grad_year: c["gradYear"].as_u64().map(|y| y as u32),
            stipend_floor: c["stipendFloor"].as_f64(),
            ctc_floor: c["ctcFloor"].as_f64(),
            notice_period_days: c["noticePeriodDays"].as_u64().map(|d| d as u32),
            timezone: c["timezone"].as_str().map(String::from),
            working_languages: c["workingLanguages"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default(),
        };
        let p = &case["posting"];
        let desc = case["description"].as_str().unwrap_or("");
        let ev = evaluate_posting_with_options(
            p["title"].as_str().unwrap_or(""),
            desc,
            p["location"].as_str(),
            p["postedDate"].as_str(),
            Some(30),
            &cand,
            &model,
        );
        total += 1;
        if ev.pass == expected_keep {
            keep_matched += 1;
        } else {
            eprintln!("gate keep diff [{id}]: expected={expected_keep}, got={}", ev.pass);
        }

        // Verify explicit non-stale flags never silently turn into hard failures.
        if let Some(flags) = case["labels"]["flag"].as_array() {
            for flag in flags.iter().filter_map(Value::as_str) {
                if flag == "stale" {
                    continue;
                }
                if let Some(g) = ev.gates.iter().find(|g| g.gate == flag) {
                    assert_ne!(
                        g.verdict,
                        GateVerdict::FAIL,
                        "case [{id}]: flag '{flag}' must not hard-fail"
                    );
                }
            }
        }
    }
    let accuracy = keep_matched as f64 / total as f64;
    assert!(
        accuracy >= 0.80,
        "gates corpus keep accuracy dropped to {keep_matched}/{total} ({:.1}%)",
        accuracy * 100.0
    );
}

#[test]
fn eval_corpus_ranking_determinism_is_order_invariant() {
    let model = ScoringModel::from_embedded().expect("embedded scoring model loads");
    let raw = std::fs::read_to_string(corpus_path("ranking.json")).expect("ranking.json exists");
    let cases: Vec<Value> = serde_json::from_str(&raw).expect("valid ranking.json");
    assert!(!cases.is_empty(), "ranking corpus must be non-empty");

    let score_case = |case: &Value| -> (String, f64, bool) {
        let c = &case["candidate"];
        let cand = Candidate {
            stage: c["stage"].as_str().unwrap_or("experienced").to_string(),
            skills: c["skills"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default(),
            locations: c["locations"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default(),
            grad_year: c["gradYear"].as_u64().map(|y| y as u32),
            ..Default::default()
        };
        let p = &case["gated"]["posting"];
        let desc = case["gated"]["description"].as_str().unwrap_or("");
        let ev = evaluate_posting_with_options(
            p["title"].as_str().unwrap_or(""),
            desc,
            p["location"].as_str(),
            p["postedDate"].as_str(),
            Some(30),
            &cand,
            &model,
        );
        (
            case["id"].as_str().unwrap_or("?").to_string(),
            ev.score,
            ev.pass,
        )
    };

    let mut forward: Vec<(String, f64, bool)> = cases.iter().map(score_case).collect();
    let mut reverse: Vec<(String, f64, bool)> = cases.iter().rev().map(score_case).collect();
    forward.sort_by(|a, b| a.0.cmp(&b.0));
    reverse.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(forward, reverse, "scoring must be bit-identical regardless of input order");
}

#[test]
fn eval_corpus_documents_manifests_enforce_grounding() {
    let raw = std::fs::read_to_string(corpus_path("documents.json")).expect("documents.json exists");
    let cases: Vec<Value> = serde_json::from_str(&raw).expect("valid documents.json");
    assert!(!cases.is_empty(), "documents corpus must be non-empty");

    for case in &cases {
        let id = case["id"].as_str().unwrap_or("?");
        let m = &case["manifest"];
        assert!(
            m["documentVersion"].as_u64().unwrap_or(0) >= 1,
            "case [{id}]: manifest must have documentVersion >= 1"
        );
        assert!(
            m["claims"].is_array(),
            "case [{id}]: manifest must carry a claims array"
        );
        assert!(
            m["ungrounded"].is_array(),
            "case [{id}]: manifest must carry an ungrounded array"
        );
        assert!(
            m["pageBudget"]["pages"].as_u64().is_some(),
            "case [{id}]: manifest must declare pageBudget.pages"
        );
        assert!(
            m["ats"]["extractable"].is_boolean(),
            "case [{id}]: manifest must declare ats.extractable"
        );
    }
}
