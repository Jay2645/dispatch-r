"""These tests run the help-text rules on good entries and on bad ones. Each bad entry breaks one
rule. Only HelpOnAPage needs a browser.

    python -m unittest discover tools/screen-check/tests

The good entries follow the help-text rules in docs/design/ux-foundation.md, section 7, and include
its examples; the bad ones each break a rule in screencheck/help_text.py.
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from run_tool import of_check, run_tool
from screencheck.help_text import RULES, help_problems
from test_phone_checks import HEAD, problems

GOOD = [
    "The dispatcher's written OK to use a stretch of main track past the signals.",
    "Permission from the dispatcher to run on a stretch of main line that has no signals.",
    "Where the dispatcher sits.",
    "Turns track power on or off for the whole layout.",
    "Stops every train on the layout right away.",
    "Every train is stopped until someone sets its speed again.",
    "Dispatch-R can't reach your command station, so nothing you do here will move a train until it's connected.",
    "Explains each control on this screen.",
    "Help for one control.",
    "Sets the throttle notch, from idle to 8.",
    "Sets the speed step, from 0 to { $maxStep }.",
    "Reads the decoder in the locomotive on the bench.",
    "Reads the decoder in the locomotive on the programming track.",
    "Rolling stock you want but don't own yet.",
    "Adds this row to rolling stock you enter from now on.",
    "The train due at 10:45 on Tuesday.",
    "Turns the headlight on or off.",
    "Turns the bell on or off.",
    "The dispatcher says which train goes first.",
    "Where the dispatcher decides which train runs.",
    "Sets the speed when the train reaches the signal.",
    "Turns the panel lights on or off.",
    "The person who decides which train goes first.",
    "The crew member who knows the yard best.",
    "The fast clock time, as hh:mm.",
    "Turns the helper engine sound on or off.",
    "Turns switching mode on or off.",  # the decoder function that slows the locomotive
    "The person at the board decides which train goes.",
    "Whoever holds the desk decides which train runs.",
    "Before a train leaves the yard, the dispatcher's written OK to use main track.",
    "Turns sound on or off for every model on the layout.",
    "The road foreman decides which engine runs.",
    "Whoever holds the area decides which train runs first.",
    "Opens the coupler knuckle on the car in front.",
    "The train speed in scale miles per hour.",
]

BAD = {
    "Explains the next control you tap.": "walks through steps",
    "Turns help for a single control on or off.": "help, a mode, or a view",
    "Turns your next tap into a question, so you can find out what a control does.": "sells the feature",
    "The dispatcher's board, with every train on the line drawn on it.": "trails off",
    "The train register, for when you want to know what has left.": "describes the reader",
    "The train sheet: arrivals, departures and delays.": "colon",
    "The track warrant. Write one before a train leaves.": "short command",
    "The order board says whether a train must stop.": "talk or think",
    "The form, and it lists each car and its weight.": "second clause",
    "This is the yard office.": "points at the screen",
    "From here the dispatcher lines routes.": "points at the screen",
    "Shows the tour of this screen.": "help, a mode, or a view",
    "The yard — where cars are sorted.": "dash",
    "Pick a train. Then pick a track.": "steps",
    "One. Two. Three.": "3 sentences",
    "A form " + "word " * 30 + "long.": "over 25 words",
    "Here you can add a car.": "points at the screen",
    "Use this to add a car.": "points at the screen",
    "This screen holds the roster.": "points at the screen",
    "A form that lets you add a car.": "points at the screen",
    "A form that allows you to add a car.": "points at the screen",
    "Opens the yard view.": "help, a mode, or a view",
    "Switches to the Friendly look.": "help, a mode, or a view",
    "Starts the tour of this screen.": "help, a mode, or a view",
    "Displays the yard view.": "help, a mode, or a view",
    "Turns help mode on or off.": "help, a mode, or a view",
    "Turns Realistic mode on or off.": "help, a mode, or a view",
    "Shows or hides the tour.": "help, a mode, or a view",
    "Hides the help.": "help, a mode, or a view",
    "Switches between the two looks.": "help, a mode, or a view",
    "Turns on or off help for one control.": "help, a mode, or a view",
    "Opens the rule book at this job's page.": "help, a mode, or a view",
    "Says what the train is doing.": "makes the control talk",
    "Pick a train, and after that a track.": "steps",
    "Starts the train when you press it.": "steps",
    "Starts the train when you click it.": "steps",
    "First, pick a train.": "steps",
    "The train sheet, so you know what has left.": "sells the feature",
    "A guide if you're not sure what to do.": "describes the reader",
    "The desk where the trains run and who runs them.": "pairs two abstract ideas",
    'The banner says "No command station".': "talk or think",
    'The form says "Stop here" to the crew.': "talk or think",
    "Turns the tour on or off.": "help, a mode, or a view",
    "Turns What's this? on or off.": "help, a mode, or a view",
    "Switches help for a single control on or off.": "help, a mode, or a view",
    "Toggles help for a single control.": "help, a mode, or a view",
    "Turns on help for a single control.": "help, a mode, or a view",
    "Starts or stops help for a single control.": "help, a mode, or a view",
    "Stops the train - now.": "dash",
    "The roster -- every locomotive.": "dash",
    "A rule for the yard. " + "word " * 25 + "end.": "over 25 words",
    "The yard form. Write the car number on the line now.": "short command",
    "": "is empty",
    "The board that says stop.": "talk or think",
    "The lamps tell the crew the switch is set.": "talk or think",
    "A banner at the top of the screen says the command station is gone.": "talk or think",
    "The lamp on the panel shows which way the switch is set.": "talk or think",
    "The light by the switch tells the crew it is set.": "talk or think",
    "Dispatch-R knows which train is next.": "talk or think",
    "Rail Kitten shows which train is next.": "talk or think",
    "The signal shows Stop.": "talk or think",
}


# Entries the rules let through on purpose, each at the edge of a rule: they are not models to copy.
NOT_FLAGGED_BY_DESIGN = [
    "Use the brake to slow the train.",  # the command verb starts the only sentence
    "A rule for the yard. " + "word " * 24 + "end.",  # a sentence of exactly 25 words
    "The yard form. Write the car number on the top line now.",  # a closing order of nine words
    "Next train due at this station.",  # "next" naming the next train, not a step
    "Shows the train speed in scale miles per hour.",  # "Shows" with no help, look, or view after it
    "Starts the next train in the timetable.",  # acts on a train; the timetable is only named
    "Turns the cab light on or off for the engineer view.",
    "Turns the screen lights on or off.",
]


class HelpRules(unittest.TestCase):
    def test_good_entries_pass(self):
        for text in GOOD:
            with self.subTest(text=text):
                self.assertEqual(help_problems([("control", text)]), [])

    def test_entries_at_the_edge_of_a_rule_pass(self):
        for text in NOT_FLAGGED_BY_DESIGN:
            with self.subTest(text=text):
                self.assertEqual(help_problems([("control", text)]), [])

    def test_each_bad_entry_is_flagged_for_its_fault(self):
        for text, fault in BAD.items():
            with self.subTest(text=text):
                found = " ".join(message for _check, message in help_problems([("control", text)]))
                self.assertIn(fault, found)

    def test_every_rule_catches_a_bad_entry(self):
        for pattern, why in RULES:
            with self.subTest(rule=why, pattern=pattern.pattern):
                self.assertTrue(any(pattern.search(text) for text in BAD))

    def test_only_a_signal_may_show_a_quoted_aspect(self):
        self.assertEqual(help_problems([("control", 'The signal shows "Stop" until the route is lined.')]), [])
        self.assertTrue(help_problems([("control", 'The board shows "Stop" until the route is lined.')]))


class HelpOnAPage(unittest.TestCase):
    def test_a_bad_entry_is_reported_once_whatever_the_themes_and_views(self):
        body = (
            '<a href="#a">A</a> <a href="#b">B</a> '
            + '<button type="button" data-help="Explains the next control you tap.">What\'s this?</button>'
        )
        lines = run_tool(
            HEAD % ("", body),
            "--widths",
            "412",
            "--themes",
            "light,dark",
            "--looks",
            "a",
            "--checks",
            "help-text",
            "--jobs",
            "1",
        )
        self.assertEqual(len(of_check(lines, "help-text")), 1)

    def test_a_control_with_a_bad_entry_is_flagged(self):
        body = '<button type="button" data-help="Explains the next control you tap.">What\'s this?</button>'
        self.assertTrue(problems("help-text", "", body))

    def test_a_control_with_a_good_entry_passes(self):
        body = '<button type="button" data-help="Help for one control.">What\'s this?</button>'
        self.assertEqual(problems("help-text", "", body), [])


if __name__ == "__main__":
    unittest.main()
