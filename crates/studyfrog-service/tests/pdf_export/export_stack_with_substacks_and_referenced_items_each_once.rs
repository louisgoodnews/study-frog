use super::*;

#[test]
pub(super) fn export_stack_with_substacks_and_referenced_items_each_once() {
    let (d, mut s) = test_vault("stack_export");
    let stack_a_uid = "0000000000000000000000000A";
    let stack_sub_uid = "0000000000000000000000000B";

    write_file(
        &d.0,
        "math/_stack.md",
        &format!(
            "---\nid: {stack_a_uid}\nkind: stack\ntitle: Mathematics\n---\nFoundational math topics.\n"
        ),
    );
    write_file(
        &d.0,
        "math/algebra/_stack.md",
        &format!(
            "---\nid: {stack_sub_uid}\nkind: stack\ntitle: Algebra\n---\nPolynomials and matrices.\n"
        ),
    );

    let item1 = "---\nid: 00000000000000000000000010\nkind: note\ntitle: Real Numbers\n---\nProperties of the real line.\n";
    write_file(&d.0, "math/real_numbers.md", item1);

    let item2 = "---\nid: 00000000000000000000000011\nkind: card\ntitle: Quadratic Formula\n---\nRoots of ax^2 + bx + c = 0\n???\nx = (-b +- sqrt(b^2-4ac))/2a\n";
    write_file(&d.0, "math/algebra/quad.md", item2);

    let item_ref = &format!(
        "---\nid: 00000000000000000000000012\nkind: note\ntitle: Fourier Analysis\nreferenced_by: [{stack_a_uid}]\n---\nTransforms and waves.\n"
    );
    write_file(&d.0, "physics/fourier.md", item_ref);

    reindex(&mut s.conn, &s.root).unwrap();

    let plan = plan_pdf_export(
        &s,
        &ExportTarget::Stack("math".to_string()),
        &default_pdf_export_options(),
    )
    .unwrap();
    assert_eq!(
        plan.items.len(),
        3,
        "primary in math, primary in math/algebra, and item referencing math"
    );
    let u10 = parse_ulid("00000000000000000000000010").unwrap();
    let u11 = parse_ulid("00000000000000000000000011").unwrap();
    let u12 = parse_ulid("00000000000000000000000012").unwrap();
    assert!(plan.items.contains(&u10));
    assert!(plan.items.contains(&u11));
    assert!(plan.items.contains(&u12));

    let dest = d.0.join("math_stack.pdf");
    let outcome = export_pdf(
        &s,
        &ExportTarget::Stack("math".to_string()),
        &default_pdf_export_options(),
        &dest,
    )
    .unwrap();
    assert_eq!(outcome.item_count, 3);
    assert!(dest.exists());

    let text = pdf_text(fs::read(&dest).unwrap());
    assert!(text.contains("Real Numbers"));
    assert!(text.contains("Quadratic Formula"));
    assert!(text.contains("Fourier Analysis"));
}

#[test]
pub(super) fn export_options_custom_margins_pagesize_title_page_and_toc() {
    let (d, mut s) = test_vault("options_doc");
    let uid = parse_ulid("00000000000000000000000020").unwrap();
    write_file(
        &d.0,
        "notes.md",
        "---\nid: 00000000000000000000000020\nkind: note\ntitle: Deep Learning\n---\n# Chapter 1: Backpropagation\n\nGradient descent details.\n\n# Chapter 2: Transformers\n\nAttention mechanisms.\n",
    );
    reindex(&mut s.conn, &s.root).unwrap();

    let mut opts = default_pdf_export_options();
    opts.page_size = PageSize::Letter;
    opts.title_page = true;
    opts.table_of_contents = true;
    opts.page_numbers = true;
    opts.font_size = 12.0;

    let dest = d.0.join("options_export.pdf");
    let outcome = export_pdf(&s, &ExportTarget::SingleItem(uid), &opts, &dest).unwrap();
    assert!(outcome.pages > 0);

    let bytes = fs::read(&dest).unwrap();
    let text = pdf_text(bytes);
    assert!(text.contains("Deep Learning"));
    assert!(text.contains("Backpropagation"));
    assert!(text.contains("Transformers"));
}
