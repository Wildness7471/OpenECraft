use super::*;
use crate::testing::*;
use openecraft_core::panel::PanelMacro;
use openecraft_core::store::ProjectFolder;

fn folder(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-cli-library-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut prj = openecraft_core::sample::demo_project();
    prj.layout.macros.push(PanelMacro { name: "Row".into(), description: text.into(), ..Default::default() });
    let dir = dir.join("plant");
    ProjectFolder::create(&dir, &prj).unwrap();
    dir
}

fn manifest(dir: &std::path::Path) -> String {
    std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| layout::is_manifest(p)).unwrap().to_string_lossy().into_owned()
}

fn row(s: &mut Session) -> Value {
    let r = run(s, "library_item_revisions", json!({})).unwrap();
    r["items"].as_array().unwrap().iter().find(|i| i["kind"] == "macro" && i["key"] == "Row").unwrap().clone()
}

#[test]
fn items_show_their_hash_and_revisions_and_a_sync_keeps_the_newer_one() {
    let (mine, theirs) = (folder("mine", "a"), folder("theirs", "a"));
    let mut s = session();
    run(&mut s, "open_project", json!({ "path": manifest(&mine) })).unwrap();
    let before = row(&mut s);
    assert!(before["hash"].as_str().is_some_and(|h| h.len() == 64) && before["revisions"].as_array().unwrap().len() == 1);
    // The copy of the other folder is older than a change made here.
    let folder = ProjectFolder::open(std::path::Path::new(&manifest(&mine))).unwrap();
    let mut prj = folder.load().unwrap().project;
    prj.layout.macros[0].description = "b".into();
    folder.save(&prj).unwrap();
    let r = run(&mut s, "library_sync", json!({ "path": theirs.to_string_lossy() })).unwrap();
    assert_eq!(r["skipped"][0]["reason"], "older revision");
    assert_eq!(row(&mut s)["revisions"].as_array().unwrap().len(), 2);
}
