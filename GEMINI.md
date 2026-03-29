# Daymark

## Overview
A Rust workspace for a functional core (`daymark-core`) and imperative shell (`daymark-cli`) implementing a Markdown-backed task manager with time-based views and natural language parsing.

## Architecture Guidelines
- **Functional Core, Imperative Shell**: The `core` crate MUST NOT contain any I/O code (no filesystem reads/writes). It is pure logic, processing strings into `Task` models, and aggregating tasks into Time Views.
- **Data Layers**: All file reading, writing, network requests, and configuration parsing happen in `cli`.
- **Flexible UI**: We parse tasks deeply enough to enable "Today", "Upcoming", or "Project" filtering.

## Tooling Conventions
- Language/Edition: Rust 2024
- Error Handling: `thiserror` for deriving errors across crates. Let dependencies bubble up natively. No `unwrap()` in `core`.
- Formatting: `cargo fmt`
- Testing: No mocks; rely on parsing fake strings to test the core logic natively.
