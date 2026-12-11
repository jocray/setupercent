# Contributing to setupercent

Thanks for taking the time to make **setupercent** better — an open-source Windows utility by **JOCRAY Lab**. Whether it's a bug report, a suggestion, or a pull request — every contribution counts.

## How You Can Help

- **Report bugs:** Open a new issue using the [bug report template](.github/ISSUE_TEMPLATE/bug_report.md). The more details you provide, the faster it can be fixed. Please include:
  - Windows version
  - setupercent version (shown in the title bar)
  - The device model that is affected
- **Suggest features:** Use the [feature request template](.github/ISSUE_TEMPLATE/feature_request.md). Describe the problem you want solved, not just the solution — it leaves room for better ideas.
- **Submit Pull Requests:** Fix bugs, add translations, or refactor polling logic.

## Project Principles

1. **Zero-dependency and lightweight:** The binary stays around 2 MB. No WebView, no frameworks, no unnecessary crates.
2. **Native Windows integration:** Tray, notifications, registry autostart — all via Win32 APIs, no third-party wrappers where avoidable.
3. **Bilingual parity:** Every user-facing string must be added to both the English and Russian dictionaries.

## Technical Setup

1. Fork the repository and create a branch from `main`.
2. Keep the change focused. One logical change per pull request.
3. Match the existing code style. The project uses standard Rust formatting:

```bash
cargo fmt
cargo clippy -- -D warnings
```

4. Make sure everything builds:

```bash
cargo build --release
```

The resulting binary is at `target/release/setupercent.exe`.

5. Write a clear pull request title and describe what was changed and why.

## Commit Messages

Short, imperative, present tense — for example, `fix tray icon flicker`, `add Russian translation`, `refactor battery polling`.

## License

By contributing, you agree that your contributions are released under the same [MIT License](LICENSE) that covers the project.