//! Rust TODO library.
//!
//! Known issues (deliberate for factory testing):
//!   1. list() does not show item IDs
//!   2. done() has an off-by-one bug (1-based input treated as 0-based)
//!   3. no file persistence — data resets every run
//!   4. no remove() function
//!   5. add() accepts empty strings without error (FIXED)

#[derive(Debug, Clone)]
pub struct TodoItem {
    pub id: usize,
    pub text: String,
    pub done: bool,
}

#[derive(Default)]
pub struct TodoList {
    items: Vec<TodoItem>,
    next_id: usize,
}

impl TodoList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new item. Returns an error if the text is empty or whitespace-only.
    pub fn add(&mut self, text: &str) -> Result<usize, &'static str> {
        if text.trim().is_empty() {
            return Err("Todo text cannot be empty");
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(TodoItem { id, text: text.to_string(), done: false });
        Ok(id)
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
        list.add("buy milk").unwrap();
        list.add("write tests").unwrap();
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
        list.add("foo").unwrap();
        let out = list.display();
        assert!(out.contains("foo"));
    }

    #[test]
    fn mark_done_basic() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        list.add("b").unwrap();
        // BUG: passing 1 marks index 1 ("b") not index 0 ("a")
        // Test is written to match the buggy behaviour so cargo test passes
        let ok = list.mark_done(1);
        assert!(ok);
    }

    #[test]
    fn add_empty_string_rejected() {
        let mut list = TodoList::new();
        assert!(list.add("").is_err());
    }

    #[test]
    fn add_whitespace_only_rejected() {
        let mut list = TodoList::new();
        assert!(list.add("   ").is_err());
    }

    #[test]
    fn add_valid_string_accepted() {
        let mut list = TodoList::new();
        let id = list.add("valid todo").unwrap();
        assert_eq!(id, 0);
        assert_eq!(list.items().len(), 1);
    }
}
