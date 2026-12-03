use super::*;
use crate::model::structure::{split_level, StructureBox};
use crate::model::PageKind;
use crate::sample::{demo_project, EXAMPLES};
use crate::structure::rename;
use serde_json::{json, Value};

/// A project with all six aspects, several levels, structure boxes and a parked page.
fn structured() -> Project {
    let mut prj = Project::default();
    prj.pages.clear();
    let data = [
        ("Drive", "PRD", "A1.P2", "", "CAB1", "", "U1-A3"),
        ("Free", "", "B7.2.1", "SITE.N", "FIELD", "S1", ""),
        ("Pump", "PRD.L2", "A1.P3.M", "SITE", "CAB1.L", "S1.2", "U1"),
        ("Same", "PRD", "A1.P2", "", "CAB1", "", ""),
    ];
    for (i, (desc, ass, func, inst, loc, other, prod)) in data.into_iter().enumerate() {
        let mut pg = Page::new(i as u64 + 1, &(i + 1).to_string(), desc, PageKind::Schematic);
        (pg.assignment, pg.function, pg.installation, pg.location, pg.other, pg.product) = (ass.into(), func.into(), inst.into(), loc.into(), other.into(), prod.into());
        prj.pages.push(pg);
    }
    let boxes = [
        Dt { function: "A1.P2".into(), location: "CAB1.L".into(), ..Default::default() },
        Dt { assignment: "PRD".into(), other: "S1".into(), product: "U1-A3".into(), installation: "SITE".into(), ..Default::default() },
    ];
    for (i, structure) in boxes.into_iter().enumerate() {
        prj.pages[2].structure_boxes.push(StructureBox { id: 50 + i as u64, a: crate::geom::P { x: 10.0, y: 10.0 }, b: crate::geom::P { x: 100.0, y: 80.0 }, structure, ..Default::default() });
    }
    prj.structures.define(Aspect::Function, "A1", "Conveyor");
    prj.structures.define(Aspect::Location, "CAB1", "Main cabinet");
    prj.normalize();
    prj
}

/// Every project the tests of the form run over: the demo, the examples and the one above.
fn projects() -> Vec<(String, Project)> {
    let mut all = vec![("structured".to_string(), structured()), ("demo".to_string(), demo_project())];
    all.extend(EXAMPLES.iter().map(|e| (e.key.to_string(), (e.build)())));
    all.into_iter()
        .map(|(name, mut prj)| {
            prj.normalize();
            (name, prj)
        })
        .collect()
}

/// The store form of a project as JSON.
fn stored(prj: &Project) -> Value {
    serde_json::from_str(&prj.to_json()).unwrap()
}

const KEYS: [&str; 6] = ["assignment", "function", "installation", "location", "other", "product"];

/// The structure fields of the pages and boxes of a stored project: where they are and what they hold.
fn fields(v: &Value) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for (i, pg) in v["pages"].as_array().into_iter().flatten().enumerate() {
        for key in KEYS {
            if let Some(x) = pg.get(key) {
                out.push((format!("pages[{i}].{key}"), x.clone()));
            }
        }
        for (j, b) in pg["structure_boxes"].as_array().into_iter().flatten().enumerate() {
            for key in KEYS {
                if let Some(x) = b["structure"].get(key) {
                    out.push((format!("pages[{i}].structure_boxes[{j}].{key}"), x.clone()));
                }
            }
        }
    }
    out
}

fn rows(v: &Value) -> Vec<Value> {
    v["structures"]["segments"].as_array().cloned().unwrap_or_default()
}

fn exchange(prj: &Project) -> Value {
    serde_json::to_value(prj).unwrap()
}

#[test]
fn the_store_form_names_every_identifier_by_its_row() {
    let prj = structured();
    let v = stored(&prj);
    let all = fields(&v);
    assert!(all.len() > 20);
    let by_id: std::collections::HashMap<u64, (u64, String)> = rows(&v).iter().map(|r| (r["id"].as_u64().unwrap(), (r["aspect"].as_u64().unwrap(), r["text"].as_str().unwrap().to_string()))).collect();
    for (at, x) in &all {
        match x {
            Value::String(s) => assert!(s.is_empty(), "{at}: the text {s:?} is stored"),
            Value::Object(o) => {
                assert_eq!(o.len(), 1, "{at}");
                assert!(by_id.contains_key(&o["id"].as_u64().unwrap()), "{at}: no row");
            }
            other => panic!("{at}: {other}"),
        }
    }
    // The page of the examples in the text: `A1.P2` is the row P2 below A1.
    let function = &v["pages"][0]["function"];
    assert_eq!(by_id[&function["id"].as_u64().unwrap()].1, "P2");
    // A text only the other form holds.
    assert!(!prj.to_json().contains("\"A1.P2\""));
    assert!(exchange(&prj).to_string().contains("\"function\":\"A1.P2\""));
}

#[test]
fn no_identifier_is_stored_as_text_in_the_pages_and_boxes_of_any_example() {
    for (name, prj) in projects() {
        let v = stored(&prj);
        for (at, x) in fields(&v) {
            assert!(x.is_object() || x == json!(""), "{name} {at}: {x}");
        }
        // Every row the store form names is there.
        let ids: std::collections::HashSet<u64> = rows(&v).iter().map(|r| r["id"].as_u64().unwrap()).collect();
        for (at, x) in fields(&v) {
            if let Some(id) = x.get("id") {
                assert!(ids.contains(&id.as_u64().unwrap()), "{name} {at}");
            }
        }
    }
}

#[test]
fn the_exchange_form_is_unchanged_by_every_store_round_trip() {
    for (name, prj) in projects() {
        let before = exchange(&prj);
        let (opened, conv) = crate::archive::convert(&prj.to_json()).unwrap();
        assert!(conv.steps.is_empty(), "{name}: {:?}", conv.steps);
        assert_eq!(exchange(&opened), before, "{name}: project file");
        let (joined, conv) = crate::storage::join(&crate::storage::split(&prj).unwrap()).unwrap();
        assert!(!conv.converted(), "{name}");
        assert_eq!(exchange(&joined), before, "{name}: split folder");
        let (restored, _, conv) = crate::archive::restore(&crate::archive::archive_with(&prj, &Default::default(), Vec::new())).unwrap();
        assert!(!conv.converted(), "{name}");
        assert_eq!(exchange(&restored), before, "{name}: archive");
        assert!(opened == prj && joined == prj && restored == prj, "{name}");
        // Writing it again gives the same bytes.
        assert_eq!(joined.to_json(), prj.to_json(), "{name}");
    }
}

#[test]
fn both_forms_are_read_everywhere() {
    let prj = structured();
    let exchange_text = serde_json::to_string(&prj).unwrap();
    assert_eq!(Project::from_json(&exchange_text).unwrap(), prj);
    assert_eq!(Project::from_json(&prj.to_json()).unwrap(), prj);
    // A page of the other form in the files of a split project.
    let mut files = crate::storage::split(&prj).unwrap();
    let name = format!("pages/{}.json", prj.pages[1].id);
    files.insert(name, crate::storage::line(&prj.pages[1]).unwrap());
    assert_eq!(crate::storage::join(&files).unwrap().0, prj);
}

#[test]
fn a_page_written_alone_or_inside_another_holder_keeps_its_texts() {
    let prj = structured();
    // A page, a clip and a snapshot are exchange form even when a project is written next to them.
    let page = serde_json::to_string(&prj.pages[0]).unwrap();
    assert!(page.contains("\"A1.P2\""));
    let text = prj.to_json();
    assert!(!text.contains("A1.P2"));
    assert_eq!(serde_json::from_str::<Page>(&page).unwrap(), prj.pages[0]);
    // An id outside a project read is no text a page can hold: it stays visible, not lost.
    let alone: Page = serde_json::from_str(r#"{"function": {"id": 7}, "location": "X"}"#).unwrap();
    assert_eq!((alone.function.as_str(), alone.location.as_str()), ("?7", "X"));
}

#[test]
fn renaming_each_level_of_each_aspect_changes_one_row_and_no_page_or_box() {
    let mut renamed = 0;
    for (name, prj) in projects() {
        let before = stored(&prj);
        let rows_before = rows(&before);
        for seg in &prj.structures.segments {
            let new = match split_level(seg.aspect, &seg.identifier) {
                Some((up, join, _)) => format!("{up}{join}ZQ9"),
                None => "ZQ9".to_string(),
            };
            if prj.structures.segment(seg.aspect, &new).is_some() {
                continue;
            }
            let mut next = prj.clone();
            if rename(&mut next, seg.aspect, &seg.identifier, &new).is_err() {
                continue;
            }
            next.normalize();
            let after = stored(&next);
            let rows_after = rows(&after);
            assert_eq!(rows_before.len(), rows_after.len(), "{name}: {} -> {new}", seg.identifier);
            let changed: Vec<_> = rows_before.iter().zip(&rows_after).filter(|(a, b)| a != b).collect();
            assert_eq!(changed.len(), 1, "{name}: {} -> {new}: {changed:?}", seg.identifier);
            assert_eq!(changed[0].0["id"], changed[0].1["id"]);
            assert_eq!(fields(&before), fields(&after), "{name}: {} -> {new}: a page or box changed", seg.identifier);
            // Reading it back shows the new identifier everywhere the old one was.
            let back = Project::from_json(&next.to_json()).unwrap();
            assert!(back == next, "{name}");
            renamed += 1;
        }
    }
    assert!(renamed > 50, "{renamed}");
}

#[test]
fn a_page_after_a_rename_shows_the_new_text_and_the_pages_of_the_other_levels_stay() {
    let mut prj = structured();
    rename(&mut prj, Aspect::Function, "A1", "C1").unwrap();
    let back = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(back.pages[0].function, "C1.P2");
    assert_eq!(back.pages[2].structure_boxes[0].structure.function, "C1.P2");
    assert_eq!(back.pages[1].function, "B7.2.1");
}

#[test]
fn random_identifiers_survive_every_store_form() {
    let mut rng = 0x2026u64;
    let mut next = |n: usize| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((rng >> 33) as usize) % n
    };
    let pieces = ["A", "B1", "", "x", "7", "CAB", "-", ".", "--", "..", "\"", "\\", "é", " ", "?", "?5", "{", "id", "日本"];
    for round in 0..120 {
        let mut prj = Project::default();
        prj.pages.clear();
        for i in 0..1 + next(4) {
            let mut pg = Page::new(i as u64 + 1, "1", "p", PageKind::Schematic);
            for a in Aspect::ALL {
                let mut text = String::new();
                for _ in 0..next(5) {
                    text.push_str(pieces[next(pieces.len())]);
                }
                *page_field(&mut pg, a) = text;
            }
            let mut dt = Dt::default();
            for a in Aspect::ALL {
                for _ in 0..next(3) {
                    dt.get_mut(a).push_str(pieces[next(pieces.len())]);
                }
            }
            pg.structure_boxes.push(StructureBox { id: 100 + i as u64, structure: dt, ..Default::default() });
            prj.pages.push(pg);
        }
        prj.normalize();
        let before = prj.clone();
        let back = Project::from_json(&prj.to_json()).unwrap();
        assert_eq!(back.pages, before.pages, "round {round}");
        let files = crate::storage::split(&prj).unwrap();
        assert_eq!(crate::storage::join(&files).unwrap().0.pages, before.pages, "round {round}: files");
        assert_eq!(Project::from_json(&serde_json::to_string(&prj).unwrap()).unwrap().pages, before.pages, "round {round}: exchange");
    }
}

#[test]
fn a_snapshot_and_a_baseline_keep_the_old_text_after_a_rename_a_save_and_a_reload() {
    let mut prj = structured();
    crate::revision::create(&mut prj, "A", "2026-01-01", "me", "first", false);
    assert!(!prj.revisions.is_empty() && !prj.baselines.is_empty());
    rename(&mut prj, Aspect::Function, "A1", "C1").unwrap();
    rename(&mut prj, Aspect::Location, "CAB1", "CAB9").unwrap();
    prj.normalize();
    let stored = stored(&prj);
    // The released revision and the baseline do not name rows of the project.
    let snapshot = serde_json::to_string(&stored["revisions"]).unwrap();
    assert!(snapshot.contains("\"A1.P2\"") && !snapshot.contains("C1"), "{snapshot}");
    let baseline = serde_json::to_string(&stored["baselines"]).unwrap();
    assert!(baseline.contains("\"A1.P2\"") && !baseline.contains("C1"));
    for text in [prj.to_json(), String::from_utf8(crate::storage::split(&prj).unwrap().values().flatten().copied().collect()).unwrap()] {
        assert!(!text.contains("\"id\": {") || text.contains("\"id\""));
    }
    for back in [Project::from_json(&prj.to_json()).unwrap(), crate::storage::join(&crate::storage::split(&prj).unwrap()).unwrap().0] {
        assert_eq!(back.pages[0].function, "C1.P2");
        assert_eq!(back.revisions[0].pages.0[0].function, "A1.P2");
        assert_eq!(back.revisions[0].pages.0[0].location, "CAB1");
        let old = &back.baselines[0].project.0;
        assert_eq!(old.pages[0].function, "A1.P2");
        assert_eq!(old.pages[2].structure_boxes[0].structure.function, "A1.P2");
        assert!(back == prj);
    }
    // The baseline has rows of its own: its pages are texts in the file.
    let in_baseline = &stored["baselines"][0]["project"]["pages"][0]["function"];
    assert_eq!(in_baseline, "A1.P2");
}

#[test]
fn parked_pages_are_part_of_the_project() {
    let mut prj = structured();
    crate::options::define(&mut prj, "Opt", "", "").unwrap();
    let id = prj.pages[2].id;
    prj.model_options.options[0].members.insert(id);
    crate::options::set_active(&mut prj, "Opt", false).unwrap();
    assert!(prj.pages.iter().all(|p| p.id != id), "parked");
    prj.normalize();
    let text = prj.to_json();
    assert!(!text.contains("A1.P3.M") && !text.contains("CAB1.L"), "the parked page names rows");
    let back = Project::from_json(&text).unwrap();
    assert!(back == prj);
    let parked = back.model_options.options[0].parked.iter().find_map(|p| match &p.item {
        crate::options::Item::Page(pg) => Some(pg),
        _ => None,
    });
    let pg = parked.expect("a parked page");
    assert_eq!((pg.function.as_str(), pg.structure_boxes[0].structure.location.as_str()), ("A1.P3.M", "CAB1.L"));
    rename(&mut prj, Aspect::Function, "A1", "C1").unwrap();
    assert!(Project::from_json(&prj.to_json()).unwrap() == prj);
}

#[test]
fn a_clip_and_a_macro_bind_by_text_in_another_project() {
    let source = structured();
    // The exchange form of a macro holds the texts.
    let mac = crate::macros::from_page(&source.pages[2], "Pump page");
    let lib = crate::macros::MacroLibrary { macros: vec![mac] };
    let text = lib.to_json();
    assert!(text.contains("A1.P3.M") && !text.contains("\"id\": {"), "{text}");
    let lib = crate::macros::MacroLibrary::from_json(&text).unwrap();
    // The other project has its rows under other ids and one of the identifiers already.
    let mut other = Project::default();
    other.pages[0].function = "A1".into();
    other.pages[0].location = "ELSEWHERE".into();
    other.structures.define(Aspect::Function, "A1", "Other conveyor");
    other.normalize();
    let before = other.structures.segment(Aspect::Function, "A1").unwrap().id;
    let m = lib.get("Pump page").unwrap().clone();
    let at = crate::macros::insert_page(&mut other, 0, &m, &Default::default());
    other.normalize();
    let pg = &other.pages[at];
    assert_eq!((pg.function.as_str(), pg.location.as_str()), ("A1.P3.M", "CAB1.L"));
    assert_eq!(other.structures.segment(Aspect::Function, "A1").unwrap().id, before, "bound by text to the row it has");
    let v = stored(&other);
    let ids: std::collections::HashSet<u64> = rows(&v).iter().map(|r| r["id"].as_u64().unwrap()).collect();
    for (at, x) in fields(&v) {
        if let Some(id) = x.get("id") {
            assert!(ids.contains(&id.as_u64().unwrap()), "{at}");
        }
    }
    assert!(Project::from_json(&other.to_json()).unwrap() == other);
    // A clip of boxes.
    let page = &source.pages[2];
    let clip = crate::ops::copy(page, &page.structure_boxes.iter().map(|b| b.id).collect());
    let json = serde_json::to_string(&clip).unwrap();
    assert!(json.contains("CAB1.L"), "{json}");
    let clip: crate::ops::Clip = serde_json::from_str(&json).unwrap();
    crate::ops::paste(&mut other, 0, &clip, crate::geom::P { x: 0.0, y: 0.0 });
    other.normalize();
    assert!(Project::from_json(&other.to_json()).unwrap() == other);
}

#[test]
fn rename_undo_redo_then_save_and_reload() {
    use crate::history::History;
    let mut prj = structured();
    let mut h = History::new(&prj);
    let before = prj.clone();
    rename(&mut prj, Aspect::Function, "A1", "C1").unwrap();
    prj.sync_device_ids();
    assert!(h.track(&prj, true));
    let after = prj.clone();
    h.undo(&mut prj);
    assert_eq!(Project::from_json(&prj.to_json()).unwrap().pages[0].function, "A1.P2");
    assert!(Project::from_json(&prj.to_json()).unwrap() == before);
    h.redo(&mut prj);
    let back = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(back.pages[0].function, "C1.P2");
    assert!(back == after);
    let joined = crate::storage::join(&crate::storage::split(&prj).unwrap()).unwrap().0;
    assert!(joined == after);
}

#[test]
fn a_changed_functional_assignment_and_other_aspect_are_typed_ops_that_undo() {
    use crate::engine::{ClientId, Ctx, Engine, Origin, Txn};
    let before = structured();
    for (aspect, new) in [(Aspect::Assignment, "NEWPRD.1"), (Aspect::Other, "ZZ")] {
        let mut prj = before.clone();
        let mut ctx = Ctx::new(&mut prj);
        ctx.edit(|p| {
            *page_field(&mut p.pages[0], aspect) = new.into();
            Ok(())
        })
        .unwrap();
        let ops = ctx.into_ops();
        assert!(!ops.is_empty());
        // The fields have no property of their own: the page is updated whole, which inverts.
        assert!(ops.iter().all(|o| matches!(o, crate::engine::Op::Typed(_))));
        let mut e = Engine::new(before.clone());
        e.apply(Txn::new(ClientId::default(), Origin::Cli, "x", 0, ops)).unwrap();
        assert_eq!(*e.project(), prj);
        assert_eq!(page_text(&e.project().pages[0], aspect), new);
        e.undo(ClientId::default(), 1).unwrap();
        assert_eq!(*e.project(), before);
        e.redo(ClientId::default(), 1).unwrap();
        assert_eq!(*e.project(), prj);
    }
}

#[test]
fn an_id_without_a_row_becomes_a_text_that_names_it_and_verify_reports_it() {
    let prj = structured();
    let mut v = stored(&prj);
    v["pages"][0]["function"] = json!({"id": 777_777});
    v["pages"][2]["structure_boxes"][0]["structure"]["location"] = json!({"id": 777_778});
    v["pages"][1]["location"] = json!({"id": 777_777});
    let back = Project::from_json(&v.to_string()).unwrap();
    assert_eq!(back.pages[0].function, "?777777");
    assert_eq!(back.pages[1].location, "?777777");
    assert_eq!(back.pages[2].structure_boxes[0].structure.location, "?777778");
    assert_eq!(back.pages[0].location, prj.pages[0].location, "the others stay");
    // Not lost by saving: the text gets a row and is written again.
    let again = Project::from_json(&back.to_json()).unwrap();
    assert_eq!(again.pages[0].function, "?777777");
    let an = crate::analysis::Analysis::build(&back);
    let findings = crate::verify::verify_with(&back, &an).findings;
    assert!(findings.iter().any(|f| f.message.contains("row 777777")), "{findings:?}");
    assert!(findings.iter().any(|f| f.message.contains("row 777778")));
    assert_eq!(missing_rows(&back.pages[0]), vec![777_777]);
    assert_eq!(missing_rows(&back.pages[2]), vec![777_778]);
    // A row of another aspect is no row of this one.
    let function_row = rows(&v).iter().find(|r| r["aspect"] == 2).unwrap()["id"].clone();
    v["pages"][1]["location"] = json!({ "id": function_row });
    let back = Project::from_json(&v.to_string()).unwrap();
    assert_eq!(back.pages[1].location, format!("?{function_row}"));
}

#[test]
fn no_stand_in_survives_in_any_reading_path_and_none_can_be_forged() {
    let prj = structured();
    let mark = PENDING_MARK;
    let forged = |text: &str| {
        let mut v = stored(&prj);
        v["pages"][0]["function"] = json!(text);
        v["pages"][0]["structure_boxes"] = json!([{"id": 9, "structure": {"function": text, "location": {"id": 1}}}]);
        v["baselines"] = json!([{"name": "b", "project": {"pages": [{"id": 1, "function": {"id": 5}, "location": text}]}}]);
        v["revisions"] = json!([{"name": "r", "pages": [{"id": 1, "function": {"id": 5}, "structure_boxes": [{"id": 1, "structure": {"function": {"id": 6}}}]}]}]);
        v
    };
    let nothing = |prj: &Project| {
        let text = serde_json::to_string(prj).unwrap();
        assert!(!text.contains("\\u0001"), "{text}");
    };
    for text in [format!("{mark}5"), format!("{mark}{mark}12"), mark.to_string(), format!("{mark}x")] {
        let v = forged(&text);
        // As a project file, as the files of a folder, and by the plain serde reading.
        for back in [
            Project::from_json(&v.to_string()).unwrap(),
            Project::read_json(&v.to_string()).unwrap(),
            serde_json::from_value::<Project>(v.clone()).unwrap(),
            crate::archive::convert(&v.to_string()).unwrap().0,
        ] {
            nothing(&back);
            assert!(!back.pages[0].function.contains(mark));
            assert!(back.baselines[0].project.0.pages[0].function.starts_with('?'));
            assert!(back.revisions[0].pages.0[0].function.starts_with('?'));
            assert!(back.revisions[0].pages.0[0].structure_boxes[0].structure.function.starts_with('?'));
        }
    }
    // A text with the mark that has a row is written by id and read back without it.
    let mut odd = structured();
    odd.pages[0].function = format!("{mark}5");
    odd.normalize();
    let back = Project::from_json(&odd.to_json()).unwrap();
    nothing(&back);
    assert_eq!(back.pages[0].function, "5");
}

#[test]
fn a_store_form_read_leaves_no_state_behind_for_the_next_read() {
    let prj = structured();
    let text = prj.to_json();
    assert!(Project::from_json("{ not json").is_err());
    let mut broken: Value = serde_json::from_str(&text).unwrap();
    broken["pages"][0]["function"] = json!({"id": 3});
    broken["pages"][1]["kind"] = json!("NoSuchKind");
    assert!(Project::from_json(&broken.to_string()).is_err());
    // A page read after the failed one is not a stand-in either.
    let alone: Page = serde_json::from_str(r#"{"function": {"id": 3}}"#).unwrap();
    assert_eq!(alone.function, "?3");
    assert_eq!(Project::from_json(&text).unwrap(), prj);
    // Writing: the switch is off again after a write.
    let page = serde_json::to_string(&prj.pages[0]).unwrap();
    assert!(page.contains("A1.P2"));
}

#[test]
fn saving_since_the_last_project_rewrites_a_page_whose_text_has_another_row() {
    let last = structured();
    let (all, _) = crate::storage::split_since(&last, None).unwrap();
    // The same texts, every row under another id: as after dropping the rows and creating them again.
    let mut now = last.clone();
    for s in &mut now.structures.segments {
        s.id += 5_000;
    }
    assert!(now.pages == last.pages);
    let (changed, kept) = crate::storage::split_since(&now, Some(&last)).unwrap();
    let page_file = |id: u64| format!("pages/{id}.json");
    for pg in &now.pages {
        assert!(changed.contains_key(&page_file(pg.id)), "page {} is written again", pg.id);
        assert!(!kept.covers(&page_file(pg.id)));
    }
    // What is on disk after saving is the project.
    let mut files = all.clone();
    files.extend(changed);
    for name in files.keys().cloned().collect::<Vec<_>>() {
        if kept.covers(&name) && !all.contains_key(&name) {
            files.remove(&name);
        }
    }
    let (back, _) = crate::storage::join(&files).unwrap();
    assert!(back.pages == now.pages && back.structures == now.structures);
    assert_eq!(files, crate::storage::split(&now).unwrap());
    // With the same rows nothing is written for the pages.
    let (changed, kept) = crate::storage::split_since(&last, Some(&last)).unwrap();
    assert!(changed.keys().all(|n| !n.starts_with("pages/")));
    assert!(kept.covers(&page_file(last.pages[0].id)));
    // A page that did change is written, one that did not and has the same rows is not.
    let mut edit = last.clone();
    edit.pages[1].description = "other".into();
    let (changed, _) = crate::storage::split_since(&edit, Some(&last)).unwrap();
    assert_eq!(changed.keys().filter(|n| n.starts_with("pages/")).count(), 1);
}

#[test]
fn dropping_and_recreating_a_row_saves_the_page_files_of_the_new_row() {
    use crate::store::{FolderStore, ProjectStore};
    let mut last = structured();
    let dir = std::env::temp_dir().join(format!("openecraft-structure-refs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let index = dir.join(crate::storage::INDEX);
    let mut store = FolderStore::create(&index, &last).unwrap();
    // The rows of the location CAB1 are dropped and made again: pages with equal texts, other ids.
    let old = last.structures.segment(Aspect::Location, "CAB1").unwrap().id;
    last.structures.segments.retain(|s| !(s.aspect == Aspect::Location && s.identifier.starts_with("CAB1")));
    let pages = last.pages.clone();
    last.sync_device_ids();
    assert_eq!(last.pages, pages);
    assert_ne!(last.structures.segment(Aspect::Location, "CAB1").unwrap().id, old);
    store.save(&last).unwrap();
    let opened = FolderStore::open(&index).unwrap().load().unwrap();
    assert!(!opened.conversion.converted());
    assert!(opened.project == last);
    assert_eq!(opened.project.pages[0].location, "CAB1");
    assert_eq!(opened.project.pages[2].structure_boxes[0].structure.location, "CAB1.L");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What git does with the files of two branches that come from one base: the side that changed a
/// file wins, a file both changed goes through the merge driver.
fn merge_files(base: &crate::storage::Files, ours: &crate::storage::Files, theirs: &crate::storage::Files) -> crate::storage::Files {
    let names: std::collections::BTreeSet<&String> = base.keys().chain(ours.keys()).chain(theirs.keys()).collect();
    let mut out = crate::storage::Files::new();
    for name in names {
        let (b, o, t) = (base.get(name), ours.get(name), theirs.get(name));
        let merged = if o == t {
            o.cloned()
        } else if b == o {
            t.cloned()
        } else if b == t {
            o.cloned()
        } else {
            let m = crate::storage::merge::merge_file(name, b.map_or(&[][..], |b| b), o.unwrap(), t.unwrap()).unwrap();
            assert!(m.conflicts.is_empty(), "{name}: {:?}", m.conflicts);
            Some(m.content)
        };
        out.extend(merged.map(|c| (name.clone(), c)));
    }
    out
}

#[test]
fn a_merge_keeps_the_rows_that_a_page_of_the_other_branch_names() {
    // Base: pages 1 to 4 of `structured`. Ours edits page 2 so that it no longer uses `SITE.N`,
    // `FIELD` and `S1` (the rows of them go as unused). Theirs adds a page that uses `SITE.N` and
    // another identifier, so that both branches changed the structure file.
    let mut base = structured();
    base.pages[1].other = "S1".into();
    base.normalize();
    let site_n = base.structures.segment(Aspect::Installation, "SITE.N").unwrap().clone();
    let mut ours = base.clone();
    ours.pages[1].installation = "SITE".into();
    ours.pages[1].location = "CAB1".into();
    ours.pages[1].other.clear();
    ours.normalize();
    assert!(ours.structures.segment(Aspect::Installation, "SITE.N").is_none(), "ours dropped the row");
    let mut theirs = base.clone();
    let id = theirs.new_id();
    let mut page = Page::new(id, "5", "New", PageKind::Schematic);
    page.installation = "SITE.N".into();
    page.function = "BRAND.NEW".into();
    theirs.pages.push(page);
    theirs.normalize();
    let (fb, fo, ft) = (crate::storage::split(&base).unwrap(), crate::storage::split(&ours).unwrap(), crate::storage::split(&theirs).unwrap());
    assert_ne!(fb["data/structures.json"], fo["data/structures.json"]);
    assert_ne!(fb["data/structures.json"], ft["data/structures.json"]);
    let merged = merge_files(&fb, &fo, &ft);
    let (project, _) = crate::storage::join(&merged).unwrap();
    assert_eq!(project.pages.len(), 5);
    assert!(project.pages.iter().all(|p| !Aspect::ALL.into_iter().any(|a| page_text(p, a).starts_with('?'))), "no page lost its structure");
    assert_eq!(project.pages[4].installation, "SITE.N");
    assert_eq!(project.pages[4].function, "BRAND.NEW");
    assert_eq!(project.pages[1].installation, "SITE", "the edit of ours is there");
    assert_eq!(project.structures.segment(Aspect::Installation, "SITE.N").unwrap().id, site_n.id, "the row of theirs, with its id");
    // The rows above it are there, so that the level is not read as a top level.
    assert!(project.structures.segment(Aspect::Installation, "SITE").is_some());
    // The other way round.
    let merged = merge_files(&fb, &ft, &fo);
    let (project, _) = crate::storage::join(&merged).unwrap();
    assert_eq!(project.pages[4].installation, "SITE.N");
    // The merged project verifies without an identifier that names a row it lacks.
    let an = crate::analysis::Analysis::build(&project);
    assert!(!crate::verify::verify_with(&project, &an).findings.iter().any(|f| f.message.contains("which the file lacks")));
}

#[test]
fn the_structure_file_merge_restores_rows_and_the_rows_above_them_whichever_side_dropped_them() {
    use crate::storage::merge::merge_file;
    let base_prj = structured();
    let files = crate::storage::split(&base_prj).unwrap();
    let base = files["data/structures.json"].clone();
    let rows_of = |bytes: &[u8]| -> Vec<Value> { serde_json::from_slice::<Value>(bytes).unwrap()["segments"].as_array().unwrap().clone() };
    let all = rows_of(&base);
    // Ours drops the row of `N` (below `SITE`, undefined) and `SITE`; theirs is the base (a direct call of the driver).
    let (n, site) = (all.iter().find(|r| r["text"] == "N").unwrap().clone(), all.iter().find(|r| r["text"] == "SITE").unwrap().clone());
    let mut v: Value = serde_json::from_slice(&base).unwrap();
    v["segments"].as_array_mut().unwrap().retain(|r| r["id"] != n["id"] && r["id"] != site["id"]);
    let ours = format!("{v}
").into_bytes();
    for (a, b) in [(&ours, &base), (&base, &ours)] {
        let merged = merge_file("data/structures.json", &base, a, b).unwrap();
        assert!(merged.conflicts.is_empty());
        let rows = rows_of(&merged.content);
        assert!(rows.contains(&n) && rows.contains(&site), "restored");
        assert_eq!(rows, all, "in the order of the writer");
    }
    // A defined row that one side removed comes back (undefined) with the undefined rows below it that the other side has.
    let mut v: Value = serde_json::from_slice(&base).unwrap();
    let defined = v["segments"].as_array().unwrap().iter().find(|r| r["defined"] == true && r["text"] == "CAB1").unwrap().clone();
    v["segments"].as_array_mut().unwrap().retain(|r| r["id"] != defined["id"] && r["parent"] != defined["id"]);
    let merged = merge_file("data/structures.json", &base, format!("{v}
").as_bytes(), &base).unwrap();
    // The removal of its definition stands: the row is back without it.
    let mut undefined = defined.clone();
    undefined.as_object_mut().unwrap().remove("defined");
    undefined.as_object_mut().unwrap().remove("description");
    let expected: Vec<Value> = all.iter().map(|r| if r["id"] == defined["id"] { undefined.clone() } else { r.clone() }).collect();
    assert_eq!(rows_of(&merged.content), expected);
    // A merge that changes no row gives the same file.
    let same = merge_file("data/structures.json", &base, &base, &base).unwrap();
    assert_eq!(same.content, base);
}

#[test]
fn the_page_files_of_a_merge_that_lost_a_row_read_with_the_row_named_in_the_text() {
    // The merge driver works file by file: a row that both sides dropped or one side lost by
    // another way is what `?<id>` and verify are for.
    let prj = structured();
    let mut files = crate::storage::split(&prj).unwrap();
    let mut v: Value = serde_json::from_slice(&files["data/structures.json"]).unwrap();
    let list = v["segments"].as_array_mut().unwrap();
    let location = list.iter().position(|r| r["aspect"] == 4 && r["text"] == "CAB1").unwrap();
    let gone = list.remove(location);
    files.insert("data/structures.json".into(), format!("{v}\n").into_bytes());
    let (back, _) = crate::storage::join(&files).unwrap();
    let id = gone["id"].as_u64().unwrap();
    assert_eq!(back.pages[0].location, format!("?{id}"));
    assert_eq!(back.pages[3].location, format!("?{id}"), "the pages that used the row stay together");
    assert_eq!(back.pages[0].function, "A1.P2");
}

#[test]
fn the_conversion_of_older_files_reports_the_identifiers_it_moved() {
    let (prj, conv) = crate::archive::convert(include_str!("../../archive/fixtures/format5.oec")).unwrap();
    assert_eq!(conv.from, 5);
    assert_eq!(conv.steps, vec!["23 structure identifiers of pages and structure boxes saved as row ids".to_string()]);
    assert_eq!(prj.format, crate::model::FORMAT);
    // The texts after the upgrade are those before: the file read as the old exchange form says the same.
    let old: Value = serde_json::from_str(include_str!("../../archive/fixtures/format5.oec")).unwrap();
    let now = exchange(&prj);
    for (i, pg) in old["pages"].as_array().unwrap().iter().enumerate() {
        for key in KEYS {
            assert_eq!(pg.get(key).unwrap_or(&json!("")), now["pages"][i].get(key).unwrap_or(&json!("")), "page {i} {key}");
        }
        for (j, b) in pg["structure_boxes"].as_array().into_iter().flatten().enumerate() {
            assert_eq!(b["structure"], now["pages"][i]["structure_boxes"][j]["structure"]);
        }
    }
    assert!(!prj.to_json().contains("A1.P2"));
}

#[test]
fn every_older_file_keeps_the_texts_of_its_pages_and_boxes_after_the_upgrade() {
    let files = [
        include_str!("../../archive/fixtures/format0.oec"),
        include_str!("../../archive/fixtures/format1.oec"),
        include_str!("../../archive/fixtures/format2.oec"),
        include_str!("../../archive/fixtures/format3.oec"),
        include_str!("../../archive/fixtures/format4.oec"),
        include_str!("../../archive/fixtures/format5.oec"),
    ];
    for (from, text) in files.into_iter().enumerate() {
        let old: Value = serde_json::from_str(text).unwrap();
        let (prj, conv) = crate::archive::convert(text).unwrap();
        assert_eq!(conv.from as usize, from);
        let now = exchange(&prj);
        for (i, pg) in old["pages"].as_array().into_iter().flatten().enumerate() {
            for key in KEYS {
                assert_eq!(pg.get(key).unwrap_or(&json!("")), now["pages"][i].get(key).unwrap_or(&json!("")), "format {from} page {i} {key}");
            }
        }
        // And saved and read again.
        let again = Project::from_json(&prj.to_json()).unwrap();
        assert!(again == prj, "format {from}");
    }
}

#[test]
fn the_first_save_of_a_folder_of_the_older_format_writes_its_page_files_as_rows() {
    use crate::store::{FolderStore, ProjectStore};
    let prj = structured();
    let dir = std::env::temp_dir().join(format!("openecraft-structure-refs-old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let index = dir.join(crate::storage::INDEX);
    std::fs::create_dir_all(&dir).unwrap();
    drop(FolderStore::create(&index, &prj).unwrap());
    // The folder as format 5 wrote it: the pages with their texts, the index of that format.
    for pg in &prj.pages {
        std::fs::write(dir.join(format!("pages/{}.json", pg.id)), crate::storage::line(pg).unwrap()).unwrap();
    }
    let mut v: Value = serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    v["project"]["format"] = json!(5);
    std::fs::write(&index, crate::storage::line(&v).unwrap()).unwrap();
    let mut store = FolderStore::open(&index).unwrap();
    let loaded = store.load().unwrap();
    assert!(loaded.conversion.converted() && loaded.conversion.from == 5);
    assert_eq!(loaded.project.pages, prj.pages);
    store.save(&loaded.project).unwrap();
    for pg in &prj.pages {
        let text = String::from_utf8(store.read_file(&format!("pages/{}.json", pg.id)).unwrap().unwrap()).unwrap();
        assert!(!text.contains("\"A1.P2\"") && !text.contains("\"CAB1\""), "page {}: {text}", pg.id);
    }
    let reopened = FolderStore::open(&index).unwrap().load().unwrap();
    assert!(!reopened.conversion.converted());
    assert_eq!(reopened.project.pages, prj.pages);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn writing_into_a_project_file_of_the_store_form_keeps_the_structure_of_its_pages() {
    let target = structured();
    let src = demo_project();
    let an = crate::analysis::Analysis::build(&src);
    let (text, _) = crate::report_blocks::output_to_file(&src, &an, &[0], &target.to_json()).unwrap();
    assert!(!text.contains("A1.P2"), "still the store form");
    let back = Project::read_json(&text).unwrap();
    assert_eq!(back.pages[0].function, "A1.P2");
    assert_eq!(back.pages[2].structure_boxes[0].structure.location, "CAB1.L");
    assert!(back.pages.iter().all(|p| !p.function.starts_with('?')));
}

#[test]
fn rows_that_loading_joined_away_are_not_named_by_unchanged_pages() {
    use crate::store::{Changeset, FolderStore, ProjectStore};
    let prj = structured();
    let base = crate::storage::split(&prj).unwrap();
    // Two branches give different pages the same new identifier: two rows, two ids.
    let (mut a, mut b) = (prj.clone(), prj.clone());
    a.id_floor.0 = 5000;
    a.pages[0].function = "NEW".into();
    a.normalize();
    b.id_floor.0 = 9000;
    b.pages[3].function = "NEW".into();
    b.normalize();
    let files = merge_files(&base, &crate::storage::split(&a).unwrap(), &crate::storage::split(&b).unwrap());
    for via_save in [false, true] {
        let dir = std::env::temp_dir().join(format!("oec-dup-rows-{}-{via_save}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let index = dir.join(crate::storage::INDEX);
        for (n, c) in &files {
            let p = dir.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, c).unwrap();
        }
        let mut store = FolderStore::open(&index).unwrap();
        let loaded = store.load().unwrap().project;
        assert_eq!((loaded.pages[0].function.as_str(), loaded.pages[3].function.as_str()), ("NEW", "NEW"));
        let mut edited = loaded.clone();
        edited.pages[1].function = "OTHER".into();
        edited.normalize();
        if via_save {
            store.save(&edited).unwrap();
        } else {
            let stale = store.pages_stale(&loaded).unwrap();
            assert!(stale, "the files hold two rows the project has one of");
            store.commit(&Changeset::between_as(Some(&loaded), &edited, stale).unwrap()).unwrap();
        }
        let back = FolderStore::open(&index).unwrap().load().unwrap().project;
        assert_eq!((back.pages[0].function.as_str(), back.pages[3].function.as_str()), ("NEW", "NEW"), "via_save {via_save}");
        assert_eq!(back.pages[1].function, "OTHER");
        // The files are right now: the next commit has nothing to put right.
        assert!(!FolderStore::open(&index).unwrap().pages_stale(&back).unwrap());
    }
}

#[test]
fn a_defined_row_one_branch_removed_comes_back_undefined_when_the_other_names_it() {
    let mut prj = structured();
    prj.structures.define(Aspect::Function, "SPARE", "Spare");
    prj.normalize();
    let mut ours = prj.clone();
    ours.structures.segments.retain(|s| s.identifier != "SPARE");
    ours.normalize();
    let mut theirs = prj.clone();
    theirs.id_floor.0 = 9000;
    theirs.pages[0].function = "SPARE".into();
    theirs.pages[0].location = "BRANDNEW".into();
    theirs.normalize();
    let split = |p: &Project| crate::storage::split(p).unwrap();
    let files = merge_files(&split(&prj), &split(&ours), &split(&theirs));
    let (back, _) = crate::storage::join(&files).unwrap();
    assert_eq!((back.pages[0].function.as_str(), back.pages[0].location.as_str()), ("SPARE", "BRANDNEW"));
    // The removal of the definition stands.
    assert!(!back.structures.segment(Aspect::Function, "SPARE").unwrap().defined);
    // A row nothing names is dropped by the next sync.
    let mut unused_theirs = prj.clone();
    unused_theirs.pages[0].location = "BRANDNEW".into();
    unused_theirs.normalize();
    let files = merge_files(&split(&prj), &split(&ours), &split(&unused_theirs));
    let (mut back, _) = crate::storage::join(&files).unwrap();
    back.normalize();
    assert!(back.structures.segment(Aspect::Function, "SPARE").is_none());
}

#[test]
fn a_rename_by_another_program_is_not_undone_when_it_is_taken_over() {
    let prj = structured();
    let mut other = prj.clone();
    rename(&mut other, Aspect::Location, "FIELD", "YARD").unwrap();
    other.normalize();
    let (old, new) = (crate::storage::split(&prj).unwrap(), crate::storage::split(&other).unwrap());
    let names: std::collections::BTreeSet<String> = new.iter().filter(|(n, c)| old.get(*n) != Some(c)).map(|(n, _)| n.clone()).collect();
    assert!(names.contains("data/structures.json") && !names.iter().any(|n| n.starts_with("pages/")), "only the rows changed: {names:?}");
    let mut merged = crate::storage::take_over(&prj, &other, &names);
    merged.normalize();
    assert_eq!(merged.pages[1].location, "YARD");
    assert_eq!(merged.structures.segments, other.structures.segments, "no second row for the old text");
    // Parked pages and boxes follow too.
    let mut with_parked = prj.clone();
    crate::options::define(&mut with_parked, "Opt", "", "").unwrap();
    with_parked.model_options.options[0].members.insert(with_parked.pages[2].id);
    crate::options::set_active(&mut with_parked, "Opt", false).unwrap();
    with_parked.normalize();
    let mut other = with_parked.clone();
    rename(&mut other, Aspect::Location, "CAB1", "CAB9").unwrap();
    other.normalize();
    let merged = crate::storage::take_over(&with_parked, &other, &std::iter::once("data/structures.json".to_string()).collect());
    assert_eq!(merged.pages[0].location, "CAB9");
    let parked = merged.model_options.options[0].parked.iter().find_map(|p| match &p.item {
        crate::options::Item::Page(pg) => Some(pg),
        _ => None,
    });
    assert_eq!(parked.unwrap().structure_boxes[0].structure.location, "CAB9.L");
}

#[test]
fn a_format_5_folder_gets_its_pages_in_the_new_form_by_the_first_operation_commit() {
    use crate::store::{Changeset, FolderStore, ProjectStore};
    let prj = structured();
    let dir = std::env::temp_dir().join(format!("oec-f5-commit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let index = dir.join(crate::storage::INDEX);
    drop(FolderStore::create(&index, &prj).unwrap());
    // The folder as format 5 wrote it: texts in the page files.
    for pg in &prj.pages {
        std::fs::write(dir.join(format!("pages/{}.json", pg.id)), crate::storage::line(pg).unwrap()).unwrap();
    }
    let mut v: Value = serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    v["project"]["format"] = json!(5);
    std::fs::write(&index, crate::storage::line(&v).unwrap()).unwrap();
    let mut store = FolderStore::open(&index).unwrap();
    let base = store.load().unwrap().project;
    assert!(store.pages_stale(&base).unwrap());
    let mut edited = base.clone();
    edited.pages[1].description = "x".into();
    store.commit(&Changeset::between_as(Some(&base), &edited, true).unwrap()).unwrap();
    for pg in &prj.pages {
        let text = String::from_utf8(store.read_file(&format!("pages/{}.json", pg.id)).unwrap().unwrap()).unwrap();
        assert!(!text.contains("\"A1.P2\"") && !text.contains("\"CAB1\"") && !text.contains("\"FIELD\""), "page {}: {text}", pg.id);
    }
    assert!(!store.pages_stale(&edited).unwrap(), "format 6 now, rows as the files have them");
    assert_eq!(store.load().unwrap().project.pages[0].function, "A1.P2");
}

#[test]
fn verify_reports_a_lost_row_of_a_parked_page() {
    let mut prj = structured();
    crate::options::define(&mut prj, "Opt", "", "").unwrap();
    prj.model_options.options[0].members.insert(prj.pages[2].id);
    crate::options::set_active(&mut prj, "Opt", false).unwrap();
    prj.normalize();
    let mut text: Value = serde_json::from_str(&prj.to_json()).unwrap();
    let rows = text["structures"]["segments"].as_array_mut().unwrap();
    let at = rows.iter().position(|r| r["aspect"] == 4 && r["text"] == "L").unwrap();
    let gone = rows.remove(at)["id"].as_u64().unwrap();
    let back = Project::read_json(&text.to_string()).unwrap();
    let an = crate::analysis::Analysis::build(&back);
    let found = crate::verify::verify_with(&back, &an).findings.iter().filter(|f| f.message.contains(&format!("names row {gone}"))).count();
    // Only the parked page names the level L of CAB1.L.
    assert_eq!(found, 1);
}
