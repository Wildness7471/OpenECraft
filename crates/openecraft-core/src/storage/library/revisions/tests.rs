use super::*;

fn entry(hash: &str, previous: Option<&str>, changed: u64) -> Entry {
    Entry { standard: "general".into(), kind: "macro".into(), key: "Row".into(), hash: hash.into(), previous: previous.map(String::from), changed, author: None, front_end: None, removed: false }
}

fn refs(log: &[Entry]) -> Vec<&Entry> {
    log.iter().collect()
}

#[test]
fn the_hash_is_of_the_content_and_not_of_the_id() {
    let file = |id: &str, text: &str| format!("{{\n  \"format\": 1,\n  \"id\": \"{id}\",\n  \"kind\": \"macro\",\n  \"standard\": \"general\",\n  \"key\": \"Row\",\n  \"name\": \"Row\",\n  \"item\": {{\"description\": \"{text}\"}}\n}}\n").into_bytes();
    let path = "library/general/macro/Row.json";
    let a = identify(path, &file("1", "x")).unwrap();
    assert_eq!((a.0.as_str(), a.1.as_str(), a.2.as_str()), ("general", "macro", "Row"));
    assert_eq!(a.3, identify(path, &file("2", "x")).unwrap().3);
    assert_ne!(a.3, identify(path, &file("1", "y")).unwrap().3);
    assert!(identify("library/general/macro.order.json", b"[]").is_none() && identify("pages/1.json", &file("1", "x")).is_none());
}

#[test]
fn changes_name_the_item_the_hash_and_the_hash_it_was_made_from() {
    let file = |text: &str| format!("{{\"format\": 1, \"id\": \"1\", \"kind\": \"macro\", \"standard\": \"general\", \"key\": \"Row\", \"name\": \"Row\", \"item\": {{\"d\": \"{text}\"}}}}").into_bytes();
    let path = "library/general/macro/Row.json".to_string();
    let new: Files = [(path.clone(), file("b"))].into();
    let first = changes(&new, &|_| None, 10, None, None);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].previous, None);
    let old = file("a");
    let second = changes(&new, &|_| Some(old.clone()), 20, Some("me".into()), Some("cli".into()));
    assert_eq!(second[0].previous, identify(&path, &old).map(|i| i.3));
    assert_eq!((second[0].author.as_deref(), second[0].front_end.as_deref()), (Some("me"), Some("cli")));
    assert!(changes(&new, &|_| Some(file("b")), 30, None, None).is_empty());
    assert_eq!(read(&[("history/library/2026-01-01.jsonl".to_string(), lines(&second).into_bytes())].into()), second);
}

#[test]
fn history_files_are_named_by_the_utc_day() {
    assert_eq!(day_path(0), "history/library/1970-01-01.jsonl");
    assert_eq!(day_path(1_781_481_600), "history/library/2026-06-15.jsonl");
    assert_eq!(day_path(1_709_251_199), "history/library/2024-02-29.jsonl");
}

#[test]
fn an_older_copy_is_recognised_by_the_revisions_and_by_the_date() {
    let log = [entry("a", None, 1), entry("b", Some("a"), 2)];
    let old = [entry("a", None, 1)];
    assert_eq!(compare("b", &refs(&log), "b", &refs(&log)), Order::Same);
    assert_eq!(compare("b", &refs(&log), "a", &refs(&old)), Order::Older);
    assert_eq!(compare("a", &refs(&old), "b", &refs(&log)), Order::Newer);
    assert!(Order::Newer.takes() && !Order::Older.takes());
    // Both changed: the date decides.
    let other = [entry("a", None, 1), entry("c", Some("a"), 5)];
    assert_eq!(compare("b", &refs(&log), "c", &refs(&other)), Order::DivergedNewer);
    assert_eq!(compare("c", &refs(&other), "b", &refs(&log)), Order::DivergedOlder);
    // An item from outside has no history.
    assert_eq!(compare("b", &refs(&log), "z", &[]), Order::Unknown);
    assert!(!Order::Unknown.takes() && !Order::DivergedOlder.takes());
}

#[test]
fn the_revisions_of_one_key_are_kept_apart_by_standard() {
    let acme = Entry { standard: "acme".into(), ..entry("x", None, 3) };
    let log = [entry("a", None, 1), acme.clone()];
    assert_eq!(of(&log, "acme", "macro", "Row"), vec![&acme]);
    assert_eq!(of(&log, "general", "macro", "Row").len(), 1);
    assert!(of(&log, "nfpa", "macro", "Row").is_empty());
    // An entry written before standards has no standard and is General's.
    let old: Entry = serde_json::from_str(r#"{"kind":"macro","key":"Row","hash":"a","changed":1}"#).unwrap();
    assert_eq!(old.standard, "general");
    assert!(!lines(&[old]).contains("standard"));
}
