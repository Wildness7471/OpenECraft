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
    let id = s.project().unwrap().pages.iter().flat_map(|p| p.symbols.iter()).map(|x| x.id).next().unwrap();
    assert!(run(&mut s, "pin_standard", json!({ "id": 999_999_999, "standard": "nfpa" })).is_err(), "no such object");
    let shown = run(&mut s, "pin_standard", json!({ "id": id, "standard": "nfpa" })).unwrap();
    assert_eq!(shown["pins"], json!({ id.to_string(): "nfpa" }));
    assert!(run(&mut s, "unpin_standard", json!({ "id": 6 })).is_err());
    let shown = run(&mut s, "unpin_standard", json!({ "id": id })).unwrap();
    assert_eq!(shown["pins"], json!({}));
    let shown = run(&mut s, "set_standards", json!({ "standards": "", "kind": "plot_frame" })).unwrap();
    assert_eq!(shown["kinds"], json!({}));
    let shown = run(&mut s, "set_standards", json!({ "standards": "" })).unwrap();
    assert_eq!(shown["standards"], json!(["general"]));
    assert!(s.project().unwrap().standards.is_empty());
}
