You are working on a Rust project.

GitHub Issue #5: no remove command to delete todos

## Problem
There is no way to remove a todo item. Once added, an item can only be marked
done but never deleted from the list.

## Fix
- Add remove(one_based: usize) -> bool to TodoList in src/lib.rs
- Add the `remove` subcommand to main.rs
- Add tests for: remove first item, remove last item, remove out-of-range index


Fix this issue in the codebase. Make sure all existing tests still pass.