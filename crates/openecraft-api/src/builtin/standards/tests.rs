use super::*;
use crate::builtin::testing::*;

#[test]
fn the_list_is_read_and_set_and_pins_are_made_and_taken_away() {
    let mut s = demo_session();
    let shown = run(&mut s, "list_standards", json!({})).unwrap();
    assert_eq!(shown["standards"], json!(["general"]));
    let shown = run(&mut s, "set_standards", json!({ "standards": "ACME, nfpa,general" })).unwrap();
    assert_eq!(shown["standards"], json!(["acme", "nfpa", "general"]));
    let shown = run(&mut s, "set_standards", json!({ "standards": "nfpa", "kind": "plot_frame" })).unwrap();
    assert_eq!(shown["kinds"], json!({ "plot_frame": ["nfpa", "general"] }));
    assert!(run(&mut s, "set_standards", json!({ "standards": "x", "kind": "nothing" })).is_err());
    assert!(run(&mut s, "set_standards", json!({ "standards": "a/b" })).is_err());
    let shown = run(&mut s, "pin_standard", json!({ "id": 5, "standard": "nfpa" })).unwrap();
    assert_eq!(shown["pins"], json!({ "5": "nfpa" }));
    assert!(run(&mut s, "unpin_standard", json!({ "id": 6 })).is_err());
    let shown = run(&mut s, "unpin_standard", json!({ "id": 5 })).unwrap();
    assert_eq!(shown["pins"], json!({}));
    let shown = run(&mut s, "set_standards", json!({ "standards": "", "kind": "plot_frame" })).unwrap();
    assert_eq!(shown["kinds"], json!({}));
    let shown = run(&mut s, "set_standards", json!({ "standards": "" })).unwrap();
    assert_eq!(shown["standards"], json!(["general"]));
    assert!(s.project().unwrap().standards.is_empty());
}
