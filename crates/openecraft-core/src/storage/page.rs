//! The files of a page: `pages/<id>.json` holds what a check, a report, a connection
//! or a cross reference reads (engineering), `pages/<id>.graphics.json` what is only
//! drawn (graphics), and only when the page has any. [`files`] splits a page into
//! them, [`join`] reads both back. The fields of each side are listed in
//! `docs/architecture/storage.md`.

use super::{parse, raw, records, unwritable, Fields, Files, Raw, EMBEDDED, FILE_REF, PAGES};
use crate::document::base64_encode;
use crate::model::document::with_reader;
use openecraft_parts::Shared;
use crate::model::{Drawn, Page};
use openecraft_i18n::tr_fmt;
use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const GRAPHICS_END: &str = ".graphics.json";

/// The fields of a page that nothing in the analysis reads. `texts` belongs to them only
/// while no text of the page is a path function text (`text::path_function`): a page
/// with one keeps all its texts in the engineering file, so that their order survives.
pub(super) const GRAPHICS: [&str; 5] = ["texts", "shapes", "dimensions", "images", "document"];

/// The path of the graphics file of the page file `path`.
pub(super) fn graphics_of(path: &str) -> String {
    format!("{}{GRAPHICS_END}", path.strip_suffix(".json").unwrap_or(path))
}

/// The graphics file of the page `id` in a project folder.
pub fn graphics_path(id: u64) -> String {
    graphics_of(&format!("{PAGES}/{id}.json"))
}

/// The drawn content of the graphics file `bytes`; `read` gives an embedded file (the document
/// of a document page, a picture) by its name in `documents/`.
pub fn drawn(bytes: &[u8], read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Drawn, String> {
    let text = String::from_utf8_lossy(&super::canonical::plain(bytes)).into_owned();
    let named = format!("\"{FILE_REF}{EMBEDDED}");
    let mut embedded: BTreeMap<String, Shared<String>> = BTreeMap::new();
    for (at, _) in text.match_indices(&named) {
        let path = text[at + 1 + FILE_REF.len()..].split('"').next().unwrap_or_default();
        let named = path.strip_prefix(EMBEDDED).filter(|name| !name.contains(['/', '\\']));
        if let Some(content) = named.filter(|_| !embedded.contains_key(path)).and_then(read) {
            embedded.insert(path.to_string(), base64_encode(&content).into());
        }
    }
    let missing = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
    let noted = missing.clone();
    let reader = move |stored: &str| {
        let path = stored.strip_prefix(FILE_REF)?;
        let data = embedded.get(path).cloned();
        if data.is_none() {
            noted.borrow_mut().get_or_insert_with(|| path.to_string());
        }
        data
    };
    let drawn = with_reader(Box::new(reader), || serde_json::from_str::<Drawn>(&text));
    let missing = missing.borrow_mut().take();
    match (drawn, missing) {
        (_, Some(path)) => Err(super::missing_file(&path)),
        (Ok(drawn), None) => Ok(drawn),
        (Err(e), None) => Err(tr_fmt!("Not a valid project file: {}", e)),
    }
}

/// The fields of a page in the order they are written.
struct Entries(Vec<(String, Raw)>);

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Entries, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Entries;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a page")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry::<String, Raw>()? {
                    entries.push(entry);
                }
                Ok(Entries(entries))
            }
        }
        d.deserialize_map(V)
    }
}

impl Serialize for Entries {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// The files of a page as (path, content): the engineering file `name` and, if the page has
/// drawn content, the graphics file beside it.
pub(super) fn files(pg: &Page, name: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let text = serde_json::to_string(pg).map_err(unwritable)?;
    let Entries(all) = serde_json::from_str(&text).map_err(unwritable)?;
    let drawn = |key: &str| GRAPHICS.contains(&key) && (key != "texts" || !pg.texts.iter().any(|t| t.path_function));
    let (graphics, engineering): (Vec<_>, Vec<_>) = all.into_iter().partition(|(key, _)| drawn(key));
    let mut out = vec![(name.to_string(), super::canonical::file(&Entries(engineering))?)];
    if !graphics.is_empty() {
        if pg.graphics_unloaded() {
            return Err(tr_fmt!("Page {} has drawn content but its graphics were not loaded: load them before saving", pg.id));
        }
        out.push((graphics_of(name), super::canonical::file(&Entries(graphics))?));
    }
    Ok(out)
}

/// The pages of the page files in `files`, in the order of `order` (page files not named there
/// follow). A page without a graphics file is read as before: the first files of layout 2 hold
/// the whole page.
pub(super) fn join(files: &Files, order: &[String]) -> Result<Vec<Raw>, String> {
    let ordered: Vec<String> = order.iter().map(|stem| format!("{PAGES}/{stem}.json")).collect();
    let listed: BTreeSet<&String> = ordered.iter().collect();
    let other: Vec<&String> = records(files, PAGES).filter(|path| !path.ends_with(GRAPHICS_END) && !listed.contains(path)).collect();
    ordered
        .iter()
        .chain(other)
        .map(|path| {
            let drawn = graphics_of(path);
            if !files.contains_key(&drawn) {
                return parse(files, path);
            }
            let mut page: Fields = parse(files, path)?;
            for (key, value) in parse::<Fields>(files, &drawn)? {
                // A merge can leave `texts` in both files (path function texts on one side, free texts on the other): keep both.
                let Some(own) = page.get(&key) else {
                    page.insert(key, value);
                    continue;
                };
                let both = if key == "texts" { serde_json::from_str::<Vec<Raw>>(own.get()).ok().zip(serde_json::from_str::<Vec<Raw>>(value.get()).ok()) } else { None };
                let Some((mut texts, more)) = both else {
                    return Err(tr_fmt!("Not a valid project file: {}", format!("{path}: {key} is in both files of the page")));
                };
                texts.extend(more);
                page.insert(key, raw(&texts));
            }
            Ok(raw(&page))
        })
        .collect()
}

#[cfg(test)]
mod tests;
