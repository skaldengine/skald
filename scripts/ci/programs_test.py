import json, sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from programs import CHANGED, MADE, SYSTEM, digest, take

NOW = {"commit": "Skald 1.2.3, commit abc", "profile": "dist", "nightly": False}
OWN = [name for _, _, name in MADE.values()]
FAR = "skald-server-elsewhere-arm"


class Programs(unittest.TestCase):
    def setUp(self):
        kept = tempfile.TemporaryDirectory()
        self.addCleanup(kept.cleanup)
        self.home = Path(kept.name)
        self.give, self.ready = self.home / "give", self.home / "ready"
        self.put("one", OWN[:2])
        self.put("two", OWN[2:])
        self.put("far", [FAR], system="elsewhere-arm")

    def put(self, folder, names, system=SYSTEM, **other):
        at = self.give / folder
        at.mkdir(parents=True, exist_ok=True)
        for name in names:
            (at / name).write_text(f"{name} of {folder}")
        files = {name: digest(at / name) for name in names}
        record = {"system": system, **NOW, **other, "files": files}
        (at / f"programs-{system}-{folder}.json").write_text(json.dumps(record))

    def refused(self, says, wanted=NOW):
        with self.assertRaises(SystemExit) as end:
            take(self.give, self.ready, wanted)
        self.assertIn(says, str(end.exception))
        self.assertFalse(self.ready.exists())

    def test_the_programs_of_this_commit_are_taken_as_they_are(self):
        self.assertEqual([f.name for f in take(self.give, self.ready, NOW)], [FAR])
        self.assertEqual(sorted(f.name for f in self.ready.iterdir()), sorted(OWN))
        self.assertEqual((self.ready / OWN[0]).read_text(), f"{OWN[0]} of one")

    def test_a_program_of_another_commit(self):
        self.put("two", OWN[2:], commit="Skald 1.2.3, commit abd")
        self.refused("commit is 'Skald 1.2.3, commit abd'")

    def test_a_server_of_another_commit_for_another_system(self):
        self.put("far", [FAR], system="elsewhere-arm", commit="Skald 1.2.2, commit abc")
        self.refused("commit is 'Skald 1.2.2, commit abc'")

    def test_a_program_made_only_for_tests(self):
        self.put("one", OWN[:2], profile="fast")
        self.refused("profile is 'fast'")

    def test_a_program_that_calls_itself_nightly(self):
        self.put("one", OWN[:2], nightly=True)
        self.refused("nightly is 'True'")

    def test_a_changed_program(self):
        (self.give / "two" / OWN[2]).write_text("something else")
        self.refused("is not the program that")

    def test_a_lost_program(self):
        (self.give / "two" / OWN[3]).unlink()
        self.refused("is not the program that")

    def test_a_part_that_was_never_built(self):
        self.put("two", OWN[2:3])
        (self.give / "two" / OWN[3]).unlink()
        self.refused(f"are missing in {self.give}: {OWN[3]}")

    def test_a_file_nobody_names(self):
        (self.give / "one" / "more").write_text("more")
        self.refused("names these files: more")

    def test_the_same_program_twice(self):
        self.put("three", OWN[:1])
        self.refused("is there twice")

    def test_files_that_changed_after_the_commit(self):
        self.refused("were changed after the commit", NOW | {"commit": NOW["commit"] + CHANGED})


if __name__ == "__main__":
    unittest.main()
