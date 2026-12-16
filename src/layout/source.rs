//! Optional source ranges for LaTeX layout.
use super::{layout_impl, BoxItem, LayoutBox, RenderOptions};
use crate::ir::Node;
use crate::{DisplayList, Error, FontFace, Span};
use std::ops::Range;

/// A source expression and the consecutive drawing primitives it produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourcePart {
    /// UTF-8 byte range in the original LaTeX expression.
    pub span: Span,
    /// Display order, counting each glyph, rectangle or path as one primitive.
    /// A merged run of three glyphs contributes three consecutive indices.
    pub primitives: Range<usize>,
}

/// Typesets LaTeX with source ranges for selecting parts of the display list.
///
/// Children precede their enclosing expressions. A fraction includes its
/// rule. Transparent styles can share a box with their content, in which
/// case the more specific source wins. A text command is a single part.
/// Inspect the returned display list's diagnostics for degraded output.
///
/// # Errors
///
/// Returns a parse or layout error on invalid input or exceeded limits.
pub fn layout_latex(
    input: &str,
    font: &FontFace<'_>,
    options: &RenderOptions,
) -> Result<(DisplayList, Vec<SourcePart>), Error> {
    let formula = crate::latex::parse_latex(input)?;
    let mut parts = Vec::new();
    let list = layout_impl(&formula, font, &[], options, |root| {
        collect(root, 0, &mut parts);
    })?;
    Ok((list, parts))
}

// A second walk is only needed for callers requesting the mapping. Following
// box order keeps the indices independent of glyph run coalescing.
fn collect(b: &LayoutBox, start: usize, parts: &mut Vec<SourcePart>) -> usize {
    let mut end = start;
    for item in &b.items {
        match item {
            BoxItem::SubBox { inner, .. } => end = collect(inner, end, parts),
            _ => end += 1,
        }
    }
    if end > start && !b.source.is_empty() {
        parts.push(SourcePart {
            span: Span::new(b.source.start as usize, b.source.end as usize),
            primitives: start..end,
        });
    }
    end
}

pub(super) fn mark(mut b: LayoutBox, node: &Node) -> LayoutBox {
    if !b.source.is_empty() {
        return b;
    }
    let span = match node {
        Node::Row(_) => None,
        Node::Operator(op) => op.span,
        Node::Ident { span, .. }
        | Node::Number { span, .. }
        | Node::Text { span, .. }
        | Node::Fraction { span, .. }
        | Node::Radical { span, .. }
        | Node::Scripts { span, .. }
        | Node::Fenced { span, .. }
        | Node::Table { span, .. }
        | Node::Space { span, .. }
        | Node::Phantom { span, .. }
        | Node::Styled { span, .. }
        | Node::Background { span, .. }
        | Node::Accent { span, .. }
        | Node::StretchyOp { span, .. }
        | Node::Enclose { span, .. }
        | Node::Padded { span, .. }
        | Node::Multiscripts { span, .. } => *span,
    };
    if let Some(span) = span {
        b.source = span.start as u32..span.end as u32;
    }
    b
}
