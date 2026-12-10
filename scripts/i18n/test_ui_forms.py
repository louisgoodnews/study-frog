import unittest

from ui_forms import count_literals


class MethodFormTests(unittest.TestCase):
    def test_weak_takes_the_text_first(self):
        self.assertEqual(count_literals('ui.weak("Hint")'), 1)

    def test_strong_small_button_link_take_the_text_first(self):
        self.assertEqual(count_literals('ui.strong("a"); ui.small_button("b"); ui.link("c")'), 3)

    def test_collapsing_takes_the_title_first(self):
        self.assertEqual(count_literals('ui.collapsing("Details", |ui| {})'), 1)

    def test_checkbox_takes_the_text_after_the_value(self):
        self.assertEqual(count_literals('ui.checkbox(&mut on, "Title page")'), 1)

    def test_checkbox_text_on_its_own_line(self):
        self.assertEqual(count_literals('ui.checkbox(\n    &mut on,\n    "Page numbers",\n)'), 1)

    def test_checkbox_with_a_nested_call_as_value(self):
        self.assertEqual(count_literals('ui.checkbox(&mut self.opt(x), "Nested")'), 1)

    def test_colored_label_takes_the_text_after_the_colour(self):
        self.assertEqual(count_literals('ui.colored_label(ui.visuals().warn_fg_color, "Careful")'), 1)

    def test_colored_label_with_a_variable_is_not_a_literal(self):
        self.assertEqual(count_literals("ui.colored_label(color, message)"), 0)

    def test_radio_and_toggle_value_take_the_text_after_the_value(self):
        self.assertEqual(count_literals('ui.radio(on, "Advanced"); ui.toggle_value(&mut on, "Show")'), 2)

    def test_radio_value_takes_the_text_third(self):
        self.assertEqual(count_literals('ui.radio_value(&mut mode, Mode::A, "Mode A")'), 1)

    def test_hyperlink_to_takes_the_text_first(self):
        self.assertEqual(count_literals('ui.hyperlink_to("Docs", url)'), 1)


class KitFormTests(unittest.TestCase):
    def test_section_takes_the_title_second(self):
        self.assertEqual(count_literals('kit::section(ui, "Workload ahead");'), 1)

    def test_caption_takes_the_text_second(self):
        self.assertEqual(count_literals('kit::caption(ui, "STACKS");'), 1)

    def test_group_takes_the_title_second(self):
        self.assertEqual(count_literals('kit::group(ui, "Round review", |ui| {});'), 1)

    def test_quiet_and_primary_buttons_take_the_text_second(self):
        self.assertEqual(count_literals('kit::quiet_button(ui, "Hint"); kit::primary_button(ui, "Start")'), 2)

    def test_pill_takes_the_text_second(self):
        self.assertEqual(count_literals('kit::pill(ui, "Due", color);'), 1)

    def test_figure_pill_counts_the_text_but_not_the_widest_sample(self):
        self.assertEqual(count_literals('kit::figure_pill(ui, "Shown", weak, "000.0 s")'), 1)

    def test_stat_counts_the_value_and_the_caption(self):
        self.assertEqual(count_literals('kit::stat(ui, "3", "Reviews")'), 2)

    def test_stat_with_a_formatted_value_counts_the_caption_only(self):
        self.assertEqual(count_literals('kit::stat(ui, &p.reviews.to_string(), "Reviews")'), 1)

    def test_progress_with_text_counts_the_text_and_the_name(self):
        self.assertEqual(count_literals('kit::progress_with_text(ui, 0.4, "40 %", "Sample progress");'), 2)

    def test_kit_path_with_a_crate_prefix(self):
        self.assertEqual(count_literals('crate::view::kit::section(ui, "Title");'), 1)

    def test_helpers_without_text_are_not_counted(self):
        self.assertEqual(count_literals('kit::bar_rows(ui, "stack-priorities", &rows); kit::card_button(ui, &id, f)'), 0)


if __name__ == "__main__":
    unittest.main()
