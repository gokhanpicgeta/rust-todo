You are working on a Rust project.

GitHub Issue #6: add command accepts empty todo text

## Problem
Running `todo add` with empty or whitespace-only text silently creates a blank
todo item. The add() function in src/lib.rs does not validate the input.

## Fix
- Change add() to return Result<usize, &'static str>
- Return an error if the trimmed text is empty
- Update main.rs to print a helpful error message and exit non-zero
- Add tests for empty string, whitespace-only string, and valid string


Fix this issue in the codebase. Make sure all existing tests still pass.