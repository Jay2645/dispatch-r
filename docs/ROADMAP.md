# Roadmap

This page lists the pieces of Dispatch-R in the order they are built, with the
status of each piece.
What each piece must do is in [REQUIREMENTS.md](REQUIREMENTS.md); the reasons
for the order are in its section 2 ("Order of work") and in
[VISION.md](VISION.md). The order can change when the project's owner changes
it, and this file changes with it.

**Status words:** *done*; *in progress*; *next* (can be started now); *later*
(waits for work before it).

## Groundwork

| Piece | Status |
|---|---|
| Requirements, vision, contribution rules, and how work is reviewed | done |
| Architecture outline ([record 0001](architecture/0001-architecture-outline.md) and [record 0004](architecture/0004-architecture-outline-continued.md)) | done |
| Automatic checks: formatting, lints, tests, a browser build of the core, documentation, comment policy, private references, no `unsafe`, dependency licenses, each crate's oldest supported [Rust](https://www.rust-lang.org/) | done |
| A mirror of the repository on [Tangled](https://tangled.org/) (PROJ-2) | done |
| The choice of translation tool ([record 0002](architecture/0002-translation.md)) | done |
| The rules for label codes, layouts, and licenses ([record 0003](architecture/0003-label-codes-layouts-and-licenses.md)) | done |
| The look and navigation of the program: jobs and their Friendly names; the task search and one shared search with aliases; the Realistic and Friendly looks as modules for a region and an era; heralds and several railroads on one layout; and the words used (UI-15, UI-17 to UI-19, UI-21) | in progress |
| The screen checker (`tools/screen-check`): layout, accessibility with [axe](https://github.com/dequelabs/axe-core), contrast, wording, and speed checks, with long, short, and tall text, in [Chromium](https://www.chromium.org/), [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko), and [WebKit](https://webkit.org/), with a lint for web features that are not Baseline "widely available", in stylesheets, markup, the browser calls the screen code makes, and the WebAssembly features the compiled screens use (ACC-12) | in progress |

## Keep track of what you own and where each item is stored

| Piece | Status |
|---|---|
| Design mockup of the inventory screens, in both looks | in progress |
| Experiment: a web page written in Rust, loaded on a real phone over a home network with no internet. Is it small and quick enough? TODO: try the page on a real phone. The measurements so far come from simulated phones. (ORD-3) | in progress |
| Experiment: does real [JMRI](https://www.jmri.org/) accept a layout's folder that Dispatch-R has changed and saved? Tried on a copy: JMRI 5.2 and 5.16 both opened the folder and kept the change. (ORD-3) | done |
| The inventory model, from studying real JMRI folders ([record 0005](architecture/0005-inventory.md)) | done |
| One general interface for reading a layout, with everything about JMRI behind it in crates of its own ([record 0006](architecture/0006-reading-and-saving-a-layout.md), ARCH-9) | in progress |
| **Read-only inventory screen.** Opens a JMRI folder strictly read-only. Finds an item or set by its label code or road and number. Shows which box each item is in. Has pick lists ("all my hoppers") and suggests the next label code. Lists the bad-ordered items. For items in the shop, shows the stage of the work, such as "needs programming". Some folders already keep label codes in the road number or comment field. For a folder like that, the screen also has a "Still to find and label" list of the items with no code. Changes are still made in JMRI. Ships with an install guide. (ORD-2) | in progress |
| The rules for saving changes to a layout's folder ([record 0007](architecture/0007-saving-changes-to-a-layout.md)) | done |
| The rules for signing in, sessions, and roles ([record 0011](architecture/0011-sign-in.md)) | done |
| The rules for how the web page and other programs send changes ([record 0012](architecture/0012-the-public-interface.md)) | done |
| Sign-in, the permission check, and entry points | in progress |
| Writing to a layout's folder | in progress |
| A copy of everything to keep elsewhere (INV-57) | later |
| A guide to setting Dispatch-R up on a computer or in a container ([install.md](install.md)) | in progress |
| Inventory you can change: recording and moving. Record a new car with the next label code; move things and their boxes; bad-order them and keep their repair history; groups and pick lists; parts and supplies; move history; a trash for deleted records; rotation hints and a train builder; and routine care and documents. Everything is written back where JMRI reads it (INV-1 to INV-11, INV-13 to INV-26, INV-32, INV-33, INV-36 to INV-40, INV-42, INV-46 to INV-48, INV-50 to INV-55, INV-59) | later |
| Inventory you can change: collection views and imports. The collection by road and country, for sale, at a glance; an insurance report; spreadsheets in and out; tables with saved views; duplicates and equipment standards; and car cards (INV-28, INV-29, INV-31, INV-35, INV-43 to INV-45, INV-56) | later |
| Inventory you can change: storage planning. How full places are, what fits where, and a planner for setting up or reorganizing (INV-12, INV-41) | later |
| Inventory away from home: mark something bad-ordered, on the layout, or moved, or log what you bought, on a phone with no connection, and send it when back in reach; a read-only copy of the collection and the wish list on the phone, so "do I already own this?" works offline (INV-27, INV-30, INV-49); printed labels; photos through a photo library | later |

## Pick a train and run it

| Piece | Status |
|---|---|
| How Dispatch-R connects to a command station and stops every train through it ([record 0008](architecture/0008-hardware-connections.md)) | done |
| The rules for who may move a train, how a stop works, and when a switch may move ([record 0010](architecture/0010-train-safety.md)) | done |
| The track model ([record 0009](architecture/0009-track-model.md)) | done |
| The [LocoNet](https://www.digitrax.com/support/loconet/home/) license question, sent to [Digitrax](https://www.digitrax.com/); any terms Digitrax offers applied to the LocoNet crates (HW-8) | in progress |
| Roster, throttle, and phone throttle, with the simulated command station (INV-58) | later |
| LocoNet as the first hardware connection, and the [WiThrottle](https://withrottle.com/) server for existing throttle apps | later |
| The public interface opened to other programs, with API tokens (ACC-6, ACC-7) | later |

## Control the layout and share it

| Piece | Status |
|---|---|
| Switches, sensors, lights, and track power; locations from tag readers, with their moves kept in the history (INV-34, INV-46) | later |
| Guests driving from their own phones; people and permissions | later |

## Real railroading

| Piece | Status |
|---|---|
| Industries, routes, trains, car forwarding, manifests, and switch lists | later |
| Locomotive supplies: water, coal, and fuel, and where to take them on (HW-12) | later |
| Timetables and a fast clock that keeps a model date as well as a model time (UI-20) | later |

## Before decoder programming

| Piece | Status |
|---|---|
| The native protocol of [DCC-EX](https://dcc-ex.com/) as the second hardware connection, and the [IoTT](https://myiott.org/) Stick's extras | later |
| Moving a layout that JMRI runs today over to Dispatch-R without losing what [Home Assistant](https://www.home-assistant.io/) has stored about it | later |

## Program a locomotive

| Piece | Status |
|---|---|
| Converting JMRI's decoder and signal definitions into Dispatch-R's formats, with credit to JMRI (JMRI-6), as agreed with JMRI's maintainers ([requirements](REQUIREMENTS.md) section 17) | next |
| Reading and writing decoders, using the converted definitions (INV-58) | later |
| Speed matching | later |

## Tie into the smart home

| Piece | Status |
|---|---|
| Home Assistant and [MQTT](https://mqtt.org/) in both directions | later |
| The assistant interface (AI-1, ACC-13), with a security review before it is offered | later |
| Lights that follow the fast clock; accessories of every type | later |

## Shows and clubs

| Piece | Status |
|---|---|
| Checking a layout out to a show laptop and back; visiting equipment; a supervised public throttle; an arrivals board | later |

## Signals and dispatching

| Piece | Status |
|---|---|
| How track diagrams, signals, dispatching, and trains that run themselves work ([record 0013](architecture/0013-track-diagrams-and-signals.md) and [record 0014](architecture/0014-dispatching.md)) | done |
| A track diagram, signals that follow occupancy, the dispatcher's desk, the radio between crews, the dispatcher, and automated trains (HW-13), the reason a train is held (UI-30), a check that a train fits its track (HW-22), sending a train to a yard (HW-23), and track with overhead wire (HW-24) | later |
| A track plan brought in from [AnyRail](https://www.anyrail.com/) (HW-25) | in progress |

## Automation

| Piece | Status |
|---|---|
| Built-in recipes, [Node-RED](https://nodered.org/) nodes, [Python](https://www.python.org/) scripts, a top speed set by the slowest car (AUTO-9), and departure routines (AUTO-10) | later |

## Share the hobby

| Piece | Status |
|---|---|
| [AT Protocol](https://atproto.com/) records, operators from afar | later |

## Alongside the rest

| Piece | Status |
|---|---|
| Opening Dispatch-R from an icon with nothing set up, a visible Quit, and running from a USB stick (SETUP-2, SETUP-3, SETUP-6, SETUP-7, SETUP-8) | later |
| The Windows installer, the Dispatch-R window, and the icon near the clock (SETUP-4, SETUP-5, SETUP-10) | later |
| Starting a new layout from nothing (SETUP-3) | later |
| The Linux packages, the window, and the icon near the clock there (SETUP-4, SETUP-9, SETUP-10) | later |
| Automatic updates (HW-6) | later |
| Finding and installing other people's extensions (ARCH-7): files such as scripts, flows, and translations first | later |
| Loadable plugins, and then compiled plugins from the extension catalog | later |
| More LocoNet USB interfaces, and programming Digitrax boards | later |
