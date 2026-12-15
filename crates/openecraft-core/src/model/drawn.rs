//! The drawn content of a page (free texts, shapes, dimensions, images, the document of a document
//! page): what only the drawing, an export or a print reads. A project folder keeps it in the
//! page's graphics file (`storage::page`), and a project opened with `ProjectFolder::load_lazy`
//! leaves it there until the page is drawn: [`Page::unloaded`] tells that, and the fields of the
//! page are empty meanwhile. [`Page::unload_drawn`] and [`Page::put_drawn`] move it out and back.

use super::{Dimension, ImageItem, Page, Project, Shape, TextItem};
use crate::model::document::Document;
use serde::{Deserialize, Serialize};

/// The drawn fields of a page, as its graphics file holds them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawn {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub texts: Vec<TextItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<Shape>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<Dimension>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<ImageItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

impl Drawn {
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
            && self.shapes.is_empty()
            && self.dimensions.is_empty()
            && self.images.is_empty()
            && self.document.is_none()
    }
}

/// Whether the drawn content of a page is still in its graphics file. Never makes two pages
/// differ: the fields tell what is in memory, so a project is the same project loaded or not.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unloaded(bool);

impl PartialEq for Unloaded {
    fn eq(&self, _: &Unloaded) -> bool {
        true
    }
}

impl Page {
    /// The drawn content is in the graphics file, not in this page.
    pub fn graphics_unloaded(&self) -> bool {
        self.unloaded.0
    }

    /// Takes the drawn content out of the page. As in the graphics file, free texts stay while one
    /// of them is a path function text: such a page keeps all its texts in the page file.
    pub fn take_drawn(&mut self) -> Drawn {
        let texts = if self.texts.iter().any(|t| t.path_function) {
            Vec::new()
        } else {
            std::mem::take(&mut self.texts)
        };
        Drawn {
            texts,
            shapes: std::mem::take(&mut self.shapes),
            dimensions: std::mem::take(&mut self.dimensions),
            images: std::mem::take(&mut self.images),
            document: self.document.take(),
        }
    }

    /// Takes the drawn content out of the page because its graphics file holds it (nothing
    /// to load for a page without any). Returns whether the page has graphics to load.
    pub fn unload_drawn(&mut self) -> bool {
        let drawn = self.take_drawn();
        self.unloaded = Unloaded(!drawn.is_empty());
        self.unloaded.0
    }

    /// The drawn content is in the graphics file this page was read with.
    pub(crate) fn mark_unloaded(&mut self) {
        self.unloaded = Unloaded(true);
    }

    /// A copy of the drawn content, as [`Page::take_drawn`] leaves it out of the page file.
    pub fn drawn(&self) -> Drawn {
        let texts = if self.texts.iter().any(|t| t.path_function) {
            Vec::new()
        } else {
            self.texts.clone()
        };
        Drawn {
            texts,
            shapes: self.shapes.clone(),
            dimensions: self.dimensions.clone(),
            images: self.images.clone(),
            document: self.document.clone(),
        }
    }

    /// Puts the content of the graphics file back; the page is loaded.
    pub fn put_drawn(&mut self, drawn: Drawn) {
        self.texts.extend(drawn.texts);
        self.shapes = drawn.shapes;
        self.dimensions = drawn.dimensions;
        self.images = drawn.images;
        self.document = drawn.document;
        self.unloaded = Unloaded(false);
    }
}

impl Project {
    /// Takes the drawn content that `loaded` has for the pages of this project that have none yet.
    pub fn adopt_graphics(&mut self, loaded: &Project) {
        let loaded: std::collections::BTreeMap<u64, &Page> = loaded.pages.iter().map(|pg| (pg.id, pg)).collect();
        for own in self.pages.iter_mut().filter(|pg| pg.graphics_unloaded()) {
            if let Some(loaded) = loaded.get(&own.id).filter(|pg| !pg.graphics_unloaded()) {
                own.put_drawn(loaded.drawn());
            }
        }
    }

    /// How many pages have their drawn content in a graphics file, not in memory.
    pub fn unloaded_graphics(&self) -> usize {
        self.pages
            .iter()
            .filter(|pg| pg.graphics_unloaded())
            .count()
    }
}

#[cfg(test)]
mod tests;
