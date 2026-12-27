//! What the person in the window did, for agents that would otherwise not know.

use voxed_core::document::Difference;

/// Notes kept while no agent asks. Older ones no longer matter: it should look again.
const KEPT: usize = 20;

#[derive(Default)]
pub struct Notes(Vec<String>);

impl Notes {
    pub fn changed(&mut self, difference: &Difference) {
        if !difference.is_empty() {
            self.add(difference.describe());
        }
    }

    pub fn opened(&mut self, name: &str) {
        // What was done to the last project says nothing about this one.
        self.0.clear();
        self.add(format!("opened another project, {name:?}"));
    }

    pub fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.0)
    }

    fn add(&mut self, note: String) {
        // Trying out one setting again and again is one thing to know.
        if self.0.last() == Some(&note) {
            return;
        }
        if self.0.len() == KEPT {
            self.0.remove(0);
        }
        self.0.push(note);
    }
}
