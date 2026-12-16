/*
 * Author: Adilson C. Rafael (adilson889)
 * Date: 2026-12-14
 *
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

package nativelayout.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

/** HTML tags that reuse what already exists: section tags, text tags, <hr>, <ol>, <dl>. */
class HtmlTagsTest {
    private fun build(html: String) = LayoutEngine.build(html).root

    private fun errorOf(html: String): String {
        try {
            LayoutEngine.build(html)
        } catch (e: NativeLayoutError) {
            return e.message
        }
        fail("expected an error")
        return ""
    }

    private fun kids(n: Native): List<Native> = (n as NativeBox).children

    @Test
    fun sectionTagsAreContainersLikeDiv() {
        for (tag in listOf(
            "main", "section", "article", "aside", "nav", "hgroup", "figure", "search", "address",
            "blockquote", "dl"
        )) {
            val first = kids(build("<div><$tag><p>x</p><p>y</p></$tag></div>"))[0]
            assertTrue(tag, first is NativeBox)
            assertTrue(tag, kids(first)[0] is NativeText)
        }
    }

    @Test
    fun textTagsInsideATextKeepTheirLook() {
        val root = build(
            "<div><p>.</p><p>a <strong>b</strong> <em>c</em> <s>d</s> <ins>e</ins> <small>f</small></p></div>"
        )
        val spans = (kids(root)[1] as NativeText).spans.associateBy { it.text }
        assertTrue(spans.getValue("b").bold)
        assertTrue(spans.getValue("c").italic)
        assertTrue(spans.getValue("d").strike)
        assertTrue(spans.getValue("e").underline)
        assertFalse(spans.getValue("a ").bold)
    }

    @Test
    fun aTextTagAloneIsAText() {
        val root = build("<div><p>.</p><strong>Total</strong></div>")
        assertTrue((kids(root)[1] as NativeText).spans[0].bold)
    }

    @Test
    fun aTextTagWithAnIdKeepsItsId() {
        val root = build("<div><p>a</p><strong id=\"t\">Total</strong></div>")
        assertEquals("t", kids(root)[1].id)
    }

    @Test
    fun headingsH4H5H6AreBold() {
        for (tag in listOf("h4", "h5", "h6")) {
            val root = build("<div><p>.</p><$tag>x</$tag></div>")
            assertTrue(tag, (kids(root)[1] as NativeText).spans[0].bold)
        }
    }

    @Test
    fun hrIsAThinBox() {
        val hr = kids(build("<div><hr></div>"))[0]
        assertTrue(hr is NativeBox)
        assertTrue(kids(hr).isEmpty())
    }

    private fun markers(n: Native) = (n as NativeList).items.map { it.marker }

    @Test
    fun olNumbersItsItems() {
        assertEquals(listOf("1.", "2."), markers(kids(build("<div><ol><li>a</li><li>b</li></ol></div>"))[0]))
    }

    @Test
    fun olStart() {
        val root = build("<div><ol start=\"5\"><li>a</li><li>b</li></ol></div>")
        assertEquals(listOf("5.", "6."), markers(kids(root)[0]))
    }

    @Test
    fun olStartMustBeANumber() {
        assertTrue(errorOf("<div><ol start=\"x\"><li>a</li></ol></div>").contains("'start' must be a whole number"))
    }

    @Test
    fun ulKeepsItsBullet() {
        assertEquals(listOf("•"), markers(kids(build("<div><ul><li>a</li></ul></div>"))[0]))
    }

    @Test
    fun olOnlyTakesLi() {
        assertTrue(errorOf("<div><ol><p>x</p></ol></div>").contains("<ol> can only contain <li>, found <p>"))
    }

    @Test
    fun liOutsideAListIsAnError() {
        assertTrue(errorOf("<div><li>x</li></div>").contains("<li> can only be inside <ul> or <ol>"))
    }

    @Test
    fun aTagOutsideTheListIsStillAnError() {
        assertTrue(errorOf("<div><table></table></div>").contains("tag 'table' is not supported"))
    }
}
