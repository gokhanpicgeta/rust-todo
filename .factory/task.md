You are working on a Rust project.

GitHub Issue #3: done command marks wrong item (off-by-one)

## Problem
`todo done 1` marks item 2 as done instead of item 1.
The `mark_done()` function in `src/lib.rs` treats the user's 1-based input
as a 0-based array index, so it always marks the wrong item.

## Fix
Subtract 1 from the input before indexing into the array.
Update the test in `mark_done_basic` to reflect correct 1-based behaviour.


Fix this issue in the codebase. Make sure all existing tests still pass.