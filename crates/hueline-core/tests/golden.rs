//! Replays every `convert`, `prepare`, `apply_regex` and `produce_headers` case of
//! docs/spec/golden.jsonl against the core (sequence and `style.*` cases need the Python layer
//! and are replayed by tests/test_golden.py).

mod common;

use serde_json::Value;

#[test]
fn golden_cases_replay() {
    let cases = common::spec_lines("golden.jsonl");
    let (mut ran, mut failures) = (0, Vec::new());
    for case in &cases {
        let Some(got) = common::run(case) else {
            continue;
        };
        ran += 1;
        let want = match case.get("error") {
            Some(e) => Err((
                e["type"].as_str().unwrap().to_string(),
                e["message"].as_str().unwrap().to_string(),
            )),
            None => Ok(case["output"].clone()),
        };
        if got != want {
            failures.push(format!(
                "{}:\n  want {:?}\n  got  {:?}",
                case["id"], want, got
            ));
        }
    }
    let shown: Vec<&String> = failures.iter().take(15).collect();
    assert!(
        failures.is_empty(),
        "{} of {ran} golden cases differ:\n{shown:#?}",
        failures.len()
    );
    assert!(ran >= 1140, "only {ran} cases ran");
    let _ = Value::Null;
}
