# Project identity and VI format references

- Status: Accepted
- Date: 2026-11-16

## Context

The project is an open-source LabVIEW VI static-analysis tool implemented in Rust. It needs a distinct project name and reliable starting references for understanding LabVIEW VI/RSRC binary files.

## Decisions

- Name the project **WireLint**, with the description **Static Analysis for LabVIEW**.
- License the project under the MIT License.
- Describe WireLint as an independent project with a similar purpose to NI's VI Analyzer, and display a clear non-affiliation notice in the README. This clarifies product-level provenance without implying code reuse.
- Keep format-research sources, local reference-clone guidance, and crate-level
  attribution rules in the standalone
  [`lv-file-format` instructions](https://github.com/labview-package-manager/lv-file-format/blob/main/AGENTS.md)
  and [third-party notices](https://github.com/labview-package-manager/lv-file-format/blob/main/THIRD_PARTY_NOTICES.md).
- Keep WireLint-owned interpretations and provenance in its own
  `THIRD_PARTY_NOTICES.md`, linking to the crate's format-level sources. Verify
  the source file's license and preserve required notices if code or substantial
  text is copied or adapted.

## Consequences

- Keep the Cargo package name and project-facing description aligned with WireLint.
- Keep the MIT license text and Cargo license metadata aligned.
- Keep the NI product relationship, non-affiliation, and trademark notice
  visible in the README. Record WireLint-specific attributions in its
  `THIRD_PARTY_NOTICES.md`; format-level research and source licenses belong in
  the crate's notices.
- Future VI-format work in the shared crate follows the crate repository's
  research and attribution instructions. Treat source descriptions as research
  material, not permission to copy code.
- Do not imply code reuse when only listing a source as a reference.
