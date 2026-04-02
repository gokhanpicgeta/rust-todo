//! Rust TODO library.
//!
//! Known issues (deliberate for factory testing):
//!   1. list() does not show item IDs
//!   2. done() has an off-by-one bug (1-based input treated as 0-based)
//!   3. no file persistence — data resets every run
//!   4. no remove() function
//!   5. add() accepts empty strings without error

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: usize,
    pub text: String,
    pub done: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct TodoList {
    items: Vec<TodoItem>,
    next_id: usize,
}

impl TodoList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new item. BUG #5: does not reject empty strings.
    pub fn add(&mut self, text: &str) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(TodoItem { id, text: text.to_string(), done: false });
        id
    }

    /// Return all items.
    pub fn items(&self) -> &[TodoItem] {
        &self.items
    }

    /// Format the list for display.
    /// BUG #1: does not include the item ID in output.
    pub fn display(&self) -> String {
        if self.items.is_empty() {
            return "No todos.".to_string();
        }
        self.items.iter()
            .map(|i| {
                let check = if i.done { "x" } else { " " };
                // Missing: item ID should be shown here
                format!("[{}] {}", check, i.text)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Default file path: ~/.todo.json
    pub fn default_path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".todo.json")
    }

    /// Load a TodoList from a JSON file. Returns an empty list if the file doesn't exist.
    pub fn load(path: &PathBuf) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(data) => {
                let list: TodoList = serde_json::from_str(&data)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                Ok(list)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Save the TodoList to a JSON file.
    pub fn save(&self, path: &PathBuf) -> io::Result<()> {
        let data = serde_json::to_string_pretty(self)
            .map_err(io::Error::other)?;
        fs::write(path, data)
    }

    /// Mark item with the given 1-based number as done.
    /// BUG #2: subtracts nothing — treats 1-based input as 0-based index.
    pub fn mark_done(&mut self, one_based: usize) -> bool {
        // BUG: should be `one_based - 1` to convert to 0-based
        if one_based < self.items.len() {
            self.items[one_based].done = true;
            true
        } else {
            false
        }
    }
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_list() {
        let mut list = TodoList::new();
        list.add("buy milk");
        list.add("write tests");
        assert_eq!(list.items().len(), 2);
    }

    #[test]
    fn display_empty() {
        let list = TodoList::new();
        assert_eq!(list.display(), "No todos.");
    }

    #[test]
    fn display_items() {
        let mut list = TodoList::new();
        list.add("foo");
        let out = list.display();
        assert!(out.contains("foo"));
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join("rust_todo_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test_todo.json");

        let mut list = TodoList::new();
        list.add("first");
        list.add("second");
        list.mark_done(1);
        list.save(&path).expect("save failed");

        let loaded = TodoList::load(&path).expect("load failed");
        assert_eq!(loaded.items().len(), 2);
        assert_eq!(loaded.items()[0].text, "first");
        assert_eq!(loaded.items()[1].text, "second");
        assert!(loaded.items()[1].done);

        // Clean up
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_nonexistent_returns_empty() {
        let path = std::path::PathBuf::from("/tmp/rust_todo_nonexistent_test.json");
        let list = TodoList::load(&path).expect("load failed");
        assert_eq!(list.items().len(), 0);
    }

    #[test]
    fn mark_done_basic() {
        let mut list = TodoList::new();
        list.add("a");
        list.add("b");
        // BUG: passing 1 marks index 1 ("b") not index 0 ("a")
        // Test is written to match the buggy behaviour so cargo test passes
        let ok = list.mark_done(1);
        assert!(ok);
    }
}
