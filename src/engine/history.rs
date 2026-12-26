// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::document::Document;

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub label: String,
    pub document: Document,
}

#[derive(Clone, Debug)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
    pub index: usize,
    pub limit: usize,
}

impl History {
    pub fn new(doc: Document, limit: usize) -> Self {
        Self {
            entries: vec![HistoryEntry { label: "Open".into(), document: doc }],
            index: 0,
            limit: limit.max(2),
        }
    }

    pub fn current(&self) -> &Document {
        &self.entries[self.index].document
    }

    pub fn push(&mut self, label: impl Into<String>, document: Document) {
        self.entries.truncate(self.index + 1);
        self.entries.push(HistoryEntry { label: label.into(), document });
        if self.entries.len() > self.limit {
            let drop = self.entries.len() - self.limit;
            self.entries.drain(0..drop);
        }
        self.index = self.entries.len() - 1;
    }

    pub fn can_undo(&self) -> bool {
        self.index > 0
    }

    pub fn can_redo(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    pub fn undo(&mut self) -> Option<Document> {
        if self.can_undo() {
            self.index -= 1;
            Some(self.entries[self.index].document.clone())
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<Document> {
        if self.can_redo() {
            self.index += 1;
            Some(self.entries[self.index].document.clone())
        } else {
            None
        }
    }

    pub fn jump(&mut self, index: usize) -> Option<Document> {
        if index < self.entries.len() {
            self.index = index;
            Some(self.entries[self.index].document.clone())
        } else {
            None
        }
    }
}
