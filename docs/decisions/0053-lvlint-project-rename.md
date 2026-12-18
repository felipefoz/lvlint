# LVLint project rename

- Status: Accepted
- Date: 2026-12-18

## Context

The project name **WireLint** suggested a narrower focus on block-diagram
wiring than the tool's analysis of LabVIEW VIs, controls, projects, libraries,
and classes. A short `lv`-prefixed name also fits alongside the related `lvfmt`
tool.

## Decisions

- Rename the project-facing name to **LVLint** and use `lvlint` for the Cargo
  package, primary executable, package/install names, and generated report
  identity.
- Use `#lvlint-ignore` for new ignore labels and continue recognizing
  `#wirelint-ignore` in existing saved diagrams.
- Do not retain `wirelint` as a compatibility executable; use only `lvlint`.
- Keep the GitHub repository URL unchanged while its repository path remains
  `felipefoz/wire-lint`.
- Preserve older decision records and changelog entries as historical records.

## Alternatives

- Keep WireLint: this would preserve existing naming but retain the mismatch
  between the product name and the tool's broader LabVIEW analysis.
- Use `lv-lint`: the word boundary improves readability, but is less compact
  beside `lvfmt`.
- Retain the old executable name as a compatibility alias: few users depend
  on it, so keeping a second executable would add packaging complexity without
  enough migration benefit.

## Consequences

- Documentation, configuration template names, package names, report metadata,
  and suppression examples use LVLint/`lvlint`.
- Existing scripts invoking `wirelint` must switch to `lvlint`.
- New ignore labels use `#lvlint-ignore`; existing `#wirelint-ignore` labels
  remain valid.
- GitLab analyzer/scanner identifiers, the custom vulnerability identifier,
  and the SARIF partial fingerprint key change to LVLint identifiers. Consumers
  that key history on those identifiers may treat the next report as a new
  scanner or fingerprint series.
