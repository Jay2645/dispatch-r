# Dispatch-R vision

Dispatch-R aims to do everything [JMRI](https://www.jmri.org/) does, with an
interface built around the railroader instead of around the software's
internals. JMRI is powerful but hard to find your way around: many windows,
tabs, and settings in places nobody would think to look. Dispatch-R should feel
simple, direct, and obvious.

This file is the picture of where the project is going. The exact
requirements are in [REQUIREMENTS.md](REQUIREMENTS.md). This file and the
requirements are kept current: when the direction changes, they change with it.

## The idea in brief

- **One program that you open like any other, or leave on all the time.** It
  holds your layout's data, talks to its hardware, and serves every screen as a
  web page: on the PC, on your phone, on a guest's phone. Nothing has to be
  installed on a phone.
- **Dispatch-R keeps working when the layout's power is off.** Inventory, the
  roster, and operations planning work with no command station connected. When
  the layout powers up, Dispatch-R reconnects by itself.
- **Your folder is a JMRI folder.** Open an existing JMRI folder and it works,
  and you can stop Dispatch-R and carry on in JMRI with nothing to export. If you
  use a different program, someone can write a module that lets Dispatch-R work
  with that program's data instead.
- **It runs where you run trains:** a Linux PC, a [Raspberry
  Pi](https://www.raspberrypi.com/), a Windows laptop at a show, a USB stick in
  a Windows PC, or a container on a home server. It may well build on a Mac, but
  it is not tested there.

## Guiding principles

These principles are the core of the project. Consider them first in every
decision.

1. **Railroader first.** The app is organized around what someone wants to do
   ("run a train", "find that boxcar"), not around subsystems.
2. **Screens match real railroad jobs.** Each job has a Realistic look,
   modeled on what the real job uses and drawn as those real objects look
   (every element of the job's working surface is something that exists in
   real life), and a simplified Friendly look. The Realistic look presents a
   real railroad, and the Friendly look presents a model railroad. The looks do
   the same things, each in a way that fits its own world, and while both are
   switched on you can switch between them at any time. The realism is
   selectively compressed, as modelers compress scenery: jobs a model
   railroad does not need apart are merged.
3. **Obvious over configurable.** The defaults are chosen so that the common
   task needs no setup, and the advanced settings stay out of its way. Every
   screen is plain and obvious to someone who is not at home with computers:
   large targets, whole cards to tap, and only the words that are needed.
   Press the help key on any screen for a tour that explains each control.
4. **Made for everyone.** Model railroading is for everyone, and Dispatch-R
   strives to support inclusion. Many model railroaders are older or have a
   disability; some may no longer travel to shows or visit friends' layouts. Every
   screen, in every look, works with a screen reader, a keyboard alone, assistive
   devices such as controllers, large text, high contrast, reduced motion, and
   any type of color vision, to the
   [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/) 2.2 AA standard,
   enforced with automated project-level checks. It goes further than the
   standard where people need it: each person can choose a font and spacing
   made easier to read, the program does the math, numbers can come with
   words or gauges for anyone who finds them hard, and a new account starts
   with an optional walk-through of their settings. People can also run the
   layout from somewhere else. One person can drive a train while watching a
   webcam. Another person can be the dispatcher and talk to the crews over a
   simulated radio.
5. **Any device, and guests install nothing.** A friend drives from their own
   phone by opening a web page or scanning a code. Throttle apps people already
   use keep working. Every screen is made for a phone as much as for a desktop
   computer, and is tried on both, in each major browser engine:
   [Chromium](https://www.chromium.org/),
   [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko)
   ([Firefox](https://www.firefox.com/)), and
   [WebKit](https://webkit.org/) (Safari), using only web features those
   browsers have all had for about two and a half years.
6. **Works offline and owns its data.** At home or at a show, Dispatch-R needs
   no cloud account and no internet, and every online feature is an opt-in
   extra.
7. **Safe by default.** Safety comes first on the railroad, and on the server
   too if the program is hosted. Every screen that can move a train has an
   emergency stop, and one set of permissions covers every way of moving a train
   through Dispatch-R, so that nothing moves a train without having been given
   the permission to.
8. **Hardware plugs in.** [DCC-EX](https://dcc-ex.com/) and
   [Digitrax](https://www.digitrax.com/)
   [LocoNet](https://www.digitrax.com/support/loconet/home/) first, behind one
   common interface, with a built-in simulated command station for trying
   things out.
9. **Built from small pieces.** The core is tiny. Each feature, each hardware
   connection, and each integration is a module, and each module lists the
   modules it builds on. Any of them can be switched off or left out, and a
   module switched off in settings leaves no trace on any screen except its own
   entry in the list of modules, where it can be switched back on. Switching
   off the Realistic module means no Realistic look. The protocol and
   file-format pieces are stand-alone [Rust](https://www.rust-lang.org/)
   crates the hobby can reuse. Other people can add their own modules, either
   built in or loaded as plugins.
10. **Lean on what already exists.** When something already built does a job
    better than we would and has a workable interface, Dispatch-R connects to
    what exists instead of rebuilding it. Examples are
    [Node-RED](https://nodered.org/) for visual automation, a photo library for
    photos, and [Home Assistant](https://www.home-assistant.io/) for the smart
    home. When a published Rust crate does most of a job, Dispatch-R uses that
    crate instead of rewriting the code. Note that dependencies must be audited
    for safety and security, and if an unpatched CVE is found in a dependency it
    must be mitigated right away, even if it means we roll our own version
    (temporarily or permanently).
11. **Work with JMRI.** Dispatch-R writes a JMRI folder the way that makes the
    most sense to JMRI, so the two can share a layout's folder. JMRI is
    the program that Dispatch-R supports. It connects through a general
    interface, so other people can add support for more programs.
12. **Every word can be translated.** Language and regional railroad practice
    are settings, thought about from the first screen. A module can bring a
    region or an era: a 1950s railroad's Realistic screens look like the 1950s.
    Each module provides its own translations. A language ships only when it is
    complete, so nobody is left with a half-translated screen.
13. **Safe Rust.** No `unsafe` in any code we control or any interface we
    provide, and we avoid it wherever possible elsewhere. Loadable plugins
    and user scripts are the only exceptions, and you have to turn each one
    on.
14. **Permissive license (MIT or Apache-2.0).** JMRI compatibility comes from
    matching its file formats, protocols, and behavior, never from copying its
    code.
15. **An open book to build on.** Dispatch-R does not decide what you may do
    with it. A script is ordinary [Python](https://www.python.org/), the
    interface covers everything a person can do, and extending it beyond what
    we thought of should be easy. Extensions other people make can be found
    and installed from inside Dispatch-R. Whoever installs one takes the risk.
16. **Using it is fun.** Small details make the software simply fun to use.
    Every screen has playful touches and fun details that make the program
    feel tactile and enjoyable by default, with a "friendly" standardized
    version still provided for those who prefer it.
17. **Built for every size.** Every design is tried against the largest
    layouts, such as
    [Miniatur Wunderland](https://www.miniatur-wunderland.com/)'s, as well as
    against a shelf of cars.

## The jobs

The app is navigated by job (in the Friendly look each job also has a plain
name, such as Settings for the office), and the home screen opens with "What
do you want to do?": type a task and it is found, wherever it lives.
Realistic looks follow North American practice first; a region setting is
there from the start so other practice (British, for example) can be added
later.

| Job | Work | The Realistic look |
|---|---|---|
| **The cab** | Drive a train | A locomotive's controls, matched to the locomotive (a steam engine's backhead, a diesel's control stand), looking out through the cab's windshield where the locomotive has a camera, so someone hidden away or in another city can drive from one screen. The Friendly look is the type of handheld throttle that railroaders already use. The cab is a throttle, with no 3D train simulation. |
| **Conductor** | Work the train: its paperwork, its switch list, reporting in | A conductor's switch list on a clipboard, and reports called in to the dispatcher |
| **Dispatcher** | Run the railroad: line routes, clear signals, issue track warrants, keep the train sheet, answer crews | A real dispatcher's desk: a CTC machine or a modern dispatch display, where automated trains are simply more trains to dispatch. The dispatcher's desk is the model case for the realistic screens. A dispatcher can also hand someone a local panel for one place, as an interlocking tower would have. |
| **Yardmaster** | Sort cars and make up trains | Yard lists and track boards |
| **Superintendent** | Plan operations: routes, trains, timetables, schedules, and the trains that run themselves | The superintendent's timetables and bulletins |
| **Engineering** | Build and maintain the layout: the track diagram, signals, switches, sensors, and automations for lights, crossings, and accessories | A drafting table of blueprints |
| **The shop** | Inventory, repairs, the locomotive roster, decoder programming, speed matching | The paperwork a railroad keeps: bad-order cards, repair-track lists |
| **The office** | Run the company: set up connections, people, integrations, the layout's name, and each railroad's name and herald | The railroad's general office, where management and the bookkeepers sit, which in practice means forms and ledgers. |

An arrivals board and other displays for onlookers work at a show and at home
when showing the layout to friends. They stand apart from the jobs.

## What a railroader will be able to do

In the order it is being built:

| | Goal | Notes |
|---|---|---|
| 1 | **Keep track of what you own and where each item is stored** | Every locomotive and car can have a place: on the layout, a shelf, a box, a bag packed for a show. Find it by its label code or road and number, get a pick list ("all my boxcars"), inventory a new car quickly, and log a bad order without breaking stride. |
| 2 | **Pick a train and run it** | Roster with pictures, one tap to a throttle on PC and phone. |
| 3 | **Control the layout and share it** | Switches, sensors, lights, simple routes, and a code you can hand a friend so that they can drive. |
| 4 | **Real railroading** | Industries, routes, trains, car forwarding, manifests, switch lists, timetables, a fast clock, and, if you want it, locomotives that need water, coal, or fuel along the way. |
| 5 | **Program a locomotive** | Read and write decoder settings on the programming track or on the main, with the handful people change first up front; identify a locomotive set on the programming track; and an easy way to speed match two locomotives. |
| 6 | **Tie into the smart home** | Home Assistant and [MQTT](https://mqtt.org/) in both directions; lights that follow the fast clock; accessories of every type. |
| 7 | **Signals and dispatching** | A track diagram, signals that follow occupancy, routes lined by tapping where they start and end, the dispatcher's desk, and a radio between crews, the dispatcher, and automated trains. You can bring in a track plan you drew in [AnyRail](https://www.anyrail.com/). |
| 8 | **Automation** | Trains that run themselves, visual flows, scripts. |
| 9 | **Share the hobby** | Optional [AT Protocol](https://atproto.com/) records, and friends operating from afar. |

The table gives the broad order. Some work comes earlier than the
table suggests. The second hardware connection (the DCC-EX native protocol,
after LocoNet) and the first slice of the Home Assistant work are
both built just before decoder programming. The first AT Protocol records
can also come earlier if wanted.

## Inventory tracks the physical thing

- **Places nest** as deep as you keep them: a box can sit in a tub, the tub in
  a tote, the tote on a shelf, and the shelf in a room. A model in its box is
  wherever the box is; a model out of its box has its own place, and its box
  stays where it is. You can record how much a place holds, so Dispatch-R can
  suggest where a new car fits. You can give a place a short name too, for
  screens with little room for text, such as an arrivals board.
- **An item or set can have a short label code,** and you can always type it.
  Labels are recommended, but you can use no labels at all, write
  the code on a removable label, or add the road and number. Printed QR labels
  are an optional shortcut. Nothing has to be stuck to a model or its original
  packaging, so resale value is safe.
- **Where a thing is and what is wrong with it are separate facts.** A car can
  be bad-ordered and still have a home.
- **Logging a bad order is quick enough to do in the middle of a show:** pick
  a preset reason, to which you can add your own, and attach a photo or a note
  if you want one.
- **Something you have just bought can be recorded before you decide where it
  goes.** It waits in intake, the shop's stage for things received and not yet
  sorted out, until you place it.
- **The shop has stages as well as faults:** intake, needs programming, needs
  a test run. Routine care (cleaning wheels, servicing a locomotive) can be
  kept as well, with what is due listed there.
- **Photos:** ask for every photo of a locomotive or car. The pictures live in
  a photo library that already does that job well,
  [Immich](https://immich.app/) first. Dispatch-R shows them with the item's
  record and links to them in the library; the photos stay there.
- **Pick lists narrow down easily.** You can narrow a list by type, road, and
  model maker. You can also narrow a list of locomotives by steam or diesel, and
  by the builder of the real locomotive.
- **Each piece of rolling stock shows the rows you choose.** One piece can have
  rows of its own. If you want, those rows are added by default to every piece
  you record after it.
- **A new car takes a minute to record.** Dispatch-R fills in the car's length
  from its type. You can also give the length in scale feet or measure the model
  in inches or centimeters. Every scale works, and one collection can mix them.
- **Packing for a show is a list you work through:** tick what you take, then
  move everything taken to the go bag in one step, and afterwards put it all
  back in one step.
- **Any list can be a table** with the columns you choose and with charts and
  counts by any field. You can save these tables as your own views. Repeated
  label codes, road numbers, and decoder addresses are flagged, and a layout or
  club that sets standards (couplers, wheels, weight) gets a list of what still
  falls short. Car cards for operating sessions print straight from the
  collection.
- **Dispatch-R helps you pack for a show.** As you add models, it shows
  the weight so far and the room left in each carry case. It also lists
  the trains you could run with what you have packed. A second list shows
  the models that have not been out in a while. A group of cars can have a
  target size on the wish list ("autoracks: 25").
- **Nothing is lost by accident.** Every move is kept as history. A deleted
  record waits in a trash until you empty it. You can copy everything in one
  step, to keep elsewhere. Spare parts are counted too, and you type a price as
  you paid it, in any currency. Dispatch-R shows about what it was worth in your
  own currency when you bought it.
- **Search accepts other names.** Searching for "Santa Fe" finds ATSF. You can
  add your own aliases. Every list uses this one search.
- **Away from home,** your phone can still log what you buy and mark
  something as bad-ordered, placed on the layout, or moved. The phone hands
  these changes to Dispatch-R once the two are back in touch. The page has to be
  saved to the phone beforehand, which in turn needs your layout to have an
  HTTPS address. A read-only copy of your collection and wish list is saved with
  the page, so "do I already own this?" works with no connection, and it is
  refreshed whenever the phone is back in touch.

## Living with JMRI

- Anything JMRI has a concept for is saved in the files JMRI keeps, where JMRI
  expects them. The one exception is the drawing of a track diagram (see "If you
  are coming from JMRI"). If JMRI's files cannot take a change now, for example
  because JMRI is using them, Dispatch-R still saves your change. Dispatch-R
  writes the change to JMRI's files when they can take it. Until then, JMRI
  shows the old value. A copy of what only Dispatch-R keeps is in a subfolder
  JMRI ignores. Anything in the files that Dispatch-R does not use is left
  alone.
- The folder can sit on a network share.
- JMRI's decoder and signal definitions are converted into formats made for
  Dispatch-R and shipped with it under the project's license, so they are there
  at a show with no download. Each converted file starts with a short
  comment crediting JMRI (jmri.org), and the documentation credits JMRI®
  near the licensing information. JMRI's maintainers agreed to this on the
  public jmriusers list. JMRI's original files are never copied into the
  repository.
- When Dispatch-R opens a folder holding something it will not run or show,
  it warns you at once. You can find a list of these things below, in the
  section "If you are coming from JMRI".
- **You can lose changes in these ways:**
  - Running both programs on the same folder at the same moment. If JMRI changes
    a file that Dispatch-R was about to save, Dispatch-R writes nothing to
    JMRI's files until JMRI is closed and you confirm which version is accurate.
    Dispatch-R checks for changes just before every save, but a save by JMRI in
    the instant between that check and the write can still be lost.
  - Opening the folder in Dispatch-R again after you used it in JMRI. Dispatch-R
    loads the values in JMRI's files. If a value in the files is different from
    the one you set in Dispatch-R, Dispatch-R uses the value in the files.
    Dispatch-R also lists your changes that were undone. You can apply them
    again. If JMRI changed a value while your own change to it was still
    waiting, you pick one of the two.
  - A layout checked out to a show laptop replaces the home copy when it is
    checked back in. In the meantime, Dispatch-R does not write in the home
    copy, and the changes that you make at home wait. If the laptop is lost, you
    can cancel the check-out and work on the home copy again. You then lose the
    changes that were made on the laptop. JMRI has no record of a check-out, so
    if the home copy was changed in JMRI while the layout was away, Dispatch-R
    warns before the check-in replaces it.
  - Losing the disk of the computer that Dispatch-R runs on. Dispatch-R saves
    each change on that disk first, and copies it to the layout's folder a few
    seconds later. If the disk fails before that, the change is lost. If
    Dispatch-R cannot write in the folder, for example because a network share
    is down or because you handed the layout to JMRI, the copy of the change
    waits. Dispatch-R writes that copy when the folder can be written again.
  - Losing power on a file server that holds the layout's folder, right after a
    save. Dispatch-R also keeps your changes in its data folder. When Dispatch-R
    starts or gets a lost connection back, it checks the saves from the 10
    minutes before it lost touch with the file server. If a file is exactly as
    it was before one of those saves, Dispatch-R saves the change again. If the
    file holds something else, for example a newer change from JMRI, Dispatch-R
    leaves the file alone. Then you see both versions and pick one. If the file
    server lost older changes, Dispatch-R lists them. You can apply them again.
    You lose changes for good only if the file server and the database of
    Dispatch-R both lost them.
  - Keeping the data folder of Dispatch-R on a network share. Dispatch-R warns
    you at every start. If the connection or the file server fails at the wrong
    moment, the data can be damaged. Dispatch-R then offers to go back to the
    last copy in the layout's folder. You lose the changes that you made after
    that copy. Sign-ins have no copy there. If they are damaged, you need your
    own backup of the data folder, or you set up Dispatch-R again. If the
    layout's folder is on the same file server, one failure can damage the data
    and the copy. If two running copies of Dispatch-R share one data folder,
    changes can also be lost.

## Hardware

- **DCC-EX** and **Digitrax LocoNet** come first. Both connect over the network
  and over USB.
- The **[IoTT](https://myiott.org/) Stick** is a named target: found on the
  network, used as a way onto LocoNet, and its [PurpleHat](https://myiott.org/) read for speed
  measurement.
- Dispatch-R is a **polite guest on LocoNet.** It shows trains run from
  handheld throttles and does not take a locomotive away from one.
- **Each manufacturer's system is a separate piece.** LocoNet support is written
  independently. The code is written from Digitrax's published Personal Edition
  and other public descriptions. The code is published under the project's
  license, as other open-source LocoNet projects are, and the license question
  has been put to Digitrax. The rest of Dispatch-R builds and runs without it, and
  without any other manufacturer's protocol. If one ever had to be withdrawn,
  the rest would be untouched.
- Other command stations follow as people ask for them.
- **Every connection can be watched.** For troubleshooting, the messages on
  each connection can be shown in plain words, with their raw bytes, and
  saved to share when asking for help.

## Safety

- Dispatch-R is potentially exposed to the open internet. It uses secure
  practices to keep the hosted server as safe from attackers as possible, and to
  keep devices and data safe.
- Emergency stop is on every screen that can move a train through Dispatch-R,
  such as a throttle, the dispatcher's desk, a local panel, speed matching, or
  sending an automated train. Emergency stop is one button that sets the speed
  of every train to zero. The emergency-stop button in a throttle app does the
  same. Any other screen that can switch track power on has a compact stop key
  beside the power switch while power is on or its state is unknown. If a
  handheld throttle talks straight to the command station, the command station
  decides what the stop button on that throttle does. When Dispatch-R makes an
  emergency stop, every screen and every program connected to Dispatch-R is
  told. If an automation was driving a train, the automation has to ask for the
  locomotive again before it can move the train. The automation gets the
  locomotive back only once the stop has been cleared by a person or a program
  you have given the permission to clear it.
- Every way of moving a train through Dispatch-R, whether a screen, a throttle
  app, Home Assistant, a flow, a script, or an assistant, goes through the same
  permission check.
- A throttle app cannot prove who it is, so the role it is given is for
  convenience and cannot keep anyone out. On the local network, any
  throttle app can do whatever you allow any device to do, because it can
  take another device's name. To keep its limits, a throttle for the public
  is offered as a web page only, and has a speed cap and a time limit.
- **Moving trains is a permission, and nothing has it until you give it:** to
  a person, a guest, a program, or an automation.
- **Switching track power on needs that same permission,** because a command
  station can start trains again when it powers up. The permission to move
  trains is also needed to start the fast clock, switch its module on, or change
  its speed or time while trains run by the clock, because trains on the
  timetable may set off.
- A person's controller that drops off, such as a phone leaving Wi-Fi, has its
  trains stopped. A setting makes that a stop of every train, and for a remote
  operator, who is not in the room to say where their train stopped, that is
  what it starts at. A remote operator is one reaching Dispatch-R over the
  internet at the time.
- **When Dispatch-R itself has to stop a train, it usually stops every train.**
  Not every part of a layout can be seen, and a train stopped out of sight is
  there for one that kept running to hit. Dispatch-R stops every train in these
  cases:
  - Someone switches off a module that is driving trains.
  - The operating system, a container, or a person tells Dispatch-R to stop or
    restart while it is driving trains.
  - Dispatch-R comes back from a crash within a short time limit and finds that
    it had been driving trains. If it comes back later, the screen names those
    trains and shows the emergency stop beside them.
  - The computer gives notice that it is about to go to sleep while Dispatch-R
    is driving trains.
  - While it is driving trains, Dispatch-R loses its connection to something
    that trains depend on. For example, trains depend on command stations,
    detectors, and switches. If the lost connection has only lights or sound on
    it, the trains keep running.

  If it was driving nothing, it does nothing. If a program loses its hold on a
  train it was driving, Dispatch-R stops that train. Dispatch-R also stops each
  train that could run into the program's train. All the other trains keep
  running. If Dispatch-R cannot tell which trains could run into the program's
  train, Dispatch-R stops every train. One setting makes Dispatch-R stop every
  train when a person's controller drops off. If that setting is off, Dispatch-R
  stops only that person's trains. If track power goes off under a train that a
  person is driving, Dispatch-R sets the speed of that train to zero. Dispatch-R
  leaves the other trains alone. If track power goes off under a train that a
  program is driving, Dispatch-R stops every train.
- After a restart Dispatch-R never turns track power back on or resumes a
  train by itself.
- **What Dispatch-R cannot police:** anything that reaches the track without
  going through it. A handheld throttle that talks straight to the command
  station, a network port built into the command station, the servers that an
  IoTT Stick runs, and anyone who can publish LocoNet messages to an MQTT broker
  are all outside its rules. Dispatch-R warns you when it finds a way
  around its rules, such as a command station or a Stick that accepts
  connections from the network. The warning explains how to turn those
  connections off.
- If Dispatch-R itself crashes, trains keep their last speed. A helper computer
  that loses the server stops the trains on its own part of the layout. Every
  layout needs a stop within reach that does not depend on Dispatch-R: a button
  on the command station, a handheld throttle, or the power switch.

## Phones and guests

- A phone opens the Dispatch-R web page, with no phone app to install.
- [Engine Driver](https://enginedriver.mstevetodd.com/) and
  [WiThrottle](https://withrottle.com/) apps connect unchanged, and the server
  they connect to can start by itself whenever Dispatch-R starts. Those apps
  have no sign-in of their own, so Dispatch-R offers them on the local network
  only.
- Everything essential works over plain Wi-Fi with no internet and no
  certificates, because that is what a show is like.
- If you want to reach your layout over the internet, you can put it behind your
  own HTTPS address. Then you can run your layout from anywhere. Almost
  everything works the way it does at home. A few actions are riskier, such as
  installing a plugin or editing a script. To use those over the internet, first
  turn on a setting while you are at home. Every address asks for sign-in or an
  invite, apart from a short, stated list (the sign-in page itself, for one),
  and nobody needs an account anywhere else.

## Clubs and shows

Easy operation for train clubs at shows is a design goal.

- No internet and no venue Wi-Fi needed: a travel router and a laptop.
- The layout goes to the show as one folder that is checked out to the laptop
  and checked back in afterwards. While it is out, the changes that you make at
  home wait.
- Members check a locomotive in for the day, keep the throttle apps they know,
  or skip signing in altogether and use the throttles the club already has.
- The computer at a club can be open to every member, with nobody signing in at
  it. A member can tap a name there. The history then shows that name beside the
  work, and marks the name as not verified.
- An install has no owner. Several people can hold every permission. If none of
  those people is still around, whoever keeps the computer can get the club back
  in with a one-time link.
- The public can get a supervised "drive this train" throttle with a speed cap
  and a time limit.
- When a visiting member's car breaks, the bad order follows it home to its
  owner: as a slip they collect from the show laptop on their own phone before
  they leave, or on paper.
- Show and session dates work with the calendar a club already keeps.

## Home Assistant and the smart home

Dispatch-R and Home Assistant are two-way partners, and the integration aims
high. None of it is needed: everything else works with no smart home at all,
as at a show.

- **Your layout in Home Assistant:** every locomotive as a device, track
  power, track current, switches, sensors, the fast clock, a "layout sun", and
  trains and their status.
- **Your home in Dispatch-R:** any Home Assistant light, plug, sensor,
  speaker, or camera can be a layout accessory. Room lights follow the
  layout's day and night; a speaker announces arrivals; a camera feeds the cab
  view.
- **Home Assistant can run the layout too.** Under the same permissions and
  safety rules as a person, its automations can manage trains, timetables,
  schedules, and dispatching.
- **Everything is switchable.** Each type of thing that Dispatch-R adds to Home
  Assistant has its own toggle. To-do lists, calendar entries, and
  notifications stay off until you turn them on, because they could clutter your
  day.

## Automation

- **Common jobs are built in,** with ready-made recipes (shuttle, loop, station
  stops) and trains the dispatcher runs automatically. Anything that keeps
  trains from colliding lives here.
- **Sending a train is simple.** Pick a yard, and Dispatch-R picks a free track.
  If you record the lengths of your tracks, it also checks that the train fits.
  If a train cannot leave, the dispatcher sees why, with the fix beside the
  reason.
- **If you want, trains can run more like real ones.** A train can keep to the
  top speed of its slowest car. Electric locomotives can stay on track with
  overhead wire. A departure can start with an announcement and the horn.
- **Visual flows are Node-RED itself,** with a set of Dispatch-R nodes. Use the
  Node-RED you already have, Home Assistant's, or let Dispatch-R set one up.
- **Flows built for LocoNet should keep working.** Dispatch-R speaks LocoNet
  over MQTT, which existing Node-RED flows for LocoNet layouts use. A flow
  that sends LocoNet messages straight to the broker reaches the track without
  passing Dispatch-R's permission check, so the broker needs access rules of
  its own.
- **Scripts are Python.** The aim, if a check of the licensing allows it, is a
  scripting interface that follows the calls JMRI scripts commonly use, so
  that simple JMRI scripts can be converted. Ones that build Java windows
  cannot. Someone could still build a plugin in the future that enables such
  support.

## An AI assistant, if you bring one

Dispatch-R has no AI of its own. It offers an interface through which an
assistant can do anything a person can: set Dispatch-R up, run it, run a
train, help program a decoder, and act as dispatcher or crew. How much an
assistant may do is set by the permissions you give it, and it obeys
the same safety rules as everyone else. If you say "Set the Super Chief to 50",
the assistant sets that train's throttle to 50%. If you say "send the Super
Chief to Chicago", the assistant starts an automated run to Chicago. A person
can start the same run from a screen. If an assistant starts a train and the
conversation then ends, the train keeps running.

The same interface is open to your own programs, each with its own revocable
token and its own permissions. An assistant you trust can be allowed to issue
tokens itself, so it can, for example, connect Dispatch-R to Home Assistant
for you.

## AT Protocol, if you want it

AT Protocol support is optional, and everything else in Dispatch-R works without
it. You switch on each type of record that you want to publish. If AT Protocol
support is on, you can sign in with it, and Dispatch-R writes records to your
own PDS.

- **Each type of record has an audience:** everyone, a group, or only you.
  Records for a group or for yourself need a server that supports AT
  Protocol's permissioned data. If a server lacks it, those records are
  simply not published; they are never made public as a fallback.
- **For everyone to see:** a profile of your layout and its railroads, your
  roster with its pictures, a log of trains run. You choose which of these to
  publish.
- **For a club or crew:** sessions, crew lists, RSVPs, show dates.
- **Between layouts:** a car that you forward from your layout arrives on a
  friend's layout.

## If you are coming from JMRI

A few things JMRI does are done differently here, or left to JMRI:

- JMRI's Logix and LogixNG rules, and its [Jython](https://www.jython.org/)
  scripts, do not run in Dispatch-R. They stay in your folder and still run in
  JMRI, but whatever they did for your layout (a script run at startup, say)
  stops while Dispatch-R is in charge. For the same jobs Dispatch-R offers its
  own recipes, Node-RED, and Python. A simple script may be convertible.
- A track diagram you edit in Dispatch-R does not change the drawing in JMRI's
  Layout Editor, though the blocks and signals behind it are written back.
- A program that talks to JMRI's web or JSON interface still needs JMRI.
  Throttle apps are not affected.
- Command stations other than DCC-EX and LocoNet come later, as people ask.

The intention is that Dispatch-R is fully moddable and supports user plugins,
so the community at large is welcome to develop plugins for Dispatch-R that
fill these gaps.
