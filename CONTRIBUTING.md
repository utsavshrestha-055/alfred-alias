# Contributing

Thanks for helping improve alfred-alias. Open an issue for a substantial change, then send a focused pull request.

## Development

1. Install a stable Rust toolchain (1.85 or newer).
2. Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test`.
3. Include tests for behavior changes and describe the operating systems you checked.

Use conventional commit subjects (`feat:`, `fix:`, `docs:`, `chore:`). Releases use Semantic Versioning. `git-cliff` can draft the changelog from these commits; review and edit the generated text before release.
