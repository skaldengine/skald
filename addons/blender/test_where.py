"""python addons/blender/test_where.py: checks the part of the add-on that needs no Blender"""

import importlib.util
import tempfile
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().parent / "skald/where.py"
spec = importlib.util.spec_from_file_location("where", SOURCE)
where = importlib.util.module_from_spec(spec)
spec.loader.exec_module(where)


class Where(unittest.TestCase):
    def test_the_game_is_found_above_the_file(self):
        with tempfile.TemporaryDirectory() as d:
            game, blend = Path(d) / "my game", Path(d) / "my game/art/chair.blend"
            blend.parent.mkdir(parents=True)
            self.assertIsNone(where.game("", str(blend)))
            (game / "game.toml").write_text("")
            self.assertEqual(where.game("", str(blend)), game)
            self.assertEqual(where.game(str(game), ""), game)
            self.assertIsNone(where.game(str(blend.parent), str(blend)))
            self.assertIsNone(where.game("", ""))

    def test_names(self):
        self.assertEqual(where.file_name('a/b:"c"'), "a_b_c_")
        self.assertEqual(where.file_name(" . "), "model")
        self.assertEqual(where.scene_name("Große Halle 2"), "grosse_halle_2")

    def test_options_in_quotes(self):
        want = ["--calm", "--bones", r"C:\my rigs\b.toml"]
        self.assertEqual(where.words(r'--calm  --bones "C:\my rigs\b.toml"'), want)

    def test_the_reason_comes_first(self):
        text = "  Model  x\n  Note: small\nError: it contains no triangles\n"
        self.assertEqual(where.result(False, text), ["it contains no triangles", "small"])
        self.assertEqual(where.result(True, text), ["small"])


unittest.main()
