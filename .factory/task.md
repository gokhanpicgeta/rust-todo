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
The expected output in the issue uses 1-based IDs (`[1] [ ] buy milk`, `[2] [ ] write tests`) but the implementation uses 0-based IDs (`[0] [ ] buy milk`, `[1] [ ] write tests`), so the fix does not match the task specification.
```

Please fix the code so all tests pass.