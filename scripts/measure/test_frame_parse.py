"""Frame-size script tests; fixtures use objdump's `addr: bytes<TAB>mnemonic operands` and `-r` formats."""
import unittest
from frame_forms import frame_bytes
from frame_parse import copy_count, measure, normalise, split_functions, strip_hash
from frame_sizes import rows

WINDOWS_CHKSTK = """\
0000000000000000 <studyfrog_ui::update::step::h0123456789abcdef>:
   0:\t55 \tpushq\t%rbp
   1:\tb8 00 d8 00 00 \tmovl\t$0xd800, %eax
   6:\te8 00 00 00 00 \tcallq\t0xb <studyfrog_ui::update::step+0xb>
\t\t0000000000000007:  R_X86_64_PLT32\t__chkstk-0x4
   b:\t48 29 c4 \tsubq\t%rax, %rsp
"""

LINUX_DIRECT = """\
0000000000000000 <studyfrog_ui::app::small::h89abcdef01234567>:
   0:\t55 \tpushq\t%rbp
   1:\t48 81 ec 30 01 00 00 \tsubq\t$0x130, %rsp
   8:\t48 8b 04 24 \tmovq\t(%rsp), %rax
"""

LINUX_PROBESTACK = """\
0000000000000000 <studyfrog_ui::app::probe::h0011223344556677>:
   0:\t55 \tpushq\t%rbp
   1:\tb8 00 20 00 00 \tmovl\t$0x2000, %eax
   6:\te8 00 00 00 00 \tcall\t__rust_probestack
   b:\t48 29 c4 \tsubq\t%rax, %rsp
"""

INLINE_LEA = """\
0000000000000000 <studyfrog_ui::app::inline::h8899aabbccddeeff>:
   0:\t55 \tpushq\t%rbp
   1:\t4c 8d 9c 24 00 e0 ff ff \tleaq\t-0x2000(%rsp), %r11
   9:\t48 81 ec 00 10 00 00 \tsubq\t$0x1000, %rsp
  10:\t48 83 0c 24 00 \torq\t$0x0, (%rsp)
"""

UNROLLED = """\
0000000000000000 <studyfrog_ui::update::unrolled::h2233445566778899>:
   0:\t48 81 ec 00 10 00 00 \tsubq\t$0x1000, %rsp
   7:\t48 c7 04 24 00 00 00 00 \tmovq\t$0x0, (%rsp)
   f:\t48 81 ec 00 10 00 00 \tsubq\t$0x1000, %rsp
  16:\t48 c7 04 24 00 00 00 00 \tmovq\t$0x0, (%rsp)
  1e:\t48 81 ec 78 06 00 00 \tsubq\t$0x678, %rsp
  25:\t48 89 54 24 20 \tmovq\t%rdx, 0x20(%rsp)
"""

LOOP = """\
0000000000000000 <studyfrog_ui::update::looped::h0a0b0c0d0e0f1011>:
   0:\t49 89 e3 \tmovq\t%rsp, %r11
   3:\t49 81 eb 00 30 01 00 \tsubq\t$0x13000, %r11
   a:\t48 81 ec 00 10 00 00 \tsubq\t$0x1000, %rsp
  11:\t48 c7 04 24 00 00 00 00 \tmovq\t$0x0, (%rsp)
  19:\t4c 39 dc \tcmpq\t%r11, %rsp
  1c:\t75 ec \tjne\t0xa <studyfrog_ui::update::looped+0xa>
  1e:\t48 81 ec 68 0d 00 00 \tsubq\t$0xd68, %rsp
"""

NO_PROLOGUE = """\
0000000000000000 <studyfrog_ui::app::leaf::h1111111111111111>:
   0:\t48 89 f8 \tmovq\t%rdi, %rax
   3:\tc3 \tretq
"""

COPIES = """\
0000000000000000 <studyfrog_ui::app::copy::h2222222222222222>:
   0:\t48 81 ec 40 00 00 00 \tsubq\t$0x40, %rsp
   7:\te8 00 00 00 00 \tcallq\t0xc <studyfrog_ui::app::copy+0xc>
\t\t0000000000000008:  R_X86_64_PLT32\tmemcpy-0x4
  12:\t48 8b 05 00 00 00 00 \tmovq\t(%rip), %rax
\t\t0000000000000015:  R_X86_64_GOTPCREL\tmemmove-0x4
  1d:\te8 00 00 00 00 \tcallq\t0x22 <studyfrog_ui::app::copy+0x22>
\t\t000000000000001e:  R_X86_64_PLT32\tcore::ptr::drop_in_place-0x4
"""


def table_of(text):
    return measure(text.splitlines(keepends=True))


def body_of(text):
    (_, body, _), = split_functions(text.splitlines(keepends=True))
    return body


class FrameFormTests(unittest.TestCase):
    def test_windows_chkstk_form_reads_movl_immediate(self):
        self.assertEqual(frame_bytes(body_of(WINDOWS_CHKSTK)), 0xD800)

    def test_linux_direct_sub_form(self):
        self.assertEqual(frame_bytes(body_of(LINUX_DIRECT)), 0x130)

    def test_linux_probestack_form(self):
        self.assertEqual(frame_bytes(body_of(LINUX_PROBESTACK)), 0x2000)

    def test_linux_inline_lea_form(self):
        self.assertEqual(frame_bytes(body_of(INLINE_LEA)), 0x2000)

    def test_linux_unrolled_probe_sums_the_chain(self):
        self.assertEqual(frame_bytes(body_of(UNROLLED)), 0x2000 + 0x678)

    def test_linux_loop_form_adds_the_tail_after_jne(self):
        self.assertEqual(frame_bytes(body_of(LOOP)), 0x13000 + 0xD68)

    def test_no_prologue_gives_none_and_is_left_out(self):
        self.assertIsNone(frame_bytes(body_of(NO_PROLOGUE)))
        self.assertEqual(table_of(NO_PROLOGUE), {})


class NameAndCopyTests(unittest.TestCase):
    def test_hash_suffix_is_stripped(self):
        self.assertEqual(strip_hash("studyfrog_ui::update::step::h0123456789abcdef"),
                         "studyfrog_ui::update::step")

    def test_name_without_hash_is_unchanged(self):
        self.assertEqual(strip_hash("core::fmt::write"), "core::fmt::write")

    def test_table_keys_have_no_hash(self):
        self.assertIn("studyfrog_ui::update::step", table_of(WINDOWS_CHKSTK))

    def test_copy_count_counts_memcpy_and_memmove_relocations(self):
        self.assertEqual(table_of(COPIES)["studyfrog_ui::app::copy"], (0x40, 2))

    def test_coff_relocation_names_count_too(self):
        text = COPIES.replace("R_X86_64_PLT32", "IMAGE_REL_AMD64_REL32")
        self.assertEqual(table_of(text)["studyfrog_ui::app::copy"], (0x40, 2))

    def test_copy_count_ignores_other_targets(self):
        (_, _, targets), = split_functions(COPIES.splitlines(keepends=True))
        self.assertEqual(copy_count(targets), 2)

    def test_normalise_drops_comment_and_tabs(self):
        self.assertEqual(normalise("subq\t$0x10, %rsp  # frame"), "subq $0x10, %rsp")


class MeasureTests(unittest.TestCase):
    def test_repeated_symbol_keeps_largest_frame(self):
        table = table_of(LINUX_DIRECT + LINUX_DIRECT.replace("0x130", "0x40"))
        self.assertEqual(table["studyfrog_ui::app::small"], (0x130, 0))

    def test_rows_filter_and_sort_largest_first(self):
        table = table_of(LINUX_DIRECT + UNROLLED + LOOP)
        picked = rows(table, "update::")
        names = [n for _, _, n in picked]
        self.assertEqual(names, ["studyfrog_ui::update::looped", "studyfrog_ui::update::unrolled"])


if __name__ == "__main__":
    unittest.main()
