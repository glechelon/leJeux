use std::collections::HashSet;

use super::gestions::QueteScene;

pub struct Quete {
    pub definition: QueteScene,
    pub acceptee: bool,
    pub terminee: bool,
    pub objets_ramasses: HashSet<usize>,
    pub traces_analysees: HashSet<String>,
}

impl Quete {
    pub fn nouvelle(definition: QueteScene) -> Self {
        Self {
            definition,
            acceptee: false,
            terminee: false,
            objets_ramasses: HashSet::new(),
            traces_analysees: HashSet::new(),
        }
    }

    pub fn reinitialiser(&mut self) {
        self.acceptee = false;
        self.terminee = false;
        self.objets_ramasses.clear();
        self.traces_analysees.clear();
    }

    pub fn progression(&self) -> Option<(usize, usize)> {
        self.definition
            .objets_requis()
            .map(|requis| (self.objets_ramasses.len(), requis))
    }
}
