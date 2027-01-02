"""Tests of try_jobs.py, which gives a pretend phone to testers.

No test starts an LLM. The tests tap and type on the small made-up page of test_grade.py.
"""

import asyncio
import io
import json
import os
import re
import sys
import tempfile
import unittest
from concurrent.futures import Future
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from datetime import datetime
from pathlib import Path
from queue import SimpleQueue
from unittest import mock

from playwright.sync_api import Error as PlaywrightError
from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

try:
    from mcp import Client, StdioServerParameters
except ImportError as error:
    raise unittest.SkipTest("pip install -r tools/screen-check/testers-requirements.txt") from error

import try_jobs
from run_tool import BROWSER
from screencheck import phone, railroad, rubric, tries
from test_grade import FIND, INTRO, OPEN_BUTTON, RETRY, served, spoiled

AGENT_FILE = railroad.TOP / ".claude" / "agents" / "phone-tester.md"
RATING = {"confusing": 2, "why": "two buttons look alike"}
FIND_NUMBER = FIND | {"job": "Find BVN 5145.", "answer": ["Yard 1"]}
# This style keeps the button and the text box at the same place, whatever fonts the computer has.
AT_FIXED_PLACES = """button, input { box-sizing: border-box; position: absolute; left: 20px; margin: 0 }
  button { top: 160px } input { top: 260px }"""
PAGE = spoiled("</style>", AT_FIXED_PLACES + "</style>")
OPEN_LIST, FIND_BOX = (120, 190), (120, 290)  # the middle of each

# A server that answers every request with one page. Like Dispatch-R's server, it reads its port from the settings.
PAGE_SERVER = """#!{python}
import http.server, pathlib, re, sys
class Answer(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.end_headers()
        self.wfile.write(pathlib.Path({page!r}).read_bytes())
settings = pathlib.Path(sys.argv[1], "install.toml").read_text()
port = int(re.search(r"port = ([0-9]+)", settings)[1])
http.server.ThreadingHTTPServer(("127.0.0.1", port), Answer).serve_forever()
"""
# Runs try_jobs.py with a made-up server, made-up jobs, and a folder of its own.
RUN_PHONE = """
import sys, pathlib
sys.path.insert(0, {tool!r})
import try_jobs
folder = pathlib.Path({folder!r})
try_jobs.railroad.SERVER = folder / "server"
try_jobs.rubric.JOBS = folder / "jobs.json"
try_jobs.ROUNDS = folder / "rounds"
sys.argv = ["try_jobs.py", "phone"]
sys.exit(try_jobs.main())
"""


@unittest.skipUnless(BROWSER == "chromium", "try_jobs.py always opens Chromium")
class PretendPhone(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.playwright = sync_playwright().start()
        cls.addClassCleanup(cls.playwright.stop)
        cls.browser = cls.playwright.chromium.launch()
        cls.addClassCleanup(cls.browser.close)

    def open(self, html=PAGE, job=FIND_NUMBER, **options):
        """Opens a page on a new phone."""
        served_page, context = served(html), phone.phone(self.browser)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        address = served_page.__enter__()
        self.addCleanup(served_page.__exit__, None, None, None)
        page = phone.open_page(context.__enter__(), address, job)
        self.addCleanup(context.__exit__, None, None, None)
        return tries.Phone(page, job, Path(folder.name) / "phone-01.json", **options)

    def saved(self, one):
        return json.loads(one.log.read_text(encoding="utf-8"))

    def find(self, one):
        """Does the job by its shortest way."""
        one.do("tap", *OPEN_LIST, **RATING)
        one.do("tap", *FIND_BOX, **RATING)
        return one.do("type", "5145", **RATING)

    def test_the_tester_sees_the_job_the_buttons_and_a_picture(self):
        text, picture = self.open().do("look")
        self.assertEqual(
            text.splitlines(),
            [
                "Your job: Find BVN 5145.",
                "Buttons and fields on the screen:",
                'button "Open list" at 120 190',
                "Actions left: 20",
            ],
        )
        self.assertTrue(picture.startswith(b"\x89PNG"))

    def test_a_tester_with_only_pictures_gets_no_list(self):
        text, picture = self.open(pictures_only=True).do("look")
        self.assertEqual(text, "Your job: Find BVN 5145.\nActions left: 20")
        self.assertTrue(picture)

    def test_the_list_leaves_out_what_nobody_can_see(self):
        below = '<button style="position: absolute; top: 2000px">Below</button>'
        covered = '<button style="position: absolute; top: 500px; z-index: -1">Covered</button>'
        cover = '<div style="position: absolute; top: 490px; left: 0; width: 390px; height: 100px"></div>'
        text, _ = self.open(spoiled(INTRO, INTRO + below + covered + cover)).do("look")
        self.assertIn("Open list", text)
        self.assertNotIn("Below", text)
        self.assertNotIn("Covered", text)

    def test_the_list_says_which_choice_is_chosen_and_which_button_is_off(self):
        choices = """<label><input type="radio" name="size" checked>Large</label>
            <label><input type="radio" name="size">Small</label><button disabled>Save</button>"""
        text, _ = self.open(spoiled(INTRO, choices)).do("look")
        self.assertRegex(text, r'radio "Large" \(chosen\) at')
        self.assertRegex(text, r'radio "Small" at')
        self.assertRegex(text, r'button "Save" \(off\) at')

    def test_the_shortest_way_finishes_the_job(self):
        one = self.open()
        text, _ = self.find(one)
        self.assertIn('text "Find" (5145)', text)
        self.assertEqual(one.do("finish", "It is in yard 1.", **RATING), ("The phone is off. You are done.", None))
        run = self.saved(one)
        counts = {name: run[name] for name in ("steps", "shortest", "wrong_turns", "missed", "repeated")}
        self.assertEqual(counts, {"steps": 3, "shortest": 3, "wrong_turns": 0, "missed": 0, "repeated": 0})
        self.assertEqual((run["ended"], run["finished"]), ("finish", True))
        self.assertEqual(run["events"][0], {"action": "tap", "at": [120, 190], "aimed": "open", "hit": "open"} | RATING)

    def test_a_wrong_answer_does_not_finish_the_job(self):
        for answer in ("", "Yard 12", "Yard 2"):
            with self.subTest(answer):
                one = self.open()
                self.find(one)
                one.do("finish", answer, **RATING)
                self.assertFalse(self.saved(one)["finished"])

    def test_a_guess_does_not_finish_the_job(self):
        one = self.open()
        one.do("finish", "Yard 1", **RATING)
        self.assertFalse(self.saved(one)["finished"])

    def test_a_job_without_an_answer_needs_the_page_to_show_the_result(self):
        for do_the_job in (True, False):
            with self.subTest(do_the_job):
                one = self.open(job=FIND | {"job": "Show BVN 5145."})
                if do_the_job:
                    self.find(one)
                one.do("finish", "", **RATING)
                self.assertIs(self.saved(one)["finished"], do_the_job)

    def test_giving_up_is_not_finishing(self):
        one = self.open()
        self.find(one)
        one.do("give_up", **RATING)
        run = self.saved(one)
        self.assertEqual((run["ended"], run["finished"]), ("gave up", False))

    def test_every_third_tap_lands_beside_the_point(self):
        one = self.open(
            PAGE.replace(
                OPEN_BUTTON, OPEN_BUTTON.replace(">", ' style="width: 40px; height: 40px; overflow: hidden">', 1)
            )
        )
        with mock.patch.object(one.random, "choice", return_value=(24, 0)):
            for _ in range(3):
                one.do("tap", 40, 180, **RATING)

        taps = self.saved(one)["events"]
        self.assertEqual([tap["aimed"] for tap in taps], ["open"] * 3)
        self.assertEqual([tap["hit"] for tap in taps], ["open", "open", None])
        run = self.saved(one)
        self.assertEqual((run["missed"], run["repeated"]), (1, 2))

    def test_a_slip_stays_on_the_screen(self):
        one = self.open()
        for corner in ((0, 0), (389, 843)):
            for way in ((24, 0), (-24, 0), (0, 24), (0, -24)):
                with self.subTest(corner=corner, way=way), mock.patch.object(one.random, "choice", return_value=way):
                    x, y = one.slip(*corner)
                    self.assertIn(x, range(390))
                    self.assertIn(y, range(844))

    def test_a_tap_on_the_wrong_button_is_a_wrong_turn(self):
        html = spoiled(INTRO, '<button data-control="help">Help</button><button>Other</button>')
        for job, wrong in ((FIND_NUMBER, 2), (FIND_NUMBER | {"also": ["help"]}, 1)):
            with self.subTest(wrong=wrong):
                one = self.open(html, job)
                text, _ = one.do("look")
                for name in ("Help", "Other"):
                    x, y = re.search(rf'"{name}" at (\d+) (\d+)', text).groups()
                    one.do("tap", int(x), int(y), **RATING)

                self.assertEqual(self.saved(one)["wrong_turns"], wrong)

    def test_a_point_off_the_screen_costs_no_action(self):
        one = self.open()
        for point in ((390, 10), (10, 844), (-1, 10), (10, -1)):
            text, _ = one.do("tap", *point, **RATING)
            self.assertIn("not on the screen", text)
            self.assertIn("Actions left: 20", text)

        self.assertEqual(self.saved(one)["events"], [])

    def test_typing_needs_a_text_box(self):
        one = self.open()
        for action in (("type", "5145"), ("erase",)):
            self.assertIn("The keyboard is not open", one.do(*action, **RATING)[0])

    def test_erase_empties_the_text_box(self):
        one = self.open()
        self.find(one)
        text, _ = one.do("erase", **RATING)
        self.assertRegex(text, r'text "Find" at')

    def test_scroll_moves_the_page(self):
        long_page = spoiled(INTRO, INTRO + '<div style="height: 3000px"></div>')
        one = self.open(long_page)
        self.assertNotIn("Open list", one.do("look")[0])
        for _ in range(6):
            text, _ = one.do("scroll", "down", **RATING)

        self.assertIn("Open list", text)
        for _ in range(6):
            text, _ = one.do("scroll", "up", **RATING)

        self.assertNotIn("Open list", text)

    def test_the_phone_switches_off_after_twenty_actions(self):
        one = self.open()
        for left in range(19, 0, -1):
            one.do("look")
            self.assertIn(f"Actions left: {left}", one.do("scroll", "down", **RATING)[0])

        self.assertEqual(one.do("scroll", "down", **RATING), ("The phone is off. You are done.", None))
        self.assertEqual(one.do("finish", "Yard 1", **RATING), ("The phone is off. You are done.", None))
        run = self.saved(one)
        self.assertEqual((run["ended"], run["steps"], run["finished"]), ("out of actions", 20, False))

    def test_a_tester_who_walks_away_is_counted(self):
        one = self.open()
        self.assertEqual(self.saved(one)["ended"], "not ended")
        one.do("tap", *OPEN_LIST, **RATING)
        self.assertEqual((self.saved(one)["ended"], self.saved(one)["steps"]), ("not ended", 1))


def tool_names(program=None):
    """Asks a tool server for the names of its tools."""

    async def ask():
        async with Client(program or try_jobs.phone_tools(SimpleQueue())) as client:
            return {tool.name for tool in (await client.list_tools()).tools}

    return asyncio.run(ask())


class Lock(unittest.TestCase):
    """A tester can use the phone and nothing else."""

    def setting(self, name):
        """Returns the text after a name in the settings at the top of the agent file."""
        return re.search(rf"^{name}: *(.*)$", AGENT_FILE.read_text(encoding="utf-8").split("---")[1], re.MULTILINE)[1]

    def test_the_agent_file_lists_the_tools_of_the_phone_and_no_other_tool(self):
        listed = self.setting("tools").split(", ")
        self.assertEqual(sorted(listed), sorted(f"mcp__phone__{name}" for name in tool_names()))

    def test_the_agent_file_has_no_setting_that_could_add_a_tool(self):
        settings = AGENT_FILE.read_text(encoding="utf-8").split("---")[1]
        names = set(re.findall(r"^(\w+):", settings, re.MULTILINE))
        self.assertEqual(names, {"name", "description", "tools", "maxTurns", "omitClaudeMd", "mcpServers"})

    def test_the_agent_file_starts_only_the_phone(self):
        servers = re.search(r"^mcpServers:\n((?: .*\n)+)", AGENT_FILE.read_text(encoding="utf-8"), re.MULTILINE)[1]
        self.assertEqual(re.findall(r"^  - (\w+):$", servers, re.MULTILINE), ["phone"])
        self.assertIn("tools/screen-check/try_jobs.py", servers)

    def test_the_command_in_the_agent_file_starts_the_phone(self):
        settings = AGENT_FILE.read_text(encoding="utf-8")
        command = re.search(r"^ +command: (.*)$", settings, re.MULTILINE)[1]
        args = json.loads(re.search(r"^ +args: (.*)$", settings, re.MULTILINE)[1])
        with tempfile.TemporaryDirectory() as elsewhere:
            # Claude Code (https://claude.com/product/claude-code) sets CLAUDE_PROJECT_DIR for each server that it starts.
            path = f"{Path(sys.executable).parent}{os.pathsep}{os.environ['PATH']}"
            env = {"PATH": path, "CLAUDE_PROJECT_DIR": str(railroad.TOP)}
            program = StdioServerParameters(command=command, args=args, env=env, cwd=elsewhere)
            self.assertEqual(tool_names(program), tool_names())


@unittest.skipUnless(BROWSER == "chromium", "try_jobs.py always opens Chromium")
class WholeRound(unittest.TestCase):
    """Starts `try_jobs.py phone` as an LLM tool does, and speaks to it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        (self.folder / "page.html").write_text(PAGE, encoding="utf-8")
        server = self.folder / "server"
        server.write_text(
            PAGE_SERVER.format(python=sys.executable, page=str(self.folder / "page.html")), encoding="utf-8"
        )
        server.chmod(0o755)
        jobs = {"railroad": "mega.jmri", "jobs": [FIND_NUMBER]}
        (self.folder / "jobs.json").write_text(json.dumps(jobs), encoding="utf-8")
        self.round = self.folder / "rounds" / "2027-01-02-030405"

    def speak(self, *calls):
        """Calls the tools, one after another. Returns the content of each answer."""
        code = RUN_PHONE.format(tool=str(Path(try_jobs.__file__).parent), folder=str(self.folder))
        program = StdioServerParameters(command=sys.executable, args=["-c", code], env=dict(os.environ))

        async def ask():
            async with Client(program) as client:
                return [(await client.call_tool(name, details)).content for name, details in calls]

        return asyncio.run(ask())

    def test_a_tester_gets_the_instructions_once_and_can_do_the_job(self):
        self.round.mkdir(parents=True)
        first, second, _, _, last = self.speak(
            ("look", {}),
            ("tap", {"x": OPEN_LIST[0], "y": OPEN_LIST[1], **RATING}),
            ("tap", {"x": FIND_BOX[0], "y": FIND_BOX[1], **RATING}),
            ("type", {"words": "5145", **RATING}),
            ("finish", {"answer": "Yard 1", **RATING}),
        )
        self.assertIn("You hold a phone.", first[0].text)
        self.assertIn("Your job: Find BVN 5145.", first[0].text)
        self.assertEqual(first[1].mime_type, "image/png")
        self.assertNotIn("You hold a phone.", second[0].text)
        self.assertEqual([part.text for part in last], ["The phone is off. You are done."])
        run = json.loads((self.round / "phone-01.json").read_text(encoding="utf-8"))
        self.assertTrue(run["finished"])
        self.assertEqual([event["action"] for event in run["events"]], ["look", "tap", "tap", "type", "finish"])

    def test_scroll_erase_and_give_up_reach_the_phone(self):
        self.round.mkdir(parents=True)
        self.speak(("scroll", {"way": "down", **RATING}), ("erase", RATING), ("give_up", RATING))
        run = json.loads((self.round / "phone-01.json").read_text(encoding="utf-8"))
        self.assertEqual([event["action"] for event in run["events"]], ["scroll", "erase", "give_up"])
        self.assertEqual([event["confusing"] for event in run["events"]], [2, 2, 2])

    def test_without_a_round_every_answer_says_so(self):
        for answer in self.speak(("look", {}), ("give_up", RATING)):
            self.assertEqual(len(answer), 1)
            self.assertIn("No round has started", answer[0].text)

    def test_a_rating_is_required(self):
        self.round.mkdir(parents=True)
        for rating in ({}, RATING | {"confusing": 6}, RATING | {"confusing": 0}):
            with self.subTest(rating):
                answer = self.speak(("give_up", rating))
                self.assertIn("confusing", answer[0][0].text)
                self.assertEqual(list(self.round.iterdir()), [])


@unittest.skipUnless(BROWSER == "chromium", "try_jobs.py always opens Chromium")
class BrokenPhone(unittest.TestCase):
    def test_a_phone_that_breaks_says_so_and_is_not_blamed_on_the_tester(self):
        for error in (PlaywrightError("it broke"), ValueError("it broke")):
            with self.subTest(error=error):
                self.break_phone(error)

    def break_phone(self, error):
        """Uses a phone that breaks at the second look."""

        @contextmanager
        def page_instead_of_server(_railroad):
            with served(PAGE) as address:
                yield address

        requests = SimpleQueue()
        calls = [try_jobs.Request(Future(), "look", (), {}) for _ in range(3)]
        for call in (*calls, None):
            requests.put(call)

        looks = mock.Mock(side_effect=[None, error])

        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "2027-01-02-030405").mkdir()
            with (
                mock.patch.object(try_jobs, "ROUNDS", Path(folder)),
                mock.patch.object(railroad, "made_up_railroad", page_instead_of_server),
                mock.patch.object(tries.Phone, "look", looks),
                redirect_stderr(io.StringIO()),
            ):
                try_jobs.answer_tester(requests)
            run = json.loads((Path(folder) / "2027-01-02-030405" / "phone-01.json").read_text(encoding="utf-8"))
        answers = [call.done.result(timeout=0)[0] for call in calls]
        self.assertIn("Your job:", answers[0])
        for answer in answers[1:]:
            self.assertIn("The phone does not work. Stop here, and report this: it broke", answer)

        self.assertEqual(run["ended"], "broken")


class Rounds(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def run_program(self, *options):
        """Runs try_jobs.py with rounds in a folder of its own. Returns the exit status and what it printed."""
        printed = io.StringIO()
        with (
            mock.patch.object(try_jobs, "ROUNDS", self.folder / "rounds"),
            mock.patch.object(railroad, "SERVER", self.folder / "server"),
            mock.patch.object(sys, "argv", ["try_jobs.py", *map(str, options)]),
            redirect_stdout(printed),
            redirect_stderr(printed),
        ):
            return try_jobs.main(), printed.getvalue()

    def save(self, number, **facts):
        run = {"job": "find", "pictures_only": False, "ended": "finish", "finished": True, "steps": 3, "shortest": 3}
        run |= {"wrong_turns": 0, "missed": 0, "repeated": 0, "events": [{"action": "look"}]} | facts
        (self.folder / f"phone-{number:02}.json").write_text(json.dumps(run), encoding="utf-8")

    def test_every_job_gets_four_testers_and_the_last_one_sees_only_pictures(self):
        places = [try_jobs.take_place(self.folder, [FIND, RETRY]) for _ in range(8)]
        self.assertEqual([job["id"] for _, job, _ in places], ["find", "retry"] * 4)
        self.assertEqual([pictures_only for *_, pictures_only in places], [False] * 6 + [True] * 2)
        self.assertEqual(len({log for log, *_ in places}), 8)
        with self.assertRaisesRegex(try_jobs.CannotTry, "Every place"):
            try_jobs.take_place(self.folder, [FIND, RETRY])

    def test_a_phone_that_never_opened_counts_as_broken(self):
        try_jobs.take_place(self.folder, [FIND])
        self.assertEqual(self.run_program("report", self.folder), (0, "find\n    phones that broke: 1\n"))

    def test_start_needs_the_server(self):
        status, printed = self.run_program("start")
        self.assertEqual(status, 2)
        self.assertIn("server is missing", printed)
        self.assertFalse((self.folder / "rounds").exists())

    def test_a_second_start_in_the_same_second_makes_no_round(self):
        (self.folder / "server").touch()
        with mock.patch.object(try_jobs, "datetime") as clock:
            clock.now.return_value.astimezone.return_value = datetime(2001, 1, 1)
            self.assertEqual(self.run_program("start")[0], 0)
            status, printed = self.run_program("start")
        self.assertEqual(status, 2)
        self.assertIn("exists already", printed)

    def test_report_names_a_file_that_is_half_written(self):
        (self.folder / "phone-01.json").write_text('{"job": ', encoding="utf-8")
        status, printed = self.run_program("report", self.folder)
        self.assertEqual(status, 2)
        self.assertIn("phone-01.json is not complete", printed)

    def test_report_prints_the_newest_round(self):
        self.assertEqual(self.run_program("report")[0], 2)
        (self.folder / "server").touch()
        (self.folder / "rounds" / "2001-01-01-000000").mkdir(parents=True)
        status, started = self.run_program("start")
        self.assertEqual(status, 0)
        self.assertIn("places for 16 testers", started)
        status, printed = self.run_program("report")
        self.assertEqual(status, 0)
        self.assertIn("no tester has started", printed)
        self.assertNotIn("2001", printed)

    def test_report_refuses_a_missing_folder(self):
        status, printed = self.run_program("report", self.folder / "missing")
        self.assertEqual(status, 2)
        self.assertIn("missing does not exist", printed)

    def test_report_adds_up_the_testers_of_each_job(self):
        self.save(1, events=[{"action": "tap", "confusing": 1, "why": "clear"}])
        self.save(2, steps=7, wrong_turns=2, missed=1, repeated=3, events=[{"confusing": 4, "why": "no list"}])
        self.save(3, steps=20, finished=False, ended="out of actions", wrong_turns=5)
        self.save(4, ended="broken", steps=0)
        self.save(5, pictures_only=True, finished=False, ended="gave up")
        status, printed = self.run_program("report", self.folder)
        self.assertEqual(status, 0)
        self.assertEqual(
            printed.splitlines(),
            [
                "find",
                "    phones that broke: 1",
                "    2 of 3 testers finished",
                "    5 steps (shortest way: 3)",
                "    7 wrong turns, 1 missed taps, 3 taps on the same place again",
                "    how confusing, from 1 (clear) to 5 (lost): 2.5 on average",
                "    the most confusing screen: 4, no list",
                "find (pictures only)",
                "    0 of 1 testers finished",
                "    0 wrong turns, 0 missed taps, 0 taps on the same place again",
            ],
        )


class RealJobs(unittest.TestCase):
    def test_a_job_does_not_give_its_answer_away(self):
        for job in rubric.read(rubric.JOBS)["jobs"]:
            with self.subTest(job["id"]):
                # A tester has to know the word "none" to give that answer. The phone counts it as right only if the page
                # has shown that nothing matches.
                given = [part for part in job.get("answer", []) if part != "none" and part in job["job"]]
                self.assertEqual(given, [])

    def test_the_page_has_to_show_every_part_of_an_answer(self):
        for job in rubric.read(rubric.JOBS)["jobs"]:
            shown = " ".join(job["done"].values())
            with self.subTest(job["id"]):
                missing = [part for part in job.get("answer", []) if part != "none" and part not in shown]
                self.assertEqual(missing, [])


if __name__ == "__main__":
    unittest.main()
