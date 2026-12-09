use super::*;

/// As a type writes it: `json` is what serde gave.
fn canon(json: &str) -> String {
    let raw: Box<serde_json::value::RawValue> = serde_json::from_str(json).unwrap();
    String::from_utf8(file(&raw).unwrap()).unwrap()
}

#[test]
fn one_property_per_line_with_points_inline() {
    let out = canon(r#"{"kind":"line","pos":[120.0,80.5],"points":[[0.0,0.0],[10.0,5.0]],"tags":["a","b"],"empty":[],"none":{}}"#);
    assert_eq!(
        out,
        "{\n  \"kind\": \"line\",\n  \"pos\": [120, 80.5],\n  \"points\": [\n    [0, 0],\n    [10, 5]\n  ],\n  \"tags\": [\n    \"a\",\n    \"b\"\n  ],\n  \"empty\": [],\n  \"none\": {}\n}\n"
    );
}

#[test]
fn id_and_name_lead_and_ids_are_texts() {
    let out = canon(r#"{"kind":"k","tag":"-K1","name":"N","id":17}"#);
    assert_eq!(out, "{\n  \"id\": \"0.17\",\n  \"name\": \"N\",\n  \"tag\": \"-K1\",\n  \"kind\": \"k\"\n}\n");
    let big = (3u64 << CLIENT_SHIFT) + 5;
    assert!(canon(&format!(r#"{{"id":{big}}}"#)).contains("\"id\": \"3.5\""));
    // not an id of an object: stays a number
    assert!(canon(r#"{"id":1.5,"ids":[1]}"#).contains("\"id\": 1.5"));
    assert!(canon(&format!(r#"{{"id":{}}}"#, u64::MAX)).contains(&u64::MAX.to_string()));
}

#[test]
fn whole_numbers_lose_their_point_zero() {
    assert_eq!(canon("[60.0,-3.0,0.5,1e21,-0.0]"), "[60, -3, 0.5, 1e21, -0.0]\n");
    assert_eq!(canon(r#"["60.0"]"#), "[\n  \"60.0\"\n]\n");
}

#[test]
fn plain_reverses_the_ids() {
    let json = format!(r#"{{"id":{},"list":[{{"id":0}},{{"id":12}}],"note":"\"id\": \"1.2\""}}"#, (3u64 << CLIENT_SHIFT) + 5);
    let text = canon(&json);
    assert!(text.contains("\"id\": \"3.5\"") && text.contains("\"id\": \"0.12\""));
    let back = plain(text.as_bytes());
    let value: serde_json::Value = serde_json::from_slice(&back).unwrap();
    assert_eq!(value["id"], (3u64 << CLIENT_SHIFT) + 5);
    assert_eq!(value["list"][1]["id"], 12);
    assert_eq!(value["note"], "\"id\": \"1.2\"");
    // nothing to change: the same bytes, not a copy
    assert!(matches!(plain(b"{\"id\": 4}"), Cow::Borrowed(_)));
    // a file of one line is layout 1: its texts stay texts
    let one = b"{\"id\":\"1.2\",\"list\":[{\"id\":\"0.7\"}]}\n";
    assert!(matches!(plain(one), Cow::Borrowed(_)));
    // hand written spacing in a canonical file is read too
    assert_eq!(&*plain(b"{\n\"k\" : \"id\", \"id\" :  \"0.8\"}"), b"{\n\"k\" : \"id\", \"id\" :  8}");
}

#[test]
fn a_text_id_that_looks_like_an_id_stays_a_text() {
    let out = canon(r#"{"id":"1.2"}"#);
    assert!(!out.contains("\"1.2\""), "{out}");
    let value: serde_json::Value = serde_json::from_slice(&plain(out.as_bytes())).unwrap();
    assert_eq!(value["id"], "1.2");
    // other texts are not touched
    assert_eq!(canon(r#"{"id":"H1"}"#), "{\n  \"id\": \"H1\"\n}\n");
    assert_eq!(canon(r#"{"id":"01.2"}"#), "{\n  \"id\": \"01.2\"\n}\n");
}

#[test]
fn canonical_text_is_stable_and_reads_pretty_and_compact_json() {
    let json = r#"{"id":4,"a":[{"b":[1.0,2.0]},{"c":null}],"d":"x\"y\\"}"#;
    let once = canon(json);
    assert_eq!(text(&once).unwrap(), once);
    assert!(once.ends_with("}\n") && once.is_ascii());
    assert!(text("{").is_err() && text("[1,]").is_err() && text("{} x").is_err());
}
