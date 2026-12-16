#![cfg(feature = "source-map")]

use mathrax::{layout_latex, render, DisplayItem, FontFace, MathInput, RenderOptions, SourcePart};

fn parts(src: &str) -> Vec<SourcePart> {
    let font =
        FontFace::from_slice(include_bytes!("../assets/fonts/NewCMMath-Book.otf"), 0).unwrap();
    let options = RenderOptions::default();
    let (list, parts) = layout_latex(src, &font, &options).unwrap();
    assert_eq!(
        list,
        render(MathInput::Latex(src), &font, &options).unwrap()
    );
    let count = list
        .items
        .iter()
        .map(|item| match item {
            DisplayItem::GlyphRun { glyphs, .. } => glyphs.len(),
            _ => 1,
        })
        .sum::<usize>();
    assert!(parts
        .iter()
        .all(|p| p.primitives.end <= count && src.get(p.span.start..p.span.end).is_some()));
    assert!((0..count).all(|i| parts.iter().any(|p| p.primitives.contains(&i))));
    parts
}

#[test]
fn terms_include_scripts_without_trailing_spaces() {
    let src = "a^2 + b^2 = c^2";
    let p = parts(src);
    let term = p
        .iter()
        .find(|p| &src[p.span.start..p.span.end] == "b^2")
        .unwrap();
    assert_eq!(term.primitives, 3..5);
    assert!(p
        .iter()
        .any(|p| p.primitives == (4..5) && p.span.start == 8));
}

#[test]
fn repeated_tokens_and_generated_rule() {
    let src = r"1 + 2 + \cdots + n = \frac{n(n+1)}{2}";
    let p = parts(src);
    let vars: Vec<_> = p
        .iter()
        .filter(|p| &src[p.span.start..p.span.end] == "n")
        .map(|p| (p.span.start, p.primitives.clone()))
        .collect();
    assert_eq!(vars, [(17, 6..7), (27, 8..9), (29, 10..11)]);
    let frac = p.last().unwrap();
    assert_eq!(&src[frac.span.start..frac.span.end], r"\frac{n(n+1)}{2}");
    assert_eq!(frac.primitives, 8..16);
}

#[test]
fn index_and_nested_commands_use_original_byte_offsets() {
    let src = r"α+\sqrt[3]{\frac{x}{y}}";
    let p = parts(src);
    let ranges: Vec<_> = p.iter().map(|p| &src[p.span.start..p.span.end]).collect();
    for s in ["α", "3", "x", "y", r"\frac{x}{y}", r"\sqrt[3]{\frac{x}{y}}"] {
        assert!(ranges.contains(&s), "{ranges:?}");
    }
}

#[test]
fn preserves_authored_colour_and_merged_runs() {
    let src = r"\textcolor{red}{abc}";
    let p = parts(src);
    assert_eq!(p.len(), 4);
    assert_eq!(p[3].primitives, 0..3);
    for (i, part) in p[..3].iter().enumerate() {
        assert_eq!(part.primitives, i..i + 1);
        assert_eq!(&src[part.span.start..part.span.end], &"abc"[i..i + 1]);
    }
}
