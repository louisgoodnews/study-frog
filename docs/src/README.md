# Source documentation

One Markdown page per top-level item in the code. The layout mirrors the source tree:

```text
docs/src/<crate>/<module path>/<file>/<kind>_<name>.md
```

For example, `crates/studyfrog-srs/src/sm2.rs` defines `sm2_next`, so its page is
[`studyfrog_srs/sm2/function_sm2_next.md`](studyfrog_srs/sm2/function_sm2_next.md).

Pages follow [docs/templates/item-doc.md](../templates/item-doc.md). The rules are in
[docs/rules/documentation.md](../rules/documentation.md#code-documentation).
`scripts/source/check_source.py` fails when a page is missing.

## Writing pages

`python3 scripts/source/pages.py` writes the missing page of every item that has a `///` comment,
with that comment as its Purpose. It never changes an existing page. Extend a written page by hand
with parameters, returns, errors and an example when the item needs them.

## The baseline

When StudyFrog adopted these checks (DEC-0022), about 2,500 items had neither a `///` comment nor
a page. They are listed in `scripts/source/baseline.txt` and tolerated until fixed. Write the
comment, run `pages.py`, and delete the item's `doc` and `page` entries in the same change. GAP-010
tracks the work.
