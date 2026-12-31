import io, tarfile, tempfile, unittest, zipfile
from pathlib import Path

from nightly import FULL, ROOT, TEXT, commit_of, green
from whats_new import GREETING, LIST, MOST, points, protocol, section


def history(lists, merges=(), numbers=None):
    def git(what, *args):
        if what == "cat-file":
            return "" if args[1].split("^")[0] in lists else None
        if what == "log":
            return "".join(f"{m}\n" for m in merges)
        commit, _, file = args[0].partition(":")
        if file == GREETING:
            return f"pub const VERSION: u8 = {numbers[commit]};\n" if numbers and commit in numbers else None
        return lists.get(commit) if file == LIST else None

    return git


def told(git, old="old", commit="new"):
    return points(section(old, commit, "a/b", git))


class New(unittest.TestCase):
    def test_only_lines_that_the_last_nightly_did_not_have(self):
        git = history({"old": "- one\n- two\n", "new": "- two\n- three\n"}, ["Merge a thing"])
        self.assertEqual(told(git), ["- three"])

    def test_an_unchanged_list_gives_the_names_of_the_merges(self):
        merges = ["Merge fire", "Merge main, with fire", "Merge ci-train-3", "Merge branch 'x' into y", "Merge fire"]
        git = history({"old": "- one\n", "new": "- one\n"}, [*merges, "Merge 575a87f9f", "Merge decals and trees"])
        self.assertEqual(told(git), ["- Fire", "- Decals and trees"])

    def test_a_list_that_only_lost_lines_is_not_new(self):
        self.assertEqual(section("old", "new", "a/b", history({"old": "- one\n- two\n", "new": "- two\n"})), "")

    def test_a_nightly_from_before_the_list_has_none_of_its_lines(self):
        self.assertEqual(told(history({"old": None, "new": "- one\n"})), ["- one"])

    def test_nothing_is_claimed_without_a_nightly_to_compare_with(self):
        git = history({"new": "- one\n"}, ["Merge fire"])
        for old in (None, "gone", "new"):
            self.assertEqual(section(old, "new", "a/b", git), "")

    def test_many_merges_are_cut(self):
        git = history({"old": "", "new": ""}, [f"Merge thing {i}" for i in range(MOST + 3)])
        self.assertEqual((len(told(git)), told(git)[-1]), (MOST + 1, "- And 3 more"))

    def test_links_lead_to_the_commit(self):
        git = history({"old": "", "new": "- [x](https://github.com/{repo}/blob/{commit}/y) `{a}`\n"})
        self.assertEqual(told(git), ["- [x](https://github.com/a/b/blob/new/y) `{a}`"])


class Protocol(unittest.TestCase):
    def test_it_compares_with_the_last_nightly(self):
        git = history({}, numbers={"old": 8, "new": 9, "same": 9})
        self.assertIn("is 9, the same as in the last nightly.", protocol("same", "new", git))
        self.assertIn("is 9. The last nightly had 8, so", protocol("old", "new", git))
        self.assertIn("is 9. It is safest", protocol(None, "new", git))
        self.assertIn("needs the same version", protocol("old", "gone", git))


class Green(unittest.TestCase):
    main = {"head_sha": "new", "event": "schedule"}

    def jobs(self, **other):
        return [{"name": name, "conclusion": other.get(name.split()[-1], "success")} for name in FULL]

    def test_all_three_jobs_of_exactly_this_commit(self):
        self.assertTrue(green(self.main, self.jobs(), "new"))
        self.assertFalse(green(self.main, self.jobs(), "newer"))
        self.assertFalse(green(self.main | {"event": "pull_request"}, self.jobs(), "new"))

    def test_a_job_that_did_not_run_is_not_green(self):
        self.assertFalse(green(self.main, self.jobs(Linux="skipped"), "new"))
        self.assertFalse(green(self.main, [], "new"))


class Files(unittest.TestCase):
    def test_a_packed_engine_says_its_commit(self):
        name, said = "skald-1.2.3-here/COMMIT.txt", b"Skald 1.2.3, commit abc\n"
        with tempfile.TemporaryDirectory() as home:
            one, two = Path(home) / "a.zip", Path(home) / "a.tar.gz"
            with zipfile.ZipFile(one, "w") as pack:
                pack.writestr(name, said)
            with tarfile.open(two, "w:gz") as pack:
                info = tarfile.TarInfo(name)
                info.size = len(said)
                pack.addfile(info, io.BytesIO(said))
            self.assertEqual([commit_of(one), commit_of(two)], [said.decode()] * 2)

    def test_the_list_has_one_line_for_each_thing(self):
        lines = (ROOT / LIST).read_text("utf8").splitlines()
        self.assertEqual([line for line in lines if not line.startswith("- ")], [])

    def test_the_text_can_be_filled_and_names_no_number(self):
        text = TEXT.read_text("utf8")
        keys = ("repo", "short", "commit", "date", "since", "tests", "player", "new", "protocol")
        text.format(**dict.fromkeys(keys, ""))
        self.assertNotRegex(text, r"(first|second|third|fourth|last) nightly|protocol is \d")

    def test_the_protocol_and_the_jobs_are_found(self):
        self.assertRegex((ROOT / GREETING).read_text("utf8"), r"(?m)^pub const VERSION: u8 = \d+;")
        full = (ROOT / ".github/workflows/full.yml").read_text("utf8")
        for name in ("Tests on ${{ matrix.system }}", "Engine on Windows", "system: Linux", "system: Windows"):
            self.assertIn(name, full)


unittest.main()
