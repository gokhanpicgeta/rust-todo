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
The `save_and_load_round_trip` test calls `list.mark_done(1)` which, due to the documented off-by-one bug (#2), marks item 0 ("first") as done instead of item 1 ("second"), yet the assertion `assert!(loaded.items()[1].done)` checks that "second" is done — this test only passes because `mark_done` with the off-by-one bug marks index 1 (i.e., "second") when given input 1, but the test's *intent* is ambiguous and fragile; more importantly, the test does not verify that `items()[0].done` is false, so it wouldn't catch a bug where all items are marked done. Additionally, the test uses a fixed path in `temp_dir()` without uniqueness, risking interference when tests run in parallel.
```

Please fix the code so all tests pass.