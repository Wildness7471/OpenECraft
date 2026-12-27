//! What of a project may not be edited, so that an editor shows it before an edit is refused: the answers of the judge that
//! refuses the edits, asked of one state of the project ([`held::read_only`], [`SectionRights::read_only`]).

use super::*;
use crate::tables::{Row, TableKind};

/// What may not be edited, with the reasons the refusals give. An object it does not know (a new one) may be edited as far
/// as it tells.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadOnly {
    /// Every edit is refused: the filter of a section fails.
    all: Option<String>,
    /// The pages on which nothing may be drawn.
    pages: BTreeMap<u64, String>,
    /// The pages that may not be deleted.
    kept: BTreeSet<u64>,
    /// The symbols whose texts may not change.
    texts: BTreeSet<u64>,
    /// The devices and cables whose data may not change, by tag.
    devices: BTreeMap<String, String>,
    cables: BTreeMap<String, String>,
    /// The devices and cables that may not be renamed.
    names: BTreeMap<String, String>,
    cable_names: BTreeMap<String, String>,
    /// The cables that may not be deleted, and those that may not get another part though their data may change.
    cable_rows: BTreeMap<String, String>,
    cable_parts: BTreeMap<String, String>,
    /// The devices and cables of which nothing may be placed or drawn, on whatever page.
    symbols: BTreeMap<String, String>,
    lines: BTreeMap<String, String>,
    /// The data of the whole project that may not change, by field ([`WHOLE`]).
    whole: BTreeMap<&'static str, String>,
}

/// The fields of the project [`ReadOnly::whole`] tells about: they belong to no section.
const WHOLE: [&str; 3] = ["harnesses", "layout", "parts"];

impl ReadOnly {
    /// Adds what `judge`, made of one state of the project as before and after, refuses.
    // shortcut: walks the whole project once per step while a section limits it, as `held::refused` does; follow the pages
    // the step names when that is felt on large projects.
    pub(super) fn add(&mut self, judge: Result<Judge, String>) {
        let judge = match judge {
            Ok(judge) => judge,
            Err(e) => {
                self.all.get_or_insert(e);
                return;
            }
        };
        let drawn: HashSet<&str> = judge.was.symbols.values().filter(|s| !s.is_cable_symbol()).map(|s| s.tag.as_str()).collect();
        // The items of the panel layout follow a rename that both rights allow ([`Judge::renamed`]); any other changes the layout.
        let placed: HashSet<&str> = judge.was.prj.layout.enclosures.iter().flat_map(|e| &e.items).flat_map(|i| [i.tag.as_str(), i.owner_device.as_str()]).collect();
        let layout = |tag: &str| {
            let held = [&judge.pages, &judge.data].into_iter().flatten().all(|l| l.has(0, |h| h.devices.contains(tag)));
            if held || !placed.contains(tag) { Ok(()) } else { judge.project("layout") }
        };
        for tag in &judge.was.devices {
            if let Err(e) = judge.renames(tag, drawn.contains(tag)).and_then(|()| layout(tag)) {
                self.names.entry(tag.to_string()).or_insert(e);
            }
            if let Err(e) = judge.device(&judge.pages, tag) {
                self.symbols.entry(tag.to_string()).or_insert(e);
            }
            if let Err(e) = judge.device(&judge.data, tag) {
                self.devices.entry(tag.to_string()).or_insert(e);
            }
        }
        let lines = first_pages(judge.was.prj);
        let (named, bound) = (judge.named_cables(), judge.bound_cables());
        let symbols: HashSet<&str> = judge.was.symbols.values().filter(|s| s.is_cable_symbol()).map(|s| s.tag.as_str()).collect();
        for tag in &judge.was.cables {
            let name = judge.renames_cable(tag, lines.contains_key(tag) || symbols.contains(tag)).and_then(|()| named.get(tag).map_or(Ok(()), |e| Err(e.clone())));
            if let Some(e) = name.as_ref().err().or_else(|| bound.get(tag)) {
                self.cable_rows.entry(tag.to_string()).or_insert_with(|| e.clone());
            }
            if let Err(e) = name {
                // A cable symbol that is renamed as a device renames its cable (`ops::rename_device`).
                if symbols.contains(tag) && !drawn.contains(tag) {
                    self.names.entry(tag.to_string()).or_insert_with(|| e.clone());
                }
                self.cable_names.entry(tag.to_string()).or_insert(e);
            }
            if let Err(e) = judge.cable(&judge.pages, tag) {
                self.lines.entry(tag.to_string()).or_insert(e);
            }
            if let Err(e) = judge.cable(&judge.data, tag) {
                self.cables.entry(tag.to_string()).or_insert(e);
            }
        }
        for field in WHOLE {
            if let Err(e) = judge.project(field) {
                self.whole.entry(field).or_insert(e);
            }
        }
        // The answer for the texts of a symbol is that of every symbol of its device on pages alike.
        let mut known: HashMap<(bool, Option<Owner>), bool> = HashMap::new();
        for p in &judge.was.prj.pages {
            let shut = judge.page(&judge.pages, p.id).err();
            for s in &p.symbols {
                let texts = || {
                    let other = SymbolInst { label: format!("{} ", s.label), ..s.clone() };
                    judge.item(p.id, Some(&Object::Symbol(Box::new(s.clone()))), Some(&Object::Symbol(Box::new(other)))).is_err()
                };
                if *known.entry((shut.is_some(), owner_of_symbol(s))).or_insert_with(texts) {
                    self.texts.insert(s.id);
                    // A symbol that names the part of its cable gets the new one with it; a further placement names none.
                    let f = Some(judge.was.prj.function_of(s)).filter(|f| f.id == s.id);
                    let number = f.and_then(|f| f.values.get("function.part_number").filter(|n| !n.is_empty()).zip(judge.was.prj.cable(f.values.cable())));
                    if let Some((_, c)) = number.filter(|(n, c)| c.part == **n) {
                        let why = shut.clone().or_else(|| judge.owner(&judge.pages, &owner_of_symbol(s)?).err());
                        self.cable_parts.entry(c.tag.clone()).or_insert(why.unwrap_or_default());
                    }
                }
            }
            if judge.whole_page(p).is_err() {
                self.kept.insert(p.id);
            }
            if let Some(e) = shut {
                self.pages.entry(p.id).or_insert(e);
            }
        }
    }

    /// Why nothing may be drawn, moved or deleted on the page `id`.
    pub fn page(&self, id: u64) -> Option<&str> {
        self.all.as_ref().or_else(|| self.pages.get(&id)).map(String::as_str)
    }

    /// Whether the page `id` may not be deleted for what is on it. A delete that takes a device out of the section, as its
    /// main function goes, is refused only when it is made.
    pub fn keeps(&self, id: u64) -> bool {
        self.all.is_some() || self.kept.contains(&id)
    }

    /// Why the texts of the symbol `s` on the page `page` may not change.
    pub fn texts(&self, page: u64, s: &SymbolInst) -> Option<&str> {
        if self.all.is_none() && !self.texts.contains(&s.id) {
            return None;
        }
        self.page(page).or_else(|| self.data_of(s))
    }

    /// Why the data of the device `tag` may not change.
    pub fn device(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.devices.get(tag)).map(String::as_str)
    }

    /// Why the device `tag` may not be renamed: its symbols and its data decide, each by its own right. A rename that
    /// also changes other data naming the device than its items in the panel layout is refused only when it is made.
    pub fn name(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.names.get(tag)).map(String::as_str)
    }

    /// Why no function of the device `tag` may be placed, on whatever page.
    pub fn symbols(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.symbols.get(tag)).map(String::as_str)
    }

    /// Why the data of the cable `tag` may not change.
    pub fn cable(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.cables.get(tag)).map(String::as_str)
    }

    /// Why the cable `tag` may not be renamed, as [`ReadOnly::name`] for a device.
    pub fn cable_name(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.cable_names.get(tag)).map(String::as_str)
    }

    /// Why the cable `tag` may not be deleted: its data goes, and what is drawn of it is taken off it. A deletion that also
    /// changes a device made of its material or an option switched off is refused only when it is made.
    pub fn cable_row(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.cable_rows.get(tag)).map(String::as_str)
    }

    /// Why the cable `tag` may not get another part, which its symbols name too. A part that renames the cores of wires on a
    /// page that is read only is refused only when it is chosen.
    pub fn cable_part(&self, tag: &str) -> Option<&str> {
        self.cable(tag).or_else(|| self.cable_parts.get(tag).map(String::as_str))
    }

    /// Why no definition of the cable `tag` may be drawn, on whatever page.
    pub fn lines(&self, tag: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.lines.get(tag)).map(String::as_str)
    }

    /// Why the parts of the project may not change, whatever devices use them.
    pub fn parts(&self) -> Option<&str> {
        self.whole("parts")
    }

    /// Why the panel layout may not change, whatever devices its items are of.
    pub fn layout(&self) -> Option<&str> {
        self.whole("layout")
    }

    fn whole(&self, field: &str) -> Option<&str> {
        self.all.as_ref().or_else(|| self.whole.get(field)).map(String::as_str)
    }

    /// Nothing is kept.
    pub fn is_empty(&self) -> bool {
        *self == ReadOnly::default()
    }

    /// The pages of `prj` on which nothing may be drawn: what a change of many pages leaves out.
    pub fn shut_pages(&self, prj: &Project) -> BTreeSet<u64> {
        prj.pages.iter().map(|p| p.id).filter(|id| self.page(*id).is_some()).collect()
    }

    /// Why the cell of `row` in the column `column` of the table `kind` may not change. The tables of devices, cables,
    /// pages and parts are told; the others are refused only when they are changed.
    pub fn cell(&self, prj: &Project, kind: TableKind, row: &Row, column: usize) -> Option<&str> {
        match (kind, column) {
            (TableKind::Devices, 0) => self.name(&row.key),
            (TableKind::Devices, 1) => {
                let (page, id) = row.target?;
                let page = prj.pages.get(page)?;
                self.texts(page.id, page.symbols.iter().find(|s| s.id == id)?)
            }
            (TableKind::Devices, _) => self.device(&row.key),
            (TableKind::Cables, 0) => self.cable_name(row.cells.first()?),
            (TableKind::Cables, _) => self.cable(row.cells.first()?),
            (TableKind::Pages, _) => self.page(row.key.parse().ok()?),
            (TableKind::Parts, _) => self.parts(),
            _ => None,
        }
    }

    /// Why the data of the device or cable of the symbol `s` may not change.
    pub fn data_of(&self, s: &SymbolInst) -> Option<&str> {
        match owner_of_symbol(s)? {
            Owner::Device(tag) => self.device(&tag),
            Owner::Cable(tag) => self.cable(&tag),
        }
    }

    /// Why nothing of the item `id` of the page `page` may change; none when some edit of it is accepted: on a page that
    /// is read only the texts of a symbol, the data of its device or cable, or the harness of a wire.
    /// The label and the text of a further placement are those of its function, which the caller asks about.
    pub fn item(&self, page: &Page, id: u64) -> Option<&str> {
        let why = self.page(page.id)?;
        let cable = |tag: &str| !tag.is_empty() && self.cable(tag).is_none();
        let open = if let Some(s) = page.symbols.iter().find(|s| s.id == id) {
            self.texts(page.id, s).is_none() || !s.tag.is_empty() && self.data_of(s).is_none()
        } else if let Some(w) = page.wires.iter().find(|w| w.id == id) {
            self.whole("harnesses").is_none() || cable(&w.cable)
        } else {
            cables_of(page).any(|(item, tag)| item == id && cable(tag))
        };
        (!open).then_some(why)
    }
}

impl Judge<'_> {
    /// Why the cables may not be renamed or deleted that data of the whole project names.
    fn named_cables(&self) -> BTreeMap<&str, String> {
        let (prj, mut out) = (self.was.prj, BTreeMap::new());
        if let Err(e) = self.project("plc") {
            prj.plc.connections.iter().for_each(|c| _ = out.entry(c.cable.as_str()).or_insert_with(|| e.clone()));
        }
        if let Err(e) = self.project("field") {
            let named = prj.field.routes.iter().map(|r| r.cable.as_str()).chain(prj.field.accessories.iter().map(|a| a.cable.as_str()));
            named.for_each(|tag| _ = out.entry(tag).or_insert_with(|| e.clone()));
        }
        out
    }

    /// Why the cables may not be deleted for what else that changes: what is theirs on pages nothing may be drawn on, and
    /// the harnesses they are lines of.
    fn bound_cables(&self) -> BTreeMap<&str, String> {
        let mut out = BTreeMap::new();
        for p in &self.was.prj.pages {
            let Err(e) = self.page(&self.pages, p.id) else { continue };
            let symbols = p.symbols.iter().filter(|s| s.is_cable_symbol()).map(|s| s.tag.as_str());
            cables_of(p).map(|(_, tag)| tag).chain(symbols).for_each(|tag| _ = out.entry(tag).or_insert_with(|| e.clone()));
        }
        if let Err(e) = self.project("harnesses") {
            let lines: HashSet<u64> = self.was.prj.harnesses.iter().flat_map(|h| h.lines.iter().copied()).collect();
            self.was.prj.cables.iter().filter(|c| lines.contains(&c.id)).for_each(|c| _ = out.entry(c.tag.as_str()).or_insert_with(|| e.clone()));
        }
        out
    }
}

/// The placements of the symbol `key` that a change of all of them leaves out for `limits`: how many, and why the first of
/// them stays. Those on released and generated pages stay for that and are not counted.
pub fn kept_symbols(prj: &Project, key: &str, limits: &[impl std::ops::Deref<Target = ReadOnly>]) -> Option<(usize, String)> {
    let key = crate::symlib::library_key(key);
    let mut out: Option<(usize, String)> = None;
    for p in prj.pages.iter().filter(|p| p.is_editable()) {
        let Some(why) = limits.iter().find_map(|l| l.page(p.id)) else { continue };
        let n = p.symbols.iter().filter(|s| s.library_key() == key).count();
        if n > 0 {
            out.get_or_insert_with(|| (0, why.to_string())).0 += n;
        }
    }
    out
}

#[cfg(test)]
mod tests;
