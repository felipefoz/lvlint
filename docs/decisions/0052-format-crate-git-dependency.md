# Standalone format crate dependency

- Status: Accepted
- Date: 2026-12-18

## Context

The shared `lv-file-format` crate has moved to its own repository, but its
manifest still sets `publish = false`. WireLint needs the crate's format
readers at build time and must remain reproducible across local, CI, and
release builds.

## Decision

- Depend on `lv-file-format` from its GitHub repository at a specific commit.
- Keep the crate's default features disabled for WireLint's runtime dependency;
  enable `md5` only for WireLint's fixture-based development tests.
- Remove the copied crate directory and its workspace membership from WireLint.
- Keep consumer-level integration tests and WireLint-specific format behavior
  in this repository; maintain format implementation, crate tests, notices, and
  atlas documentation in the standalone crate repository.

## Alternatives

- **A sibling-directory path dependency:** it works only for a particular
  checkout layout and would make clean clones and release builds depend on
  extra local setup.
- **A crates.io version:** the upstream crate is not published.
- **A Git dependency tracking a branch:** it can resolve to different source
  over time unless each build is locked; pinning the source in the manifest
  makes the intended dependency revision explicit.

## Consequences

- Update the pinned revision in both dependency declarations when WireLint
  adopts a newer format-crate commit, then review and update `Cargo.lock`.
- Changes to format implementation and its reference documentation belong in
  the standalone repository. WireLint should update its consumer tests when
  adopting API changes.
