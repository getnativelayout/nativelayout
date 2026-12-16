//! HTML tags that reuse what already exists: section tags, text tags, `<hr>`, `<ol>`, `<dl>`
//! (mirrors `test_html_tags.py` and `HtmlTagsTest.kt`).

use std::collections::HashMap;

use nativelayout::layout_engine;
use nativelayout::tree::*;

fn build(html: &str) -> Native {
    layout_engine::build(html, 1, &HashMap::new()).unwrap().root
}

fn error_of(html: &str) -> String {
    match layout_engine::build(html, 1, &HashMap::new()) {
        Ok(_) => panic!("expected an error"),
        Err(e) => e.message,
    }
}

fn children(n: &Native) -> &Vec<Native> {
    match &n.kind {
        NativeKind::Box(b) => &b.children,
        _ => panic!("expected a box, got {}", n.kind_name()),
    }
}

fn spans(n: &Native) -> &Vec<Span> {
    match &n.kind {
        NativeKind::Text { spans } => spans,
        _ => panic!("expected a text, got {}", n.kind_name()),
    }
}

#[test]
fn section_tags_are_containers_like_div() {
    for tag in ["main", "section", "article", "aside", "nav", "hgroup", "figure", "search", "address", "blockquote", "dl"] {
        let root = build(&format!("<div><{0}><p>x</p><p>y</p></{0}></div>", tag));
        let first = &children(&root)[0];
        assert!(matches!(first.kind, NativeKind::Box(_)), "{}", tag);
        assert!(matches!(children(first)[0].kind, NativeKind::Text { .. }), "{}", tag);
    }
}

#[test]
fn text_tags_inside_a_text_keep_their_look() {
    let root = build("<div><p>.</p><p>a <strong>b</strong> <em>c</em> <s>d</s> <ins>e</ins> <small>f</small></p></div>");
    let all = spans(&children(&root)[1]);
    let get = |t: &str| all.iter().find(|s| s.text == t).unwrap();
    assert!(get("b").bold);
    assert!(get("c").italic);
    assert!(get("d").strike);
    assert!(get("e").underline);
    assert!(!get("a ").bold);
}

#[test]
fn a_text_tag_alone_is_a_text() {
    let root = build("<div><p>.</p><strong>Total</strong></div>");
    assert!(spans(&children(&root)[1])[0].bold);
}

#[test]
fn a_text_tag_with_an_id_keeps_its_id() {
    let root = build("<div><p>a</p><strong id=\"t\">Total</strong></div>");
    assert_eq!(children(&root)[1].id.as_deref(), Some("t"));
}

#[test]
fn headings_h4_h5_h6_are_bold() {
    for tag in ["h4", "h5", "h6"] {
        let root = build(&format!("<div><p>.</p><{0}>x</{0}></div>", tag));
        assert!(spans(&children(&root)[1])[0].bold, "{}", tag);
    }
}

#[test]
fn hr_is_a_thin_box() {
    let root = build("<div><hr></div>");
    let hr = &children(&root)[0];
    assert!(matches!(hr.kind, NativeKind::Box(_)));
    assert!(children(hr).is_empty());
}

fn markers(n: &Native) -> Vec<String> {
    match &n.kind {
        NativeKind::List { items } => items
            .iter()
            .map(|i| match &i.kind {
                NativeKind::Item { marker, .. } => marker.clone(),
                _ => panic!("expected an item"),
            })
            .collect(),
        _ => panic!("expected a list"),
    }
}

#[test]
fn ol_numbers_its_items() {
    let root = build("<div><ol><li>a</li><li>b</li></ol></div>");
    assert_eq!(markers(&children(&root)[0]), vec!["1.", "2."]);
}

#[test]
fn ol_start() {
    let root = build("<div><ol start=\"5\"><li>a</li><li>b</li></ol></div>");
    assert_eq!(markers(&children(&root)[0]), vec!["5.", "6."]);
}

#[test]
fn ol_start_must_be_a_number() {
    assert!(error_of("<div><ol start=\"x\"><li>a</li></ol></div>").contains("'start' must be a whole number"));
}

#[test]
fn ul_keeps_its_bullet() {
    let root = build("<div><ul><li>a</li></ul></div>");
    assert_eq!(markers(&children(&root)[0]), vec!["\u{2022}"]);
}

#[test]
fn ol_only_takes_li() {
    assert!(error_of("<div><ol><p>x</p></ol></div>").contains("<ol> can only contain <li>, found <p>"));
}

#[test]
fn li_outside_a_list_is_an_error() {
    assert!(error_of("<div><li>x</li></div>").contains("<li> can only be inside <ul> or <ol>"));
}

#[test]
fn a_tag_outside_the_list_is_still_an_error() {
    assert!(error_of("<div><table></table></div>").contains("tag 'table' is not supported"));
}
