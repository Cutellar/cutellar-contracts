# Contributing to Cutellar Contracts

Thanks for your interest in contributing. This document covers the workflow, code standards, and PR process.

## Workflow

1. Fork the repo and create a branch from `main`
2. Make your changes in the branch
3. Run all checks locally before opening a PR
4. Open a PR against `main` with a clear description of what changed and why

## Branch Naming

- `feat/description` for new features
- `fix/description` for bug fixes
- `docs/description` for documentation changes
- `refactor/description` for code restructuring

## Code Standards

### Rust

- Edition 2021, no `unsafe` blocks
- All public functions must have doc comments
- `cargo fmt` must be clean
- `cargo clippy --all-targets --all-features -- -D warnings` must pass
- No `unwrap()` in contract code. Use `panic_with_error!` with a typed error from `Error` enum
- All storage access goes through `storage.rs`. Never call `e.storage()` directly from `contract.rs`
- All state change events go through `events.rs`

### Soroban

- All user-facing functions require `require_auth()` on the relevant address
- Use `persistent` storage unless there is a reason not to
- All errors use the `Error` enum defined in `types.rs`
- Basis points (bps) are used for all percentages. 1 bps = 0.01%. 10000 bps = 100%.
- Max protocol fee: 5000 bps (50%). Max derivative royalty: 1000 bps (10%).

### Tests

- Every new entry point requires at least one happy-path test
- Every error condition requires a test that asserts the correct error
- Tests go in `lib.rs` under `#[cfg(test)] mod tests`
- Use `env.mock_all_auths()` to skip auth checks in tests
- Use `Address::generate(&env)` for test addresses

## PR Process

1. Fill out the PR template completely
2. Ensure CI is green (fmt, clippy, tests, WASM build)
3. Self-review the diff before requesting review
4. PRs require at least one approval before merge
5. Squash and merge to keep the commit history clean

## Commit Messages

- One line, past active voice
- Example: `added derivative chain tracking to core contract`
- No Co-authored-by lines
- No AI attribution

## Questions

Open an issue with the `question` label if something is unclear.
