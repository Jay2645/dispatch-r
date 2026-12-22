#!/usr/bin/env python3
"""Tests scripts/check-blank-lines.py: pre-commit run blank-lines-tests --all-files"""

import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-blank-lines.py"


class BlankLines(unittest.TestCase):
    def findings(self, source):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lib.rs"
            path.write_text(textwrap.dedent(source), encoding="utf-8")
            command = [sys.executable, str(SCRIPT), str(path)]
            result = subprocess.run(command, capture_output=True, text=True, check=False)
        found = [line.split(":", 2)[1:] for line in result.stdout.splitlines()]
        self.assertEqual(result.returncode, 1 if found else 0, result.stderr)
        return [(int(number), text.strip()) for number, text in found]

    def test_blocks_run_together_with_their_neighbors_are_reported(self):
        source = """\
            fn user_files(shared: &Map) -> Setting {
                let shared_setting = Setting::from(shared);
                if shared_setting.prefix == Some(Prefix::Profile) {
                    return shared_setting;
                }
                let value = shared.get(KEY);
                value.into()
            }
            """
        expected = [(3, "no blank line before this block"), (5, "no blank line after this block")]
        self.assertEqual(self.findings(source), expected)

    def test_blocks_with_blank_lines_or_at_the_edge_of_their_block_pass(self):
        source = """\
            fn user_files(shared: &Map) -> Setting {
                if shared.is_empty() {
                    return Setting::default();
                }

                let shared_setting = Setting::from(shared);

                if shared_setting.prefix == Some(Prefix::Profile) {
                    return shared_setting;
                }

                match shared.get(KEY) {
                    Some(value) => Setting::from(value),
                    None => shared_setting,
                }
            }
            """
        self.assertEqual(self.findings(source), [])

    def test_a_condition_broken_over_lines_is_still_a_block(self):
        source = """\
            fn f(a: u8) {
                let b = 1;
                if a == 1
                    && some_long_function_name(a)
                {
                    g();
                }
                h();
            }
            """
        expected = [(3, "no blank line before this block"), (7, "no blank line after this block")]
        self.assertEqual(self.findings(source), expected)

    def test_a_let_whose_value_is_a_match_is_a_block(self):
        source = """\
            fn f(a: u8) {
                let b = match a {
                    0 => 1,
                    _ => 2,
                };
                h(b);
            }
            """
        self.assertEqual(self.findings(source), [(5, "no blank line after this block")])

    def test_the_last_block_in_an_if_branch_needs_a_blank_line_before_it(self):
        source = """\
            fn f(a: bool, b: bool) {
                if a {
                    g();
                    if b {
                        h();
                    }
                } else {
                    i();
                }
            }
            """
        self.assertEqual(self.findings(source), [(4, "no blank line before this block")])

    def test_a_comment_after_a_bracket_does_not_count_as_a_statement(self):
        source = """\
            fn f(a: u8) { // Opens.
                if a > 1 {
                    g();
                } // Closes.
            }
            """
        self.assertEqual(self.findings(source), [])

    def test_a_condition_with_method_calls_below_it_does_not_end_the_block(self):
        source = """\
            fn f(i: &mut I) {
                if let Some(eof) = opt(eof.map(|raw| Token {
                    raw,
                }))
                .parse_next(i)
                {
                    t.push(eof);
                }
                h();
            }
            """
        self.assertEqual(self.findings(source), [(8, "no blank line after this block")])

    def test_else_does_not_end_the_block(self):
        source = """\
            fn f(a: u8) {
                if a == 0 {
                    g();
                } else {
                    h();
                }
                i();
            }
            """
        self.assertEqual(self.findings(source), [(6, "no blank line after this block")])

    def test_comments_and_attributes_above_a_block_belong_to_it(self):
        spaced = """\
            fn f(a: u8) {
                g();

                // Why the loop runs.
                #[expect(clippy::never_loop, reason = "example only")]
                loop {
                    break;
                }
            }
            """
        cramped = spaced.replace("g();\n\n", "g();\n")
        self.assertEqual(self.findings(spaced), [])
        self.assertEqual(self.findings(cramped), [(5, "no blank line before this block")])

    def test_a_block_inside_brackets_or_a_match_arm_needs_no_blank_line(self):
        source = """\
            fn f(a: Option<u8>) -> Vec<u8> {
                let total =
                    match a {
                        Some(n) => n,
                        None => 0,
                    };
                let parts = vec![
                    if total > 1 {
                        1
                    } else {
                        2
                    },
                ];
                g(
                    match parts.first() {
                        Some(n) =>
                            if *n > 0 {
                                1
                            } else {
                                0
                            },
                        None => 0,
                    },
                );
                parts
            }
            """
        self.assertEqual(self.findings(source), [(6, "no blank line after this block")])

    def test_a_block_after_another_item_in_a_list_needs_no_blank_line(self):
        source = """\
            fn f(a: u8) {
                g(
                    first_argument,
                    if a > 1 {
                        1
                    } else {
                        2
                    },
                    last_argument,
                );
            }
            """
        self.assertEqual(self.findings(source), [])

    def test_the_last_argument_of_a_macro_needs_no_blank_line(self):
        source = """\
            fn f(a: u8) {
                assert_eq!(
                    first_argument,
                    if a > 1 {
                        1
                    } else {
                        2
                    }
                );
            }
            """
        self.assertEqual(self.findings(source), [])

    def test_a_closure_in_a_condition_does_not_end_the_block(self):
        source = """\
            fn f(v: &[u8]) {
                if v.iter().any(|x| {
                    let y = x + 1;
                    y > 2
                }) {
                    g();
                }
                h();
            }
            """
        self.assertEqual(self.findings(source), [(7, "no blank line after this block")])

    def test_a_condition_with_a_call_broken_over_lines_is_still_a_block(self):
        source = """\
            fn f() {
                let b = 1;
                if some_function_name(
                    first_argument,
                    second_argument,
                ) {
                    g();
                }
                h();
            }
            """
        expected = [(3, "no blank line before this block"), (8, "no blank line after this block")]
        self.assertEqual(self.findings(source), expected)

    def test_a_comment_above_else_does_not_end_the_block(self):
        source = """\
            fn f(a: u8) {
                if a == 0 {
                    g();
                }
                // Every other number.
                else {
                    h();
                }
                i();
            }
            """
        self.assertEqual(self.findings(source), [(8, "no blank line after this block")])

    def test_method_calls_after_a_block_belong_to_it(self):
        source = """\
            fn f(a: u8) {
                let b = match a {
                    1 => Some(2),
                    _ => None,
                }
                .map(|c| {
                    c + 1
                })
                .unwrap_or(3);
                g(b);
            }
            """
        self.assertEqual(self.findings(source), [(9, "no blank line after this block")])

    def test_a_labeled_loop_is_a_block(self):
        source = """\
            fn f() {
                g();
                'outer: loop {
                    break 'outer;
                }
            }
            """
        self.assertEqual(self.findings(source), [(3, "no blank line before this block")])

    def test_an_attribute_broken_over_lines_belongs_to_its_block(self):
        source = """\
            fn f() {
                g();

                #[cfg(not(any(
                    miri,
                    target_os = "zkvm"
                )))]
                loop {
                    break;
                }
            }
            """
        self.assertEqual(self.findings(source), [])

    def test_an_if_on_one_line_is_not_a_block(self):
        source = """\
            fn f(a: u8) -> u8 {
                let b = if a > 1 { 1 } else { 2 };
                b + 1
            }
            """
        self.assertEqual(self.findings(source), [])


if __name__ == "__main__":
    unittest.main()
