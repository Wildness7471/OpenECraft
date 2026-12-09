use super::*;
use crate::testing::*;
use serde_json::json;
use std::process::Command;

/// A project folder of the pump station example.
fn project_folder(name: &str) -> PathBuf {
    let dir = temp_dir(name);
    let mut s = session();
    run(&mut s, "new_project", json!({ "example": "pump_station", "path": dir.join("pump.oecproj").display().to_string() })).unwrap();
    // The client file comes from the settings folder of the computer, which a test has not.
    std::fs::create_dir_all(dir.join("data/clients")).unwrap();
    std::fs::write(dir.join("data/clients/0.json"), "{
  \"computer\": \"0a95c9cc4d2ee5142e66798c1acc3021\"
}
").unwrap();
    dir
}

fn call(tool: &str, args: serde_json::Value) -> Result<String, String> {
    run(&mut session(), tool, args).map(|v| v.as_str().unwrap_or_default().to_string())
}

fn first_page(dir: &Path) -> PathBuf {
    let mut pages: Vec<_> = std::fs::read_dir(dir.join("pages")).unwrap().map(|e| e.unwrap().path()).collect();
    pages.sort();
    pages.remove(0)
}

#[test]
fn fmt_canonicalises_a_hand_edited_file_and_is_idempotent() {
    let dir = project_folder("files-fmt");
    let page = first_page(&dir);
    let canonical = std::fs::read_to_string(&page).unwrap();
    // An id as a number, a number as a float, a space too many.
    let edited = canonical.replacen("\"id\": \"0.", "\"id\" :  \"0.", 1).replacen("\"section\": 5", "\"section\": 5.0", 1);
    assert_ne!(edited, canonical);
    std::fs::write(&page, edited).unwrap();
    let path = dir.display().to_string();
    assert!(call("fmt", json!({ "path": path, "dry_run": true })).unwrap_err().contains("is not canonical"));
    let done = call("fmt", json!({ "path": path })).unwrap();
    assert_eq!(done.lines().count(), 1, "{done}");
    assert_eq!(std::fs::read_to_string(&page).unwrap().replace("\r\n", "\n"), canonical.replace("\r\n", "\n"));
    assert_eq!(call("fmt", json!({ "path": path })).unwrap(), "All files are canonical");
    assert!(call("check_files", json!({ "path": path })).is_ok());
    // A file that is no JSON is left alone and named.
    std::fs::write(&page, "{ \"id\": ").unwrap();
    let err = call("fmt", json!({ "files": page.display().to_string() })).unwrap_err();
    assert!(err.contains("pages"), "{err}");
    assert_eq!(std::fs::read_to_string(&page).unwrap(), "{ \"id\": ");
}

#[test]
fn check_files_reports_file_and_line() {
    let dir = project_folder("files-check");
    let path = dir.display().to_string();
    let ok = call("check_files", json!({ "path": path })).unwrap();
    assert!(ok.contains("no problems"), "{ok}");
    let page = first_page(&dir);
    let text = std::fs::read_to_string(&page).unwrap();
    std::fs::write(&page, text.replacen("\"kind\"", "\"kind\" 1,\n\"x\"", 1)).unwrap();
    let err = call("check_files", json!({ "path": path })).unwrap_err();
    assert!(err.starts_with("pages/") && err.contains(".json:"), "{err}");
}

#[test]
fn show_file_and_find_device() {
    let dir = project_folder("files-show");
    let path = dir.display().to_string();
    let page = first_page(&dir);
    let shown = call("show_file", json!({ "file": page.display().to_string() })).unwrap();
    assert!(shown.contains("  // 0.") && !shown.contains("= ?"), "{shown}");
    let relative = call("show_file", json!({ "path": path, "file": "data/clients/0.json" })).unwrap();
    assert!(relative.contains("computer"));
    let found = call("find_device", json!({ "path": path, "tag": "=P2+CAB1-F1" })).unwrap();
    assert!(found.contains("data/devices/") && found.contains("pages/") && found.contains("\"tag\": \"=P2+CAB1-F1\""), "{found}");
    assert!(call("find_device", json!({ "path": path, "tag": "=NOPE-X1" })).is_err());
}

#[test]
fn check_files_staged_refuses_a_broken_staged_file() {
    let dir = project_folder("files-staged");
    let git = |args: &[&str]| assert!(Command::new("git").arg("-C").arg(&dir).args(args).status().unwrap().success(), "{args:?}");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    let path = dir.display().to_string();
    assert!(call("check_files", json!({ "path": path, "staged": true })).unwrap().contains("staged files checked"));
    // Broken in the index: refused, also when the working copy is fixed and not staged.
    let page = first_page(&dir);
    let good = std::fs::read_to_string(&page).unwrap();
    std::fs::write(&page, good.replacen("\"kind\"", "\"kind\" 1,\n\"x\"", 1)).unwrap();
    git(&["add", "-A"]);
    std::fs::write(&page, &good).unwrap();
    let err = call("check_files", json!({ "path": path, "staged": true })).unwrap_err();
    assert!(err.starts_with("pages/"), "{err}");
    // A broken file that is not staged does not stop the commit.
    git(&["add", "-A"]);
    std::fs::write(&page, "{").unwrap();
    assert!(call("check_files", json!({ "path": path, "staged": true })).is_ok());
    assert!(call("check_files", json!({ "path": path })).is_err());
}

#[test]
fn fmt_leaves_the_client_file_as_the_working_copy_writes_it() {
    let dir = project_folder("files-fmt-client");
    let client = dir.join("data/clients/0.json");
    std::fs::write(&client, "{\"computer\":\"0a95c9cc4d2ee5142e66798c1acc3021\"}").unwrap();
    let path = dir.display().to_string();
    assert_eq!(call("fmt", json!({ "path": path, "dry_run": true })).unwrap(), "All files are canonical");
    call("fmt", json!({ "path": path })).unwrap();
    assert_eq!(std::fs::read_to_string(&client).unwrap(), "{\"computer\":\"0a95c9cc4d2ee5142e66798c1acc3021\"}");
    assert!(call("check_files", json!({ "path": path })).is_ok());
}

#[test]
fn fmt_files_are_relative_to_the_project_folder() {
    let dir = project_folder("files-fmt-relative");
    let page = first_page(&dir);
    let text = std::fs::read_to_string(&page).unwrap();
    std::fs::write(&page, text.replacen("\"section\": 5", "\"section\": 5.0", 1)).unwrap();
    let name = format!("pages/{}", page.file_name().unwrap().to_string_lossy());
    let done = call("fmt", json!({ "path": dir.display().to_string(), "files": name })).unwrap();
    assert!(done.contains(&name), "{done}");
}

#[test]
fn check_files_staged_sees_the_commit_not_the_working_copy() {
    let dir = project_folder("files-staged-deletion");
    let git = |args: &[&str]| assert!(Command::new("git").arg("-C").arg(&dir).args(args).status().unwrap().success(), "{args:?}");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    let path = dir.display().to_string();
    // A staged deletion of the client file breaks the unchanged files that use its number.
    git(&["rm", "-q", "--cached", "data/clients/0.json"]);
    let err = call("check_files", json!({ "path": path, "staged": true })).unwrap_err();
    assert!(err.contains("has no client file"), "{err}");
    // The file is still in the working copy, which is not what the commit holds; staged again it is.
    git(&["add", "data/clients/0.json"]);
    assert!(call("check_files", json!({ "path": path, "staged": true })).is_ok());
}
