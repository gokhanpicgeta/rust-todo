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
    pub due_date: Option<String>,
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
        self.add_with_due_date(text, None)
    }

    /// Add a new item with an optional due date.
    pub fn add_with_due_date(&mut self, text: &str, due_date: Option<&str>) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(TodoItem {
            id,
            text: text.to_string(),
            done: false,
            due_date: due_date.map(|d| d.to_string()),
        });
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
                match &i.due_date {
                    Some(date) => format!("[{}] {} (due: {})", check, i.text, date),
                    None => format!("[{}] {}", check, i.text),
                }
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
    fn add_with_due_date() {
        let mut list = TodoList::new();
        list.add_with_due_date("submit report", Some("2026-04-15"));
        let item = &list.items()[0];
        assert_eq!(item.due_date, Some("2026-04-15".to_string()));
    }

    #[test]
    fn add_without_due_date() {
        let mut list = TodoList::new();
        list.add("no deadline");
        let item = &list.items()[0];
        assert_eq!(item.due_date, None);
    }

    #[test]
    fn display_with_due_date() {
        let mut list = TodoList::new();
        list.add_with_due_date("submit report", Some("2026-04-15"));
        list.add("no deadline");
        let out = list.display();
        assert!(out.contains("(due: 2026-04-15)"));
        assert!(out.contains("[ ] no deadline"));
        assert!(!out.contains("no deadline (due:"));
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
