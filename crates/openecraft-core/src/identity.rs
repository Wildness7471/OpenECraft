//! The hidden ids ([`crate::objectid`]) of the objects of a project: all of them
//! listed, the ids of the devices (named by their tags), the client of a working copy.

use crate::model::Project;
use std::collections::BTreeSet;

impl Project {
    /// Every hidden id stored in the project: pages and the objects on them, the
    /// panel layout, cables, harnesses, field wiring, the parked content of options,
    /// the devices and the levels of the structure identifiers.
    pub fn object_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for pg in &self.pages {
            ids.push(pg.id);
            ids.extend(crate::options::item_ids(pg));
        }
        for e in &self.layout.enclosures {
            ids.push(e.id);
            ids.extend(e.items.iter().map(|i| i.id));
            ids.extend(e.inner_walls.iter().map(|w| w.id).chain(e.paths.iter().map(|p| p.id)));
        }
        for b in &self.layout.buildings {
            ids.push(b.id);
            ids.extend(b.levels.iter().map(|l| l.id).chain(b.shafts.iter().map(|s| s.id)));
        }
        ids.extend(self.layout.site_links.iter().map(|l| l.id));
        ids.extend(self.cables.iter().map(|c| c.id));
        ids.extend(self.harnesses.iter().map(|h| h.id));
        let f = &self.field;
        ids.extend(f.nodes.iter().map(|x| x.id).chain(f.segments.iter().map(|x| x.id)).chain(f.outlines.iter().map(|x| x.id)));
        ids.extend(f.bonds.iter().map(|x| x.id).chain(f.accessories.iter().map(|x| x.id)));
        ids.extend(self.model_options.ids());
        ids.extend(self.device_ids.values());
        ids.extend(self.structures.segments.iter().map(|s| s.id).filter(|id| *id != 0));
        ids
    }

    /// The hidden id of the device with `tag`.
    pub fn device_id(&self, tag: &str) -> Option<u64> {
        self.device_ids.get(tag).copied()
    }

    /// Tags that name a device: placed, unplaced and of the cabinet layouts.
    pub(crate) fn device_tags(&self) -> BTreeSet<&str> {
        let placed = self.pages.iter().flat_map(|pg| pg.symbols.iter()).map(|s| s.tag.as_str());
        placed.chain(self.unplaced_tags()).filter(|t| !t.is_empty()).collect()
    }

    /// Whether every device and every structure identifier has an id and no id is left
    /// over.
    pub(crate) fn device_ids_current(&self) -> bool {
        let tags = self.device_tags();
        tags.len() == self.device_ids.keys().filter(|t| crate::model::names::lost_rows(t).is_empty()).count() && tags.iter().all(|t| self.device_ids.contains_key(*t)) && !self.has_dead_rows() && self.structure_ids_current()
    }

    /// Whether property rows of objects that are gone are left (see [`Project::sync_device_ids`]).
    fn has_dead_rows(&self) -> bool {
        if self.property_rows.is_empty() {
            return false;
        }
        let live = self.live_ids();
        let schema = crate::schema::Schema::of(self);
        self.property_rows.has_dead(|id| live.contains(&id), |p| schema.by_id(p).is_some())
    }

    /// The ids of all objects, and 0 for the project itself.
    fn live_ids(&self) -> BTreeSet<u64> {
        self.object_ids().into_iter().chain([0]).collect()
    }

    /// Gives every device without one an id and drops the ids of devices that are
    /// gone. A renamed device brings its id along ([`crate::ops::rename_device`]). The
    /// levels of the structure identifiers get theirs too ([`Project::sync_structure_ids`]).
    pub fn sync_device_ids(&mut self) {
        self.sync_structure_ids();
        let tags: BTreeSet<String> = self.device_tags().into_iter().map(String::from).collect();
        // The id of a name whose structure row the file lacks stays (`verify` lists it): its values stay with it.
        self.device_ids.retain(|t, _| tags.contains(t) || !crate::model::names::lost_rows(t).is_empty());
        for tag in tags {
            if !self.device_ids.contains_key(&tag) {
                let id = self.new_id();
                self.device_ids.insert(tag, id);
            }
        }
        self.adopt_device_ids();
        // The values of an object that is gone go with it; those of a removed definition
        // or of a property this version does not know stay, hidden.
        if self.has_dead_rows() {
            let live = self.live_ids();
            let known: BTreeSet<_> = self.property_rows.props().into_iter().filter(|p| crate::schema::Schema::of(self).by_id(*p).is_some()).collect();
            self.property_rows.retain_objects(|id| live.contains(&id), |p| known.contains(&p));
        }
    }

    /// Keeps the rows of the four device tables under the ids `device_ids` has for their tags.
    pub(crate) fn adopt_device_ids(&mut self) {
        let ids = &self.device_ids;
        let (devices, strips, plugs, cards) = (&mut self.devices, &mut self.strips, &mut self.plugs, &mut self.plc_cards);
        for (tag, id) in ids {
            devices.set_id(tag, *id);
            strips.set_id(tag, *id);
            plugs.set_id(tag, *id);
            cards.set_id(tag, *id);
        }
    }

    /// Keeps the rows of `tag` in the four device tables under the id `device_ids` has for it.
    pub(crate) fn adopt_device_id(&mut self, tag: &str) {
        let Some(id) = self.device_ids.get(tag).copied() else { return };
        self.devices.set_id(tag, id);
        self.strips.set_id(tag, id);
        self.plugs.set_id(tag, id);
        self.plc_cards.set_id(tag, id);
    }

    /// Whether every row of the four device tables is kept under the id of its tag.
    pub fn device_tables_agree(&self) -> bool {
        let id = |t: &str| self.device_ids.get(t).copied();
        self.devices.ids_agree(id) && self.strips.ids_agree(id) && self.plugs.ids_agree(id) && self.plc_cards.ids_agree(id)
    }

    /// The project as it is written: with the ids of all its devices.
    pub(crate) fn complete(&self) -> std::borrow::Cow<'_, Project> {
        if self.device_ids_current() {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut prj = self.clone();
        prj.sync_device_ids();
        std::borrow::Cow::Owned(prj)
    }

    /// Makes this working copy create its objects as client `number`.
    pub fn use_client(&mut self, number: u16) {
        self.client = number;
        self.next_id = 1;
        self.fix_next_id();
    }

    /// Joins the project's client table as `name` and creates objects as that client.
    pub fn join_as(&mut self, name: &str) -> Result<u16, String> {
        let number = self.clients.join(name)?;
        self.use_client(number);
        Ok(number)
    }
}

#[cfg(test)]
mod tests;
