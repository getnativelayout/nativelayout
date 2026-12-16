# nativelayout - Specification: The body

[Index](../../SPEC.md) | Previous: [Style](style.md) | Next: [Lists](lists.md)

---

## 5. Body

### 5.1 Tags

| Tag | Native component |
|---|---|
| `div` | container |
| `span`, `p`, `h1` to `h6` | text |
| `strong`, `b`, `em`, `i`, `s`, `del`, `strike`, `ins`, `u`, `small`, `sub`, `sup`, `mark`, `abbr`, `dfn`, `cite`, `var`, `code`, `kbd`, `samp`, `q`, `time`, `data`, `output` | text with a default look (section 5.1.1); like `span`, it can sit inside a text |
| `figcaption`, `dt`, `dd` | text |
| `main`, `section`, `article`, `aside`, `nav`, `hgroup`, `figure`, `search`, `address`, `blockquote`, `dl` | container, like `div` |
| `button` | button (text only) |
| `input` (`text`, `password`, `number`, `checkbox`) | field or checkbox |
| `textarea` | multi-line field |
| `img` | image, or a built-in icon (section 5.9) |
| `ul`, `ol`, `li` | list; each `li` gets a bullet (`ul`) or a number (`ol`, from `start`, 1 by default) |
| `hr` | divider line, one pixel high |
| `fieldset`, `legend` | bordered group with a title (section 5.5) |
| `dialog` | layer over the screen: dialog or sheet (section 5.4) |
| `header` | bar fixed at the top of the screen (section 5.8) |
| `footer` | region fixed outside the scroll, at the bottom by default (section 5.10) |
| `include` | a component written in another `.nl` file (section 5.6) |

A tag outside this list is an error.

#### 5.1.1 Default look of the new tags

The tags that reuse `span`, `p` or `div` only add a default look. Any `style` or CSS rule on the tag still wins.

| Tag | Look |
|---|---|
| `strong`, `b`, `mark` | bold |
| `em`, `i`, `dfn`, `cite`, `var`, `address` | italic |
| `s`, `del`, `strike` | strikethrough |
| `ins`, `u` | underline |
| `small` | font size 0.8rem |
| `sub`, `sup` | font size 0.75rem (no raised or lowered baseline in v1) |
| `h4`, `h5`, `h6` | bold, 1rem, 0.83rem and 0.67rem |
| `figcaption` | 0.875rem |
| `dt` | bold |
| `dd` | indented 1.5rem |
| `blockquote` | indented 1rem |
| `hr` | gray line, 1px high |
| `abbr`, `code`, `kbd`, `samp`, `q`, `time`, `data`, `output` | no default look yet (no monospace font and no quotation marks in v1) |

A tag with an `id` or a `class` is its own text, as a `span` with an `id` is.

The whole screen scrolls: the root sits in one vertical scroll container. A long list scrolls the screen (for very long lists, see `virtual` in section 5.3). A bar pinned outside the scroll is a `<header>` or a `<footer>`.

### 5.2 Attributes

| Attribute | Meaning |
|---|---|
| `id` | unique name; links the element to the program |
| `class` | style group, and also a group for the program |
| `style` | inline style |
| `placeholder` | hint of a field |
| `type` | type of an `input` |
| `value` | initial text of a field |
| `checked` | initial state of a checkbox |
| `disabled`, `readonly` | blocks the element; on a `fieldset`, blocks everything inside it (section 5.5) |
| `src`, `alt` | image: a `data:` URI, a built-in icon `icon:name` (section 5.9) or a name resolved by the host; no network in v1 |
| `rows` | lines of a `textarea` |
| `key` | stable name of an item among its siblings (section 5.3) |
| `virtual` | marks a container as a long list (section 5.3) |

- `checked`, `disabled` and `readonly` count when present, whatever their text. With a value (`checked="{done}"`) the attribute is written only when the value is `true`.
- `id` and `class` cannot have a value: `id="{x}"` is an error. A class changes with `if` and `else`, writing each variant in full.
- An `id` is unique in the screen. Inside a `for` an `id` names one element per item (section 5.7).
- `virtual` counts when present, whatever its text.
- `key` accepts values: `key="{task.id}"`.
- A tap on an element that has an `id` or a class wakes the program (section 9).

---

[Index](../../SPEC.md) | Previous: [Style](style.md) | Next: [Lists](lists.md)

License: [CC BY-SA 4.0](../../LICENSE-SPEC). Copyright (c) 2026 Adilson C. Rafael.
