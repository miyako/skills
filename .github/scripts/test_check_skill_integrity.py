import tempfile
import unittest
from pathlib import Path

import check_skill_integrity


class HeadingAnchorTests(unittest.TestCase):
    def test_literal_and_emphasis_underscores(self):
        slug = check_skill_integrity.slug
        self.assertEqual(slug("Runtime with `dialog_screenshot`"), "runtime-with-dialog_screenshot")
        self.assertEqual(slug("Use foo_bar and _italic_"), "use-foo_bar-and-italic")

    def test_duplicate_anchors_avoid_numbered_heading_collisions(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "reference.md"
            path.write_text("# Repeat\n# Repeat-1\n# Repeat\n```\n# Ignored\n```\n")
            self.assertEqual(check_skill_integrity.anchors(path), {"repeat", "repeat-1", "repeat-2"})


if __name__ == "__main__":
    unittest.main()
