# Agent instructions

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for tests, pre-commit checks,
platform compatibility, design decisions, and commit messages. Verify behavior
against the source and user documentation.

## Code style and scope

- Follow existing Rust style.
- Add concise module-level documentation and function doc comments that explain purpose, contracts, relevant errors, and invariants without restating obvious code.
- Avoid adding dependencies unless they are needed; explain why when you do.
- Keep a module's unit tests in that same source file, in an inline `#[cfg(test)] mod tests { ... }` block, as the codebase already does throughout. Do not split tests out into a sibling `tests.rs` file or `tests/` directory next to the module they test, and do not otherwise split a file's content into a same-named sibling directory (e.g. turning `foo.rs` into `foo.rs` plus a `foo/` directory) unless the module is genuinely large enough to need submodules and that split already exists in the surrounding code.

## Rules, tests, and fixtures

- Add one or more representative fixtures in `tests/fixtures/quality/<rule-id>/` or `tests/fixtures/sast/<rule-id>/` for every new rule, including any configuration needed to exercise it.
- Update the rule's user documentation, `docs/lvlint.example.yaml`, and `--help` text in the same change as a new or modified rule.

## Platform compatibility

For platform-specific work, also follow
[decision 0002](docs/decisions/0002-windows-linux-compatibility.md).

## CLI behavior

- When CLI behavior changes, update its `--help` text, relevant user documentation, and tests in the same change.
- Use Clap to derive help from CLI definitions; decision records explain rationale, not usage.

## User documentation

- Keep user documentation in `docs/user-guide/`, separate from decision records. Keep the README focused on the overview, quick start, and links to user docs.
- Follow [decision 0048](docs/decisions/0048-user-documentation-format.md) for every user-guide change, including the format-details amendment.
- When a rule, option, command, or report changes, update the overview table, section tables, configuration tables, `docs/lvlint.example.yaml`, and `cli.md` together, and keep documented defaults aligned with the implementation.
