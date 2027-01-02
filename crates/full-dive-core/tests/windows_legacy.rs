//! Contract regression adapter for the extracted deterministic parser.
//! No platform.rs, native automation, AI, speech or network is linked here.
use full_dive_core::router as legacy;
use full_dive_core::{Command, browser_contract::from_action as adapt};
use serde_json::Value;
#[test]
fn shared_corpus_against_windows() {
    let cases: Value = serde_json::from_str(include_str!("../../../protocol/v1/cases.json")).unwrap();
    let mut count = 0;
    for case in cases.as_array().unwrap() {
        if case["windows"] == false { continue; }
        let phrase = case["phrase"].as_str().unwrap();
        let actual = legacy::route(phrase).ok().and_then(adapt);
        let expected = Command::from_json(&case["expected"].to_string()).unwrap();
        assert_eq!(actual, Some(expected), "phrase: {phrase}");
        count += 1;
    }
    assert!(count >= 25);
}
#[test]
fn unsafe_or_unrecognized_is_not_executable() {
    for s in ["open file:///C:/test", "open https://user@example.com", "delete all files", "open a tab in Brave and run powershell"] {
        assert!(legacy::route(s).ok().and_then(adapt).is_none(), "{s}");
    }
}
