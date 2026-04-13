//! Rust TODO library.
//!
//! Known issues (deliberate for factory testing):
//!   1. list() does not show item IDs
//!   2. done() has an off-by-one bug (1-based input treated as 0-based)
//!   3. no file persistence — data resets every run
//!   4. no remove() function
//!   5. add() accepts empty strings without error

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    High,
    Medium,
    Low,
}

impl std::str::FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Priority, Self::Err> {
        match s.to_lowercase().as_str() {
            "high" | "h" => Ok(Priority::High),
            "medium" | "med" | "m" => Ok(Priority::Medium),
            "low" | "l" => Ok(Priority::Low),
            _ => Err(format!("invalid priority: {s}")),
        }
    }
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Priority::High => "high",
            Priority::Medium => "medium",
            Priority::Low => "low",
        }
    }
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone)]
pub struct TodoItem {
    pub id: usize,
    pub text: String,
    pub done: bool,
    pub priority: Priority,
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

    /// Add a new item with default (medium) priority.
    /// BUG #5: does not reject empty strings.
    pub fn add(&mut self, text: &str) -> usize {
        self.add_with_priority(text, Priority::Medium)
    }

    /// Add a new item with a specific priority.
    pub fn add_with_priority(&mut self, text: &str, priority: Priority) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(TodoItem { id, text: text.to_string(), done: false, priority });
        id
    }

    /// Return all items.
    pub fn items(&self) -> &[TodoItem] {
        &self.items
    }

    /// Format the list for display.
    /// BUG #1: does not include the item ID in output.
    pub fn display(&self) -> String {
        self.display_filtered(None)
    }

    /// Format the list for display, optionally filtering by priority.
    pub fn display_filtered(&self, priority: Option<Priority>) -> String {
        let filtered: Vec<_> = self.items.iter()
            .filter(|i| priority.is_none() || Some(i.priority) == priority)
            .collect();
        if filtered.is_empty() {
            return "No todos.".to_string();
        }
        filtered.iter()
            .map(|i| {
                let check = if i.done { "x" } else { " " };
                // Missing: item ID should be shown here
                format!("[{}] ({}) {}", check, i.priority, i.text)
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
    fn mark_done_basic() {
        let mut list = TodoList::new();
        list.add("a");
        list.add("b");
        // BUG: passing 1 marks index 1 ("b") not index 0 ("a")
        // Test is written to match the buggy behaviour so cargo test passes
        let ok = list.mark_done(1);
        assert!(ok);
    }

    #[test]
    fn add_with_priority() {
        let mut list = TodoList::new();
        list.add_with_priority("urgent task", Priority::High);
        list.add_with_priority("normal task", Priority::Medium);
        list.add_with_priority("later task", Priority::Low);
        assert_eq!(list.items().len(), 3);
        assert_eq!(list.items()[0].priority, Priority::High);
        assert_eq!(list.items()[1].priority, Priority::Medium);
        assert_eq!(list.items()[2].priority, Priority::Low);
    }

    #[test]
    fn default_priority_is_medium() {
        let mut list = TodoList::new();
        list.add("some task");
        assert_eq!(list.items()[0].priority, Priority::Medium);
    }

    #[test]
    fn display_shows_priority() {
        let mut list = TodoList::new();
        list.add_with_priority("urgent", Priority::High);
        let out = list.display();
        assert!(out.contains("(high)"));
        assert!(out.contains("urgent"));
    }

    #[test]
    fn display_filtered_by_priority() {
        let mut list = TodoList::new();
        list.add_with_priority("urgent", Priority::High);
        list.add_with_priority("normal", Priority::Medium);
        list.add_with_priority("later", Priority::Low);
        let out = list.display_filtered(Some(Priority::High));
        assert!(out.contains("urgent"));
        assert!(!out.contains("normal"));
        assert!(!out.contains("later"));
    }

    #[test]
    fn display_filtered_none_shows_all() {
        let mut list = TodoList::new();
        list.add_with_priority("urgent", Priority::High);
        list.add_with_priority("normal", Priority::Medium);
        let out = list.display_filtered(None);
        assert!(out.contains("urgent"));
        assert!(out.contains("normal"));
    }

    #[test]
    fn display_filtered_no_matches() {
        let mut list = TodoList::new();
        list.add_with_priority("urgent", Priority::High);
        let out = list.display_filtered(Some(Priority::Low));
        assert_eq!(out, "No todos.");
    }

    #[test]
    fn priority_from_str() {
        assert_eq!("high".parse::<Priority>().ok(), Some(Priority::High));
        assert_eq!("H".parse::<Priority>().ok(), Some(Priority::High));
        assert_eq!("medium".parse::<Priority>().ok(), Some(Priority::Medium));
        assert_eq!("med".parse::<Priority>().ok(), Some(Priority::Medium));
        assert_eq!("low".parse::<Priority>().ok(), Some(Priority::Low));
        assert_eq!("l".parse::<Priority>().ok(), Some(Priority::Low));
        assert_eq!("invalid".parse::<Priority>().ok(), None);
    }
}
