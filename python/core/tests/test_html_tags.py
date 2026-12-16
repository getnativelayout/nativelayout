"""HTML tags that reuse what already exists: section tags, text tags, <hr>, <ol>, <dl>
(mirrors HtmlTagsTest.kt and the `html_tags` tests of the Rust core)."""
import unittest

from nativelayout.core import (LayoutEngine, NativeBox, NativeItem, NativeLayoutError, NativeList,
                               NativeText)


def build(html: str):
    return LayoutEngine.build(html).root


def error_of(html: str) -> str:
    try:
        LayoutEngine.build(html)
    except NativeLayoutError as e:
        return str(e)
    raise AssertionError("expected an error")


class HtmlTagsTest(unittest.TestCase):
    def test_section_tags_are_containers_like_div(self):
        for tag in ("main", "section", "article", "aside", "nav", "hgroup", "figure", "search", "address",
                    "blockquote", "dl"):
            root = build(f"<div><{tag}><p>x</p><p>y</p></{tag}></div>")
            self.assertIsInstance(root.children[0], NativeBox, tag)
            self.assertIsInstance(root.children[0].children[0], NativeText, tag)

    def test_text_tags_inside_a_text_keep_their_look(self):
        root = build("<div><p>.</p><p>a <strong>b</strong> <em>c</em> <s>d</s> <ins>e</ins> <small>f</small></p></div>")
        spans = {s.text: s for s in root.children[1].spans}
        self.assertTrue(spans["b"].bold)
        self.assertTrue(spans["c"].italic)
        self.assertTrue(spans["d"].strike)
        self.assertTrue(spans["e"].underline)
        self.assertFalse(spans["a "].bold)
        self.assertLess(spans["f"].size.value, 1.0)

    def test_a_text_tag_alone_is_a_text(self):
        root = build("<div><p>.</p><strong>Total</strong></div>")
        node = root.children[1]
        self.assertIsInstance(node, NativeText)
        self.assertTrue(node.spans[0].bold)

    def test_a_text_tag_with_an_id_is_its_own_text(self):
        root = build('<div><p>a</p><strong id="t">Total</strong></div>')
        self.assertEqual(root.children[1].id, "t")

    def test_headings_h4_h5_h6_are_bold(self):
        for tag in ("h4", "h5", "h6"):
            node = build(f"<div><p>.</p><{tag}>x</{tag}></div>").children[1]
            self.assertTrue(node.spans[0].bold, tag)

    def test_hr_is_a_thin_box(self):
        node = build("<div><hr></div>").children[0]
        self.assertIsInstance(node, NativeBox)
        self.assertEqual(node.children, [])

    def test_ol_numbers_its_items(self):
        node = build("<div><ol><li>a</li><li>b</li></ol></div>").children[0]
        self.assertIsInstance(node, NativeList)
        self.assertEqual([i.marker for i in node.items], ["1.", "2."])

    def test_ol_start(self):
        node = build('<div><ol start="5"><li>a</li><li>b</li></ol></div>').children[0]
        self.assertEqual([i.marker for i in node.items], ["5.", "6."])

    def test_ol_start_must_be_a_number(self):
        self.assertIn("'start' must be a whole number", error_of('<div><ol start="x"><li>a</li></ol></div>'))

    def test_ul_keeps_its_bullet(self):
        node = build("<div><ul><li>a</li></ul></div>").children[0]
        self.assertIsInstance(node.items[0], NativeItem)
        self.assertEqual(node.items[0].marker, "•")

    def test_ol_only_takes_li(self):
        self.assertIn("<ol> can only contain <li>, found <p>", error_of("<div><ol><p>x</p></ol></div>"))

    def test_li_outside_a_list_is_an_error(self):
        self.assertIn("<li> can only be inside <ul> or <ol>", error_of("<div><li>x</li></div>"))

    def test_a_tag_outside_the_list_is_still_an_error(self):
        self.assertIn("tag 'table' is not supported", error_of("<div><table></table></div>"))


if __name__ == "__main__":
    unittest.main()
