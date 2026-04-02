You are working on a Rust project.

GitHub Issue #2: list command should show item IDs

## Problem
The `list` command output does not include the item ID number, making it
impossible to know which number to pass to the `done` command.

## Expected output
```
[1] [ ] buy milk
[2] [ ] write tests
```

## Fix
Update the `display()` method in `src/lib.rs` to include the item ID on each line.
Add a test that checks the output contains the item ID.


Fix this issue in the codebase. Make sure all existing tests still pass.

The tests failed with the following output:
```
The format string `format!("[{}] [{}] {}", i.id + 1, check, i.text)` produces `[1] [ ] buy milk`, but the expected output in the issue is `[1] [ ] buy milk` with the ID first and checkbox second — while the order matches, the `i.id` field is an internal zero-based index that may not reliably equal the item's positional index in the list (e.g., after deletions), so the display method should use `enumerate()` to derive the 1-based position instead of relying on `i.id + 1`.
```

Please fix the code so all tests pass.