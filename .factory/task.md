You are working on a Rust project.

GitHub Issue #4: todos are lost when the program exits (no persistence)

## Problem
The TodoList is in-memory only. Every time the binary runs, the list is empty.
Todos should be saved to ~/.todo.json and loaded on startup.

## Fix
- Add serde and serde_json to Cargo.toml
- Add save() and load() methods to TodoList in src/lib.rs
- Update main.rs to load from file at startup and save after each mutation
- Add a test for round-trip serialisation (save then load returns same items)


Fix this issue in the codebase. Make sure all existing tests still pass.

The tests failed with the following output:
```
    Checking rust-todo v0.1.0 (/home/vishprasad/factory/worktrees/issue-4-c0bc46b7)
error: redundant closure
  --> src/lib.rs:58:22
   |
58 |             .map_err(|e| std::io::Error::other(e))?;
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: replace the closure with the associated function itself: `std::io::Error::other`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.94.0/index.html#redundant_closure
   = note: `-D clippy::redundant-closure` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::redundant_closure)]`

error: could not compile `rust-todo` (lib) due to 1 previous error

```

Please fix the code so all tests pass.