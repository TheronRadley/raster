#!/usr/bin/env python3
"""Regression checks for the dependency-free documentation link scanner."""
import unittest
from check_docs import targets


class MarkdownLinks(unittest.TestCase):
    def test_inline_and_html_links(self):
        self.assertEqual(
            targets('[guide](docs/README.md#start) <img src="assets/logo.png">'),
            ['docs/README.md#start', 'assets/logo.png'],
        )

    def test_fenced_examples_are_not_links(self):
        text = '[real](real.md)\n```md\n[example](missing.md)\n```\n'
        self.assertEqual(targets(text), ['real.md'])

    def test_urls_are_extracted_for_caller_to_filter(self):
        self.assertEqual(targets('[site](https://example.org/path)'), ['https://example.org/path'])


if __name__ == '__main__':
    unittest.main()
