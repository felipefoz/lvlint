# Rule and format documentation boundary

- Status: Accepted
- Date: 2026-12-21

## Context

The rule guides explain both LVLint's behavior and the LabVIEW saved-file
layouts used to derive facts. The format reader now lives in a separate
repository, where an interactive atlas already documents many of those
structures. Duplicating layout details in rule guides makes both harder to
maintain. The atlas is generated locally and is not published as a website.

## Decision

- Keep rule purpose, configuration, defaults, applicability, findings,
  remediation, coverage limits, and analysis-error behavior in LVLint.
- Maintain reusable structures, offsets, masks, record relationships,
  decoding details, and format evidence in the
  [format repository](https://github.com/labview-package-manager/lv-file-format).
  Add them to the atlas definitions and link rule guides to the format
  documentation's general entry point, rather than individual structures.
- Keep policy and format coverage distinct: a format reader's capabilities do
  not imply that every rule uses them.
- Preserve historical decisions and attribution instead of rewriting their
  research or removing evidence. Update the atlas and notices as appropriate
  when their underlying contracts change.

## Alternatives and consequences

- **Keep all details in both projects:** convenient locally, but creates two
  independently maintained format descriptions.
- **Add a separate browsable format reference:** convenient without generating
  the atlas, but duplicates its definitions and creates another maintenance
  obligation.
- **Link directly to individual atlas entries:** more precise, but couples the
  rule guides to navigation details that may change.
- **Remove format details without a replacement:** shorter guides, but loses
  a useful explanation and its evidence.

Readers can browse the atlas definitions on GitHub or generate the atlas
locally. Its general documentation entry point remains stable when individual
structures or navigation change.
