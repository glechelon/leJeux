use std::collections::HashSet;

use super::schema::QueteScene;

pub struct Quete {
    pub definition: QueteScene,
    pub acceptee: bool,
    pub terminee: bool,
    pub objets_ramasses: HashSet<usize>,
}

impl Quete {
    pub fn nouvelle(definition: QueteScene) -> Self {
        Self {
            definition,
            acceptee: false,
            terminee: false,
            objets_ramasses: HashSet::new(),
        }
    }

    pub fn progression(&self) -> (usize, usize) {
        (self.objets_ramasses.len(), self.definition.objets_requis)
    }
}
