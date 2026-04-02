//! Rust TODO library.
//!
//! Known issues (deliberate for factory testing):
//!   1. list() does not show item IDs
//!   2. done() has an off-by-one bug (1-based input treated as 0-based)
//!   3. no file persistence — data resets every run
//!   4. no remove() function
//!   5. add() accepts empty strings without error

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

    /// Mark item with the given 1-based number as done.
    pub fn mark_done(&mut self, one_based: usize) -> bool {
        if one_based == 0 {
            return false;
        }
        let index = one_based - 1;
        if index < self.items.len() {
            self.items[index].done = true;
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
    fn mark_done_basic() {
        let mut list = TodoList::new();
        list.add("a");
        list.add("b");
        let ok = list.mark_done(1);
        assert!(ok);
        assert!(list.items[0].done);
        assert!(!list.items[1].done);
    }

    #[test]
    fn mark_done_zero_returns_false() {
        let mut list = TodoList::new();
        list.add("a");
        assert!(!list.mark_done(0));
        assert!(!list.items[0].done);
    }
}
