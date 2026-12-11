//! Saved comment-arrow directives, independent of wire geometry and dataflow.
//!
//! The format crate resolves label arrows to object identities; this module
//! decides which labels are `#wirelint-ignore` directives. An unresolved arrow
//! never becomes a file-wide exception.

use super::directive_rule;
pub use lv_file_format::{ObjectId, SourceHeap};
use lv_file_format::{read_label_arrows, validate_front_panel_targets};
use std::collections::BTreeSet;
use std::io;

/// Exact directive text with a resolved arrow target, or a file-wide scope.
#[derive(Debug)]
pub struct Directive {
    pub text: Vec<u8>,
    pub object: Option<ObjectId>,
}

/// Reads directive labels and validates both ends of each directive arrow.
///
/// Ordinary non-directive comments are inert; every other malformed or
/// ambiguous reference is an error.
pub(in crate::formats) fn parse(bytes: &[u8], heap: SourceHeap) -> io::Result<Vec<Directive>> {
    let arrows = read_label_arrows(bytes, heap, |text| directive_rule(text).is_some())
        .map_err(io::Error::from)?;
    Ok(arrows
        .into_iter()
        .map(|arrow| Directive {
            text: arrow.text,
            object: arrow.object,
        })
        .collect())
}

/// Checks cross-heap terminal references against actual front-panel controls.
pub(in crate::formats) fn validate_panel_targets(
    bytes: &[u8],
    uids: &BTreeSet<i32>,
) -> io::Result<()> {
    validate_front_panel_targets(bytes, uids).map_err(io::Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wirelint_directives_are_selected_and_empty_heaps_have_none() {
        assert!(parse(&[], SourceHeap::Diagram).unwrap().is_empty());
        assert!(parse(&[], SourceHeap::FrontPanel).unwrap().is_empty());
        assert!(parse(&[0xff], SourceHeap::Diagram).is_err());
    }
}
