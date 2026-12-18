# Third-party notices

WireLint uses the shared [`lv-file-format`](https://github.com/labview-package-manager/lv-file-format)
crate for LabVIEW file-format parsing. The crate's
[third-party notices](https://github.com/labview-package-manager/lv-file-format/blob/392c1490244cd8018283914bb8bb3b5386f22849/THIRD_PARTY_NOTICES.md)
record the format references, licenses, and research behind its readers and
writers. The crate is MIT licensed; see its
[license](https://github.com/labview-package-manager/lv-file-format/blob/392c1490244cd8018283914bb8bb3b5386f22849/LICENSE).

WireLint's own rules apply policy to the parsed data. Its source-level
interpretations are recorded in the relevant decision records. WireLint does
not copy third-party implementation code or substantial text. Its test inputs
are synthetic or project-created LabVIEW files; external fixture corpora were
checked read-only during development.

## WireLint-specific format material

WireLint maintains the connector-pane pattern name and terminal-count table
itself. It reproduces only names and counts from labview-mcp's
[`connector-pane-patterns.tsv`](https://github.com/Zuehlke/labview-mcp/blob/main/docs/connector-pane-patterns.tsv)
and [`connector-pane-typecodes.tsv`](https://github.com/Zuehlke/labview-mcp/blob/main/docs/connector-pane-typecodes.tsv);
it does not include their slot geometry or sample VI names. See
[decision 0024](docs/decisions/0024-connector-pane-pattern-rule.md).

## Rust dependencies

See [Cargo.toml](Cargo.toml) for WireLint's Rust dependencies.
