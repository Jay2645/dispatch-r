# Dispatch-R requirements

What Dispatch-R is meant to be, as the project's owner has set it out. Every
design and every change is measured against this file.

## How this file is kept

- **It states the current position only.** When the owner changes or adds
  something, this file and [VISION.md](VISION.md) are updated together, so
  that VISION.md reflects everything agreed. The text carries no dates, no
  "previously" and no mention of reviews.
- **The owner sees every change to this file,** old line and new, so that a
  misheard requirement is caught by the one person who can catch it.
- **Each requirement has an ID** such as `INV-3`. IDs are never renumbered or
  reused. New ones go at the end of their section. A withdrawn one is deleted.
- **This file says what is wanted.** How it is built is in the decision
  records under [architecture/](architecture/README.md).
- **These are the project's goals, and only its owner changes them.** The
  owner is whoever maintains the repository that changes are finally meant
  for. Someone working in their own copy may want something different there,
  but a change sent back to the project is measured against this file.
- **It stands on its own.** Nothing here depends on a document that is not in
  this repository. Section 17 lists the design decisions already made, so they
  are not reopened by accident.
- **Nothing personal is in it,** or in any other committed file: no names, no
  addresses, nothing about anyone's home, network, layout, collection or club.
  PROJ-5 lists the three places where a name may appear. Whoever runs a copy
  of this project keeps such details in files named `*.local.md`, which are
  never committed.

## Words used here

- **Layout:** one model railroad, or a collection kept without track: its
  track, if any, and everything that goes with it (the equipment, where it
  is stored, the people). Dispatch-R keeps a layout as one folder, laid out
  as [JMRI](https://www.jmri.org/) lays out a profile, with its own name and
  its own scale.
- **Railroad:** one of the railroads a layout models, real or made up, with
  its own name, herald, paperwork, region and era. A layout models one
  railroad or several (UI-15).
- **Box:** the packaging one item or set came in, such as the box a locomotive
  was sold in. N scale calls it a jewel case, and screens say so for N-scale
  items (UI-9). A code on its label is that of the item or set it belongs to.
- **Container:** anything that holds boxes or loose models for storage or
  travel, such as a tote, a tub, a drawer or a foam carry case. Any container
  kept for storage, carry cases included, may have a container code of its own
  (INV-23).

## 1. The goal

- **GOAL-1.** Dispatch-R does everything [JMRI](https://www.jmri.org/) does,
  over time, with a much better interface. JMRI is hard to find your way
  around: many panels and tabs, and things tucked away in odd places.
- **GOAL-2.** The railroader comes first. All of these should be simple,
  straightforward and obvious:
  - picking a train to run;
  - "programming a new train", which means setting up a new locomotive's
    decoder;
  - managing track switches, and talking to command stations such as
    [DCC-EX](https://dcc-ex.com/) and [Digitrax](https://www.digitrax.com/);
  - getting new rolling stock: categorizing it, storing it on or off the
    layout, recording which industries it serves;
  - generating manifests and doing "real" railroading;
  - syncing smart lights to the fast clock;
  - managing accessories;
  - connecting to [Home Assistant](https://www.home-assistant.io/) and
    [MQTT](https://mqtt.org/);
  - managing signals;
  - acting like a real train dispatcher;
  - automating trains;
  - having a friend drive a train from their own phone, or by visiting a
    website.
- **GOAL-4. Lean on what already exists.** This is a standing principle. If
  something already built does a job better than Dispatch-R would, and has a
  workable interface, Dispatch-R connects to it and does not rebuild it.
  [Node-RED](https://nodered.org/) for automation is one case; a photo library
  for photos is another. The same goes for crates: if a published crate
  already does most of what is wanted, Dispatch-R adopts it, and if need be
  adds a helper crate of its own on top for the rest. Dependencies are
  audited for safety and security, and an unpatched security flaw found in
  one is mitigated as soon as possible, even if that means replacing it with
  our own code, for a while or for good.

## 2. Order of work

- **ORD-1.** Inventory comes first, before driving trains. The rest of
  operations does not have to come with it.
- **ORD-2.** The first usable thing is a read-only inventory screen.
- **ORD-3.** The two riskiest bets are tested early, before much is built on
  them: that a web page written in [Rust](https://www.rust-lang.org/) works
  well on a phone, and that real JMRI accepts files Dispatch-R has written.
- **ORD-4.** After inventory: the basics (roster, throttle, phone throttle,
  turnouts, power), then operations, then decoder programming, then smart
  home, then dispatching with automation.

## 3. Hard rules

- **RULE-1. No `unsafe`.** In the owner's words: "any API we provide and any
  code we control does not use `unsafe`, and we avoid `unsafe` functions
  whenever possible elsewhere." Try everything else before writing unsafe
  code. Two carve-outs are allowed, because the user switches each on
  deliberately: loading plugins, and running user scripts.
- **RULE-2. License.** The project is `MIT OR Apache-2.0`. The license can be
  changed as needed, for the whole project or for one crate. A change is made
  with the owner's agreement, and keeps to the terms under which anyone else
  has contributed.
- **RULE-3. JMRI's code is off limits; JMRI compatibility is wanted.** JMRI is
  licensed under version 2 of the GPL only (with a linking exception), so its
  source is never copied or translated. Reading and
  writing JMRI's files, speaking its protocols and matching its behavior are
  all part of the project. Licensing must not come back later as "we can't do
  this, it is too close to JMRI".
- **RULE-4. While developing and testing: no real hardware, and no live data,
  by default.** Tests and development use simulated command stations. Nothing
  under development writes to a layout's folder that someone actually uses
  until its owner says so; it is tried on a copy first. Reading such a folder
  is fine.
- **RULE-5. The screens are written in Rust,** not in a JavaScript framework.
  Section 17 lists the pieces that other people's rules force into another
  language.

## 4. JMRI compatibility

- **JMRI-1.** A new Dispatch-R project does not depend on JMRI in any way.
- **JMRI-2.** Someone can close Dispatch-R and switch to JMRI with no
  friction. There is no "export" button.
- **JMRI-3.** Someone can open an existing JMRI folder and it just works.
- **JMRI-4.** How the internals achieve that is open. Dispatch-R may keep
  extra data that JMRI does not read.
- **JMRI-5.** Dispatch-R runs from a folder hosted on a network share (SMB)
  without issues.
- **JMRI-6.** JMRI's decoder library should be usable with as little friction
  as possible, including at a show with no internet. The definitions can
  always be brought up to date: Dispatch-R ships a converted set, under its
  own license and crediting JMRI (section 17), can fetch and convert JMRI's
  latest decoder and signal definitions on demand when online (an opt-in, off
  until someone switches it on, like every online feature), and can import
  them from a JMRI installation or a downloaded archive when offline. It shows
  how old its set is, and keeps the shipped set as the fallback. The project
  keeps a script that does the same fetch and conversion and shows what
  changed, for review before each release.
- **JMRI-7.** Where a JMRI feature is left out, the documents say in plain
  words what a user loses.
- **JMRI-8. Work with JMRI.** As a guiding rule, look at how JMRI will
  interpret the data, and always provide it in the way that makes the most
  sense to JMRI. Conventions that help JMRI, such as carrying a label code in
  a car's road number, are fair game. What is not: renaming the road names or
  numbers a person entered, behind their back, to steer JMRI.

## 5. Screens

- **UI-1.** Each screen emulates the real-world railroad job it stands for,
  wherever that is possible. The realism is selectively compressed, the way
  modelers compress scenery: where a real railroad splits work among people
  that a model railroad would not (a tower operator beside the dispatcher,
  for one), the jobs are merged.
- **UI-2.** Where a screen stands for a real-world job, it has a realistic
  version and a user-friendly version, among the looks that are switched on:
  with the Realistic module switched off, there is no Realistic look. Which
  one a person sees is their own setting, kept in their personal menu. The two
  always show the same information, offer the same functions and allow the
  same changes. Beyond presentation, how a change is made may differ where
  that fits the look's purpose: the Friendly look works like a model
  railroad's panel (press a button and it happens), the Realistic look like a
  real railroad (set things up, then send). A throttle's controls, the
  emergency stop, a signal set to stop, any request whose only effect is to
  stop a train or bring its speed to zero, and turning track power off act at
  once in both. A stop discards the person's own staged changes that would
  undo it, and any other staged change that would undo a stop made since it
  was set up, whoever made the stop, is shown as a conflict when sent. A
  signal sent with other changes set up together is never cleared until every
  switch in its route is lined, as HW-18 counts it. Changes set up and sent
  together are never partly carried out without the person being shown exactly
  which parts went through, and switching looks never sends them; how is set
  out in [0001](architecture/0001-architecture-outline.md) section 8.
- **UI-3.** The dispatcher is the model case. If trains are automated and you
  are the dispatcher, you see a screen that looks like a real dispatcher's and
  you do what a real dispatcher does.
- **UI-4.** The cab's screen is the exception to full realism: a throttle
  is easy to understand as it is. It may look like a locomotive's controls,
  but this is not a remake of the game Train Simulator: no full 3D model of a
  train or its cab. The Friendly throttle looks and works like the handheld
  throttles model railroaders already know: a speed knob, a small display,
  direction, and numbered function keys with their names. Each function is
  latching (tap on, tap off) or momentary (on while held), as the roster
  records it, and the person can change which. The brake is a handle with
  release, lap, service and emergency positions, shown as a brake valve in
  the Realistic look and as brake keys in the Friendly one, where the
  emergency position is called "Stop this train": service and release work
  the decoder's brake function where it has one; otherwise the throttle
  slows the locomotive at the rate its momentum settings give, and the
  decoder's own settings are never changed by braking. The brake acts on
  every locomotive the throttle drives together as this train, a consist
  included. The emergency position stops them at once and sets this
  throttle's speed to zero, so moving the handle out of it starts nothing.
  That is this train's own stop; the emergency stop of every train is
  HW-10's.
  The Realistic throttle matches the kind of locomotive: a steam engine's
  backhead for steam, a control stand for a diesel. Every control on a
  throttle stands for a command that can really be sent (speed, forward or
  reverse, a function), or belongs to an optional module that is switched
  on, such as the supplies module's injector. A throttle offers every
  function the locomotive's
  decoder has, by name, and lets the user add one the roster does not list
  yet. The throttle and the locomotive picker show the locomotive's picture:
  its cover photo where a photo library is connected (INV-16), otherwise the
  roster's own image. Gauges for things no hardware reports (steam
  pressure, brake pressure, fuel, load) show a believable reading worked
  out from what the throttle knows: the speed asked for and the estimated
  speed, direction, which
  functions are on (a brake applied, the blower or compressor running), and
  how hard and how long the locomotive has been working. Slowing under a
  decoder's momentum is braking, so the brake gauge shows it as the brake
  applied. The same state always gives the same reading, and a gauge never
  changes what is sent to the locomotive. A person can hide these
  worked-out gauges with a switch in their own menu. Where the supplies
  module is on
  (HW-12), the fuel, water and tender gauges show its levels. Where real
  readings exist, a gauge
  shows them instead: what a decoder or detector reports back where the
  hardware can (speed measured on the track, or a decoder's own reports
  through RailCom). Dispatch-R adds no momentum of its own; where a decoder
  has momentum, the throttle estimates from the decoder's own momentum
  settings how the locomotive is slowing or speeding up, and shows that speed
  as an estimate. The locomotive's moving speed is kept as one signed number,
  forward positive and reverse negative, so a change of direction while it is
  still moving shows it easing through zero before it picks up speed the other
  way, never jumping from forward to reverse.
- **UI-5.** The throttle has a cab view: someone remote, in another city or
  just hidden away somewhere, sees only the camera feed from the locomotive
  and their controls. It is part of the throttle screen, so one screen is
  enough to drive: in the Realistic look the feed is the cab's windshield, in
  the Friendly look a picture beside the controls. A locomotive with no camera
  simply has no picture there.
- **UI-6.** The conductor is harder to make realistic. It is worth
  investigating before it is designed.
- **UI-7.** Realistic screens follow North American practice first. There is a
  setting, or hook, so another region (British practice, for example) can be
  added later. A region can be delivered as a module, and the setting offers
  the regions installed.
- **UI-8.** Displays for onlookers, such as an arrivals board, are wanted at
  shows and at home when showing the layout to friends. They stand on their
  own, apart from any job's screens. A display shows no controls: its look is
  chosen when it is opened. A tap anywhere, or Escape, closes it; a short
  hint saying so shows as it opens, then fades away, and is also read to
  screen readers. A display opened for onlookers can be locked, so that
  neither closes it, until whoever opened it, or anyone with the
  permission to manage displays, unlocks it from their own device. Among the
  displays are an arrivals board (time, train, where it comes from, track and
  status, using places' short names where space is tight, one station to a
  board, paging through more rows than fit) and, with the fast clock on, a
  layout clock (its time and the model date). A display shows a change as it
  happens, such as a board's flaps turning over once when a train's status
  changes.
- **UI-9.** Localization is easy, and is thought about from the first moment,
  not added later. Where a scale has its own word for something on screen,
  screens use it for items of that scale, such as N scale's "jewel case" for a
  box. Each item's scale chooses the word for it; a word not tied to one item,
  such as a heading, uses the layout's scale.
- **UI-10.** The Realistic look is skeuomorphic: it is drawn as the real
  objects of the job look, such as paper forms on a clipboard, a tag on a
  string, a control stand or a dispatcher's panel. Every element on a
  Realistic job's working surface stands for something that exists in real
  life, and anyone should be able to say what. Elements shared across
  screens are the exceptions: the search, the personal menu, the top bar,
  the emergency stop where a screen has one (HW-10), and a display's closing
  hint.
- **UI-11.** Everything is very obvious. Many model railroaders are older and
  not at home with computers. Anything that can be tapped looks like it, the
  whole card or row is the target and not a few words inside it, and targets
  are large.
- **UI-12.** Screens say only what needs saying. If removing a piece of text
  costs the user nothing they need to act on, it is removed: no explanations
  of how a screen works, no fixed maximums or ranges beside a value, no label
  that repeats the control beside it.
- **UI-13.** Screens name JMRI only where a person needs to know about it,
  such as when opening or handing over a folder.
- **UI-14.** Every screen is built for phones and for desktop computers alike,
  and is checked on both, a phone-sized screen included, before it is called
  finished.
- **UI-15.** A railroad can have its own herald (logo). It shows beside the
  railroad's name wherever that appears, on its paperwork and on its displays.
  One layout can model several railroads (two railroads side by side, say).
  The layout has its own name, shown in the top bar beside the herald of every
  railroad it models, small and side by side (as many as fit, then "+N" for
  the rest), each herald named for its railroad for screen readers. Each
  railroad modeled has its own name, herald, paperwork, region and era
  (UI-21), and a train's or car's paperwork carries the herald of the railroad
  it belongs to. Places, the shop and the dispatcher's desk can belong to one
  railroad or be shared; a shared one follows a region and era chosen for
  it, the layout's first railroad's until someone changes it.
- **UI-16.** Setting up the layout has a job of its own, the engineering
  department: the track diagram, signals, switches and sensors, and the
  layout's own automations (lights, crossings, accessories). Planning
  operations has another, the superintendent's office: routes, trains,
  timetables and schedules. An automated train is set up there, and runs on a
  schedule or is sent on demand (by the assistant or by Home Assistant, for
  example); the dispatcher runs it like any other.
- **UI-17.** The home screen starts with "What do you want to do?": typing a
  task finds it, and says where it lives, so nobody has to know which job
  holds it.
- **UI-18.** In the Friendly look, every job also goes by a plain name (the
  office is "Settings", the superintendent "Trains & schedules"), and the
  task search knows both names.
- **UI-19.** Every search in Dispatch-R works the same way and knows the
  other names things go by: a railroad's reporting mark and its names (ATSF,
  Santa Fe), and any aliases the user adds. It is one search, built once and
  used everywhere a list can be searched.
- **UI-20.** The fast clock keeps a model date as well as a model time, and it
  need not be today: a layout set in another era runs on its own calendar. The
  layout has one fast clock and one model date, shared by every railroad it
  models. While the fast clock is on, paperwork for running trains (train
  sheets, timetables, the arrivals board) shows the model date and time;
  paperwork about the real collection (pick lists, repairs) shows the real
  date. Wherever a date matters, its
  weekday is shown with it. The office sets the fast clock's speed and the
  model date and time. Anyone with the permission to can stop the clock,
  with a stop and run knob on the dispatcher's clock and in the office.
  Starting it again, changing its speed, date or time, or switching the fast
  clock module on, while trains run by it needs the permission to move
  trains, since trains on the timetable may set off. After any restart the
  fast clock comes back stopped.
- **UI-21.** A Realistic look belongs to a region and an era: a railroad of
  the 1950s gets the paper and machines of the 1950s, a modern one a modern
  dispatch screen. Both region and era can be swapped by installing a module
  or a user's plugin, without changing the rest of the program. The first
  built is North American practice of the 1990s. Every look, Friendly
  included, is a module of its own built on the same list of views and
  controls, which belongs to the screens and not to any look. So the first two
  looks prove the arrangement, and a later one (German practice of the 1910s,
  say) works by being installed. Every look module must pass the same
  automated screen checks before it is accepted, and the checks compare each
  look against that shared list. The list may mark a control as one that only
  some looks have, such as a CTC machine's Code button, as long as the
  function behind it is reachable in every look, and the checks verify that it
  is. Light and dark are not separate modules: every look supplies both, plus
  high contrast, and the checks run each look in each. At least one look
  always stays switched on.
- **UI-22.** Every screen, in both looks, meets the [Web Content Accessibility
  Guidelines](https://www.w3.org/WAI/standards-guidelines/wcag/) (WCAG) 2.2
  at level AA: it works with a screen reader, a keyboard alone, assistive
  devices such as controllers, enlarged text and reduced motion, and
  its text has enough contrast. The Realistic look is held to the same bar
  as the Friendly one. An automated screen check enforces as much of this as
  a program can judge, on every change. Every look also has a high-contrast
  setting, chosen in the person's menu or followed from the device, and works
  with the device's forced colors. Nothing depends on telling colors apart:
  signal aspects, track occupancy and status lamps also differ by word, letter,
  shape or position, and the checks run every screen through simulated
  red-green and blue-yellow color blindness. An animation always plays to its
  end before the thing it animates goes away, as a bad-order tag stays until
  its stub has torn off, while a newer state takes over an animation still
  running, so only the latest is drawn; with reduced motion there is no
  animation to wait for. An animation holds back only what is drawn, never
  a command or a stop.
- **UI-23.** Anything that can be filtered offers only choices that match
  something in the records, and each filter narrows the others. When the
  choices narrow to one record, that record is shown. Entering a new record
  is the exception and offers every value. The quick bad order (INV-4)
  offers the roads and types already owned first, and typing whatever is
  known stays possible for equipment not yet recorded.
- **UI-24.** Using Dispatch-R is fun. Every screen has playful touches,
  such as the pull cords for the bell and whistle overhead in a steam
  locomotive's cab, that make it feel tactile and enjoyable. The Friendly
  look is the plainer, standardized version, for those who prefer it. No
  touch is taken out of the Realistic look unless something requires it.
- **UI-25.** One throttle can hold several locomotives and switch between
  them with one tap. Each keeps the speed, direction and functions it was
  given, and the throttle always shows which of them are moving. These are
  separate locomotives, not a consist that runs together. Any of them can be
  released once it has stopped.
- **UI-26.** A throttle takes a locomotive by searching the roster (road,
  number or name), from the person's recent and own locomotives, or by typing
  any address, on the roster or not (HW-11 still applies). Each locomotive
  offered shows its picture, model, address and state: free, on this throttle,
  in the shop (with its bad order or work stage), or held on another throttle.
  One in the shop can still be taken, to test it. One held on another of
  Dispatch-R's throttles (a throttle page or a throttle app) can be taken over
  by the dispatcher or stolen from that throttle, and whoever held it is told;
  the locomotive keeps the speed and direction it had and answers the new
  throttle from then on, and nothing else on the old throttle changes. One
  held on a handheld throttle of the command station stays with it. One a
  program holds is shown as such and cannot be taken; the automation is
  stopped first by someone allowed to. A throttle can also be handed to
  someone else with its locomotives. It goes only to someone whose permissions
  let them drive those locomotives (a guest's throttle takes only what ACC-10
  allows), and only once they accept it on a screen or throttle they have
  open; until then it stays with the giver. The locomotives keep their speed
  and direction within the new holder's limits, so one above a speed cap slows
  to it, and both people are told. Where a layout has several command
  stations, each locomotive is driven through exactly one, which the
  computer's connection settings give or the person picks; a command is never
  sent to every station. These states belong to the address on its command
  station, whichever roster entry or typed address reaches it. A locomotive in
  a consist is shown as part of it and is taken only with its whole consist.
- **UI-27.** The layout can be split among any number of dispatchers, each
  with an area of any size, from most of the railroad down to one spot such
  as a yard or a junction. One person can hold several areas, side by side
  or across several windows or screens. Each switch and signal belongs to
  one area at a time, and is changed only by whoever holds that area or by
  someone with the permission to work every area; the holder, or the area's
  setup, can let others change them too, such as a crew within its warrant
  or an approved automation, all still under HW-18. Areas are set up by
  someone with the permission to manage them, and an area nobody holds can
  be taken by anyone allowed to dispatch. Handing someone a local panel for
  one place is the same thing.
- **UI-28.** The dispatcher's diagram shows each train where it is, by number
  and direction, and can be zoomed, moved and searched to jump to a switch,
  a signal or a train. Where track runs off the edge of an area's diagram,
  the diagram says where it goes, and tapping that opens the next area.
  Picking a train on the diagram, the train sheet or the radio log picks it
  out in all three. An overview shows every area as a
  small diagram with its occupancy and trouble shown by more than color;
  tapping one opens that area. It doubles as each desk's map of where it
  is, and can open as a display across several screens. Where a camera
  integration gives feeds, the overview can show them too.
- **UI-29.** A status strip sums up the whole layout: track power,
  connections, stopped trains and alarms.
- **UI-30.** The dispatcher's train sheet lists the trains in that area with
  their engine, where each is, what it is waiting for and its status, and a
  route a train is waiting for can be set or cleared from its row. The
  dispatcher records when each train passes each station. A
  long sheet scrolls inside itself, not the page. Times are model time while
  the fast clock is on, otherwise real time.
- **UI-31.** Where the railroad's region and era use them, the dispatcher
  issues track warrants: written permission for a train to occupy a stretch of
  track, filled in on that era's form. A warrant that overlaps one still in
  force, or a route set, locked or signaled for another train, or track where
  detection shows another train or has lost its reading, is refused, and its
  track stays held until it is released: no route, signal or train is sent
  into it (HW-18). Its track is held from the moment it is issued, and
  issuing or releasing one is never queued, held or carried out late: it is
  done at once or refused.
- **UI-32.** The yardmaster's job shows what is on each yard track and makes
  up and breaks down trains.
- **UI-33.** A change that has been sent shows that it is on its way until
  the layout answers, as a CTC machine's Code lamp stays lit.
- **UI-34.** Every train has a kind (such as passenger, freight, local or
  mixed), shown by a word and a small symbol beside its number on the
  superintendent's map and timetable and on the dispatcher's train sheet.
- **UI-35.** The superintendent's office shows a system map with each
  train's run, a card for each train (kind, where from and to, days while
  the fast clock is on, engine, its work, whether it runs itself), the
  employee timetable with mileposts, and the railroad's named routes with
  their lengths. The map and timetable
  can be narrowed by route, direction and kind, and a large timetable is
  shown a route or subdivision at a time, as real employee timetables are.
- **UI-36.** Every switch, signal and sensor has a record: its address and
  hardware, and for a switch its motor, feedback and normal position, for a
  signal its heads, the way it faces and what it protects, for a sensor what
  it detects and where it is wired. In layout setup, tapping one on the track plan opens it;
  on the dispatcher's diagram, tapping a switch or signal sets it, sent at
  once in the Friendly look and, apart from setting a signal to stop, with
  that look's send step in the Realistic one, such as a CTC machine's Code
  button (UI-2). A list that can be searched and filtered finds any of them.
- **UI-37.** The office sets the layout's default language, used on shared
  screens and displays, which have no person or device language of their
  own.
- **UI-38.** A list that has grown long, of locomotives, trains, places,
  connections, modules or anything else, starts from search, recent and the
  person's own, then filters and pages; it never lays out every record at
  once. A working list scoped to one area, such as a train sheet or a yard's
  tracks, holds every row and scrolls, drawing only the rows on screen. A
  screen showing a whole area, or the overview of every area, of a layout of
  the largest size the project aims at (ARCH-8) still opens promptly on a
  mid-range phone, within a time the screen checks hold it to.
- **UI-39.** On the dispatcher's diagram and a local panel, a whole route can
  be lined by tapping the track where it starts and then where it ends:
  Dispatch-R works out the switches between, and HW-18 applies to every one.
  Where more than one way joins them, Dispatch-R lines the most direct one
  that is free; another can be had by naming a track to go through.
  A yard's panel can also offer one key for each yard track, which lines the
  ladder to that track. A route is lined whole or not at all: when it cannot
  be lined, nothing moves and the person is told what is in the way.
- **UI-40.** Whoever holds an area, or may work every area, can in one step
  set every signal in it to stop and put every switch back to normal, as at
  the end of a session. HW-18 still applies to each switch, and any switch or
  signal left as it was is named.

## 6. Phones, browsers and reach

- **ACC-1.** A friend can drive a train from their own phone, or by visiting a
  website.
- **ACC-2.** Documents say plainly what "phone" means each time: a web page,
  an existing throttle app such as
  [Engine Driver](https://enginedriver.mstevetodd.com/), or something new.
  (Section 17 records the answer.)
- **ACC-3.** Dispatch-R may be reachable from the internet. Because of that,
  security is built early, not added late.
- **ACC-4.** Dispatch-R works properly over HTTPS behind a user's own reverse
  proxy.
- **ACC-5.** Using Dispatch-R never requires an account with an outside
  service. Optional extras a user brings, such as an
  [AT Protocol](https://atproto.com/) account or an AI assistant, are theirs
  to choose.
- **ACC-6.** Programs connect with classic API tokens: each can be revoked,
  and each has its own set of permissions.
- **ACC-7.** Worth having, if it works out: a way for the assistant interface
  ([MCP](https://modelcontextprotocol.io/)) to authorize API tokens, so that
  an AI agent can set up other connections by itself, such as connecting
  Dispatch-R to Home Assistant with no one stepping in.
- **ACC-8.** The [WiThrottle](https://withrottle.com/) server can run from
  startup when wanted, as JMRI's can.
- **ACC-9.** A password can be typed on the local network, not only over
  HTTPS.
- **ACC-10.** A guest's throttle drives only the locomotives it is handed,
  and can stop them and make the emergency stop. It cannot connect hardware,
  switch track power, change the roster, take other locomotives, see the
  collection, log bad orders or use the radio unless whoever invited the
  guest gives it that permission.

## 7. Inventory and the shop

- **INV-1.** New rolling stock is easy to record: categorize it, say where it
  is stored (on or off the layout), and record which industries it serves.
- **INV-2.** The digital record of a locomotive or car maps to where the thing
  is in physical space. Finding a car that is stored in a box is easy.
- **INV-3.** Moving something is easy: for example, taking a car out of its
  box and putting it in the bag that goes to a show.
- **INV-4.** Bad orders are handled. When something breaks at a show, logging
  what broke takes no effort, because the show is running and must go on.
  Anything can be bad-ordered in a couple of taps from the throttle as well
  as the shop: the locomotive being driven, or any car or other piece of
  equipment. A quick bad order takes whatever is known in the moment, even
  just the road and type ("Union Pacific boxcar"), chosen from what the
  collection actually holds, each choice narrowing the other, and is matched
  to the right record later in the shop.
- **INV-5.** Bad-order reasons come as presets, and the user can add new ones.
  The presets follow the kind of equipment: a locomotive's (it stalls, needs
  programming) are not offered for a car, nor a car's (a coupler, too light)
  for a locomotive.
- **INV-6.** Where label codes are used, a short code (its label code)
  identifies each item or set and is kept in its record. The code belongs to
  the item or set, not to its box: a code on a box's label is the code of the
  item or set it belongs to, and the user can always type it. A label can be
  handwriting on something removable. Whether to label at all, and whether to
  use label codes, for the whole layout or for some places, is the person's
  choice, and so is what a label shows.
- **INV-7.** Nothing is applied to a model or its packaging in a way that
  hurts resale. Labels are non-destructive.
- **INV-8.** A layout's own numbering scheme is used as it is. The first one
  supported:
  - The label code is the unique thing. A road number is not: several cars
    can carry the same one, and the label code, with an item number where
    needed, is what tells them apart.
  - In JMRI the label code is stored after the road number. A car numbered
    12345 with label code 0042 has the JMRI road number `12345-0042`, and its
    label reads "0042" with the road and type.
  - A label code names an item or a set, not always one item; a set and its
    box share the set's code. An item in a set may carry an item number after
    the code, as in `12345-0042-1`; not every item in a set has one.
- **INV-9.** "I want to grab all my boxcars" (or any other kind) answers with
  what to grab (by label code, or where there is none, by road and number,
  name or box marking) and where it is. A pick list can be narrowed by type,
  road, and the maker of the model, and for locomotives by steam or diesel and
  by the builder of the real locomotive, by place (a place includes everything
  inside it), as well as by typing, which also matches place names.
- **INV-10.** The next label code to use is easy to see. A label code given
  out or typed is unique across everything kept in one layout's folder
  (repeats that come in from elsewhere are kept and pointed out, INV-44),
  since one layout can model several railroads that share the same boxes, and
  short enough to write by hand. Where label codes are used, looking up a code
  that no item carries says so, and shows the next code to use, and the codes
  given out most recently are listed with what each is on.
- **INV-11.** A car that arrives in the mail, or is bought at a show, can be
  inventoried quickly. A record can be copied to start a new one, and several
  alike items (a run of numbered cars, a set) can be recorded in one step,
  each with its own number, and, where label codes are used, its own code
  unless they are one set sharing the set's code (INV-8).
- **INV-12.** The system can suggest a place to put a new item, provided that
  place has room. A place can say how much it holds, as a number of boxes or a
  length of shelf space, and shows how full it is. Given a container's inside
  measurements, it estimates how many things fit, from the sizes of what goes
  in (a box, or a car's length at its scale), and the person can correct the
  number. Common storage products (a hobby tote, a drawer unit, a divided
  tray) can be picked by name with their sizes already filled in, from a list
  that comes with Dispatch-R and that a person can add to. Because real
  contents come in many shapes (single boxes, set boxes, loose loads), how
  full a container is comes from the space its actual contents take, each by
  its own size where known, and is always shown as an estimate. It also says
  whether one particular thing fits at all, by its longest side and not only
  by volume (a long set box does not fit a shorter tub however empty it is),
  and how long the room left will last at the rate things have been arriving.
- **INV-13.** The shop has stages of work as well as faults. The stages are:
  - *Intake*: received, but not yet categorized. Something just bought goes
    here (INV-17);
  - *Needs programming*: the locomotive has a decoder that is not programmed;
  - *Needs test*: the locomotive is programmed but has not been run yet.
- **INV-14.** An item with no label code is a normal state, not an error. For
  someone who uses label codes it is one not given a code yet: not yet found,
  or just bought and still in intake. Someone who does not use them, for the
  whole layout or for some places, never sees those items as waiting for a
  code, and finds them by road and number, name, or their own box marking.
  JMRI's operations keys each car and locomotive by its road and number and
  keeps only one of any that repeat. Whatever numbering a layout uses, coded
  or not, in some places or all, a car or locomotive that is in JMRI's
  operations, or that Dispatch-R puts there, carries a number JMRI takes as
  its own; whether a locomotive known only from the roster is also put there
  is settled in the inventory record. By default, copies are numbered the way
  JMRI's own guide suggests for cars (3150-1, 3150-2); this is a visible
  setting of the layout (JMRI-8). Dispatch-R records which suffixes are copy
  numbers and which are label codes, and where a layout's codes could look
  like copy numbers, the copy form is set to differ from them while staying
  one that JMRI leaves off printed paperwork. No number already in JMRI
  changes unless the person accepts the change, JMRI's own data for an item is
  never lost short of emptying the trash (INV-48), and a locomotive's roster
  entry stays in JMRI's roster (apart from a record in the trash, INV-48). An
  item with no road number yet is shown as not seen by JMRI's operations until
  it has one, unless the person lets its name stand in. Before Dispatch-R
  reads what follows a hyphen as a copy number or a label code, the person
  confirms how the folder's numbers are read, place by place where they
  differ; on the read-only screen that answer only changes what is shown. How
  all this is written is settled in the inventory record.
- **INV-15.** Equipment kept in storage can be marked out of service in JMRI,
  locomotives as well as cars.
- **INV-16.** "Show me all photos of this locomotive" should work. This is not
  about Dispatch-R managing photos. It is about an integration that works
  nicely with an outside photo library, such as [Immich](https://immich.app/),
  which already does that job well (GOAL-4). Where one is connected, an item's
  photos show with its record, and any of them opens to fill the screen, with
  a tap to see it at full size. However many photos an item has, its record
  stays short: it shows a chosen cover photo and the count, and the full set
  opens as a gallery that loads photos as they come into view and can be
  swiped through. The photos stay in the photo library; Dispatch-R only links
  to them.
- **INV-17.** There is a way to say "I bought this at a show" without placing
  it anywhere yet. That is what intake is (INV-13): the thing is recorded as
  received, with no place and no label code, and waits there until it is
  categorized and placed.
- **INV-18.** A car whose label code is changed in JMRI is recognized as the
  same car, and its record is updated without asking. This has to work
  although road numbers repeat. The user is asked only where two cars are
  alike in everything JMRI records, so that nothing can tell which one
  changed.
- **INV-19.** A place can have a short name as well as its full one, for
  wherever space is tight: an arrivals board, a column of printed paperwork, a
  phone screen. It is optional, and is offered already filled in with an
  abbreviation of the full name, which the user can change.
- **INV-20.** A pick list tells apart what is still to grab from what has been
  taken, and lists what has been taken. Everything taken can be moved to a
  place in one step, such as the go bag for a show, and back again: a place
  can produce the list that puts everything in it back where it lives, showing
  for each item the box it goes into and where that box is kept.
- **INV-21.** An item's record carries who made the model and its catalog
  number. A locomotive's record also carries its decoder: maker and model,
  whether it has sound, and its address, or that it has none.
- **INV-22.** Recording a new car or locomotive offers its length already
  filled in with the usual prototype length for its type, with the other
  common lengths to pick from. Any other length can be typed in, in scale feet
  or in real inches or centimeters, and is converted using the layout's scale,
  or the item's own where it carries one. Real measurements are shown in each
  person's own choice of units, inches or centimeters, set in their personal
  menu and starting from their language's usual units.
- **INV-23.** Containers nest as deep as a person keeps them (a tote holding
  tubs and totes holding the boxes items come in). A storage container (a
  tote, a tub, a drawer, a carry case) can carry a label of its own, with a
  container code in a different scheme from item codes (for example, letters
  where items use numbers). A box never gets a code of its own: a code on its
  label is that of the item or set it belongs to (INV-6). A container can be
  away from its usual place for a while, such as a tub taken out to be worked
  on, and still shows where it belongs. A box sits inside a container or on a
  shelf, and a model in its box is at that place; a model out of its box has
  its own place, and its box stays where it is (INV-36). Places of every kind
  (a room, a shelf, a drawer, a tote, a tub, a box) are one tree of any depth,
  and the screens show them as that tree: a place can be added at any level,
  inside any other place or at the top, and moving a place moves everything
  inside it. A place can carry a note on its conditions, such as an unheated
  shed or a liner that may harm paint over time, and can be marked as hard to
  get to (behind the layout, in the attic), which a pick list shows.
- **INV-24.** Things that are not rolling stock, such as piggyback trailers,
  shipping containers (as models), loads, structures, signals and other
  accessories, can be inventoried like anything else: given a label code, a
  place and a record, without being entered as cars. A load can be recorded as
  on a car, moving with it, and be moved from one car to another; how that is
  kept, and whether it also sets the car's load in JMRI, is settled in the
  inventory record, and the record of which car carries a load is never
  changed behind the person's back.
- **INV-25.** Every way people keep a collection works, not just one: cars in
  their original boxes on a shelf, loose in lined drawers, one per cell in
  divided storage tubs, in foam carry cases, parked in a staging yard, lined
  up on display shelves or on racks of storage track, standing on top of a
  cabinet, or no system at all. A row of track on a shelf or rack is a place
  with an order and a length, like a yard track: it shows how full it is in
  feet of track and which car sits where along it, and "on display" is a state
  of its own beside stored, on the layout and in the shop. Some people store
  whole trains together (a tray or case per train, "tray 1 of 2"), so a place
  can be tied to a train and pulling it brings out the whole train; others
  keep each stored car's card or waybill in a pocket at its slot, so a slot
  can carry the car's paperwork too. A place can also hold things in no order
  at all, such as a carry bag whose contents get shuffled at a show: what is
  in it is known, without positions. A place and a label code are optional;
  nothing refuses to save without them. Labels are gently encouraged: the app
  suggests a label code, prints a label for whatever the person chooses to
  label, showing what they choose (the label code, the road and number, or a
  list of everything a container holds, such as a bin of one train's empty
  boxes), and shows what still has no label code (leaving out wherever the
  person has chosen not to use codes), and finding a labeled item is the
  reward. Using no labels at all is a complete way of working, and a box
  marked in the person's own way (a sticky note, writing on its end) can have
  that marking recorded, so a search finds it.
- **INV-26.** A record starts small and grows. Beyond the basics, a person can
  switch on groups of fields as they need them: purchase and sale (where,
  when, price, condition when bought, the condition of the model, who owns it
  where a collection is shared, previous owners, original box kept, special
  run or limited edition, its number in the run and the series it belongs to
  (a club's car of the year), what it is worth now, for sale, sold, when and
  for how much); the prototype (builder, class, wheel arrangement, era, paint
  scheme, AAR car type, capacity, load limit, light weight, reweigh date,
  special markings, and a name for a car that carries one, such as a sleeper)
  apart from the model; equipment (couplers, wheels, a resistor axle for
  detection, weight (with its removable load and without it), lighting, sound,
  paint (painted and lettered, painted but not lettered, or undecorated, where
  road and number can stay empty), weathering, kit or ready to run, build
  status, the work done (with what was used, such as paint, decals and detail
  parts, and where each came from) and still to do, when a decoder was fitted,
  when it was last inspected); how it must be stored (on its side, or upright
  on its wheels, as for a crane or a car with a loose load); and operation
  (home road, foreign or interchange, minimum curve radius, how many cars it
  can haul, service class, consist, position and direction in it). They can
  add fields of their own, and link a record to outside catalogs and pages.
- **INV-27.** "Do I already own this?" answers fast on a phone, offline, at a
  show or a shop, by road and number or by maker and catalog number, and
  the same check warns about duplicates when recording. A read-only copy of
  the collection and the wish list is saved on the phone with the offline
  page, so the check works with no connection, and it is refreshed whenever
  the phone is back in touch with Dispatch-R. Permissions govern the copy:
  only a person allowed to see the collection gets it, and prices and values
  are left out unless that person may see them. The copy is removed when they
  sign out, or, when that permission is withdrawn, the next time the phone is
  in touch. It also expires after a set time with no contact.
- **INV-28.** The collection can be seen by road (reporting mark) and by
  country, as a for-sale list, and split between what is in service on the
  layout and what is stored, for people who rotate equipment.
- **INV-29.** People can bring in a collection they keep in a spreadsheet and
  take it out again as one, so no one's records are trapped in Dispatch-R.
  Bringing one in drops nothing without showing it first: each tab can become
  a kind of thing, each column maps to a field or becomes a field of the
  person's own (INV-26), a count on a row ("(2x)") becomes that many items
  (INV-11), a location column becomes places (INV-23), the person says what
  their placeholders and combined values mean ("--", "Yes, Kit"), a row or
  cell color can be given a meaning (sold, to be sold), a tab that adds to
  another tab's rows (a locomotive's speed curve) can be joined to them, and
  any column or formatting left unused is shown before anything is saved.
  Taking it out again gives back the same columns (prices only for someone who
  may see them, INV-31).
- **INV-30.** A wish list sits beside the collection: wanted (now or someday),
  not sure it exists, owned, sold. It is what the "do I already own this?"
  check shows at a show. A wish can be tied to a group (INV-37), and a group
  can have a target size ("autoracks: 25"), so what it still needs shows
  beside it.
- **INV-31.** The collection can be summed up at a glance: how many cars of
  each type, from each maker, of each road, or by any other field, as simple
  charts, counts and shares, with totals where a field holds an amount (such
  as what was paid), the way people use pivot tables on their spreadsheets
  today. Records with no value in a field are counted too, not left out.
  Amounts are kept in the layout's own currency, a purchase price as what was
  actually paid; a note can keep the original price in another currency
  ("£85") for reference. Prices and values in tables, totals, charts, prints
  and exports are left out for people who may not see them, as in INV-27.
- **INV-32.** Things beside the trains can be kept too, such as reference
  books, timetables and railroad documents, with their own simple fields
  (title, author, year, publisher, kind, price) and a place, like anything
  else.
- **INV-33.** Labels can carry a printed QR or bar code as well as the label
  code. Pointing a phone's camera at one opens that record (for a box's label,
  the item or set it belongs to). Scanning a box's label and then a place
  moves the box, and with it each model recorded as in it; if a model is
  recorded elsewhere, the scan asks whether the model moved too. Scanning a
  container and then a place moves the container and everything in it. The
  maker's own bar code on a box can be scanned too: it lists every record
  carrying that bar code, opening it directly when there is only one (such a
  scan never moves anything), and a new record keeps the bar code, so the next
  box carrying it starts with the maker and catalog number filled in.
- **INV-34.** An optional module takes locations from tag readers: an RFID or
  NFC tag on a car, read as it passes a reader on the layout or sits on a
  shelf, updates where the car is without anyone typing it. It only reads tags
  whoever owns the model has chosen to fit. Dispatch-R never asks anyone to
  fit one, or to modify a model in any other way.
- **INV-35.** An insurance report lists the collection with what each piece
  cost and is worth, its condition and photos, in a form a person can hand
  to an insurer.
- **INV-36.** A model and the box it came in are tracked apart. While a car is
  out (in the go bag, on the layout, in the shop), its empty box stays in
  storage, and the app knows where. Full boxes and empty ones can be kept in
  different places, and the put-back list shows where each model's empty box
  is. A model keeps its label code in its record, whether or not it has a box.
  Dispatch-R never asks anyone to label or modify a model. Whether a model
  carries a label of its own is the choice of whoever owns it, and tag reading
  (INV-34) reads only tags whoever owns the model has chosen to fit. A model
  sitting in another box (many boxes are very similar) is still the same
  model, with its own label code, and the box is marked as mismatched until
  the two are swapped back.
- **INV-37.** People group equipment the way they run it: a named train or
  theme, such as a passenger train with its own power, an intermodal train,
  or a mixed freight. A car can belong to several groups (the same car in
  two different trains). Pulling a group shows which of its
  members are already out, in the go bag, on the layout or in the shop, and
  lists only what is left to grab.
- **INV-38.** A bad order says how bad it is. "Runs, but needs a tweak" (speed
  matching, a car that is a little light) is kept apart from "out of service",
  so the quick fixes are easy to find and the equipment can still be used with
  care. The work still to do can be listed quickest first, so a spare half
  hour clears a few. Loose parts that belong with a bad order, such as a screw
  that fell out, can be noted with it and where they are kept. Raising a bad
  order from an item's record can also say where the item now waits, such as a
  repair tray; where the folder keeps the bad order as a track named for its
  reason (INV-40), that stays what JMRI sees and the waiting place is kept in
  Dispatch-R's own part of the folder; the quick bad order (INV-4) needs no
  place.
- **INV-39.** A carry case (a container) can show roughly how heavy it is from
  the weights of what is in it, where those are known, so packing for a show
  can aim at a weight as well as a count. While packing, it shows the total so
  far and how much room is left in each carry case.
- **INV-40.** Collections already kept in JMRI keep their own conventions. A
  folder that uses JMRI locations for storage places, tracks for spots or
  bad-order reasons, or label codes and notes written into the comment field,
  is understood as it is, and saving keeps those conventions so JMRI still
  reads the folder the same way.
- **INV-41.** A storage planner helps someone set up or reorganize. Given the
  containers they have and their sizes, and what they own, it proposes what
  goes where: full boxes apart from empty ones, a home for new arrivals, room
  for bad orders to grow, oversized sets where they fit, and which containers
  are left unused. Each suggestion shows the arithmetic behind it, and the
  person can change any of it before accepting.
- **INV-42.** Every scale works, not only N. The range runs from the smallest
  scales to garden railways and ride-on (live steam) scales: Z, N, TT, HO, S,
  O, large scale and the ride-on scales, and narrow-gauge variants such as
  HOn3 and On30. The layout's scale applies to everything in it; an item may
  carry its own, because many people own equipment in more than one scale. The
  scale is what turns scale feet into real inches or centimeters, sets the
  usual box sizes used to estimate how much a container holds, and fills in
  usual lengths when recording. A scale that is not listed can be added by
  giving its ratio. One layout can mix gauges, such as HO standard gauge
  beside HOn3, including dual-gauge track that carries both: each item has its
  gauge, each track says which gauges it carries, and operations never send a
  car onto track it cannot run on.
- **INV-43.** Any list of the collection can also be shown as a table, like
  the spreadsheets many people keep today: a column per field, with the
  columns, their order, sorting and filters chosen by the person and kept as
  named views (an "operations prep" view, a "work to do" view), for any kind
  of thing kept (locomotives, passenger cars, books, cars of one scale or one
  road) or for everything. A view can group rows by any fields in turn
  (diesel, then builder, then model), show a small photo on each row, mark
  rows and cells by rules the person sets (for sale or sold, work still to do,
  a yes or a no), and be printed or exported. A list of recently opened
  records sits beside it.
- **INV-44.** Possible duplicates are pointed out: two items or sets with the
  same label code (other than the members of one set, INV-8), two items with
  the same road and name (a named sleeper or locomotive), and two locomotives
  on one layout with the same decoder address of the same kind (short or
  long), which would answer the same commands. Sharing an address on purpose,
  to run locomotives together, is a normal setup: that notice is marked once
  as "these run together" and stays quiet after. Taking any of those
  locomotives on a throttle still shows which others will answer and where
  each one is. A locomotive's decoder address and its road (cab) number are
  separate; neither is ever taken to be the other, though the address may be
  suggested from the number and changed. Two items with the same road and
  number are pointed out as well, and the notice stays quiet once the person
  marks them as intended copies; copies the person numbered or coded apart
  themselves count as marked, while copies Dispatch-R numbered stay pointed
  out until the person marks them. Items with no road number are never pointed
  out as repeats; those not recorded as undecorated or named can be listed as
  still needing one. No notice stops a save, with one exception: a label code
  typed or offered for a record, new or edited, is refused if it is already
  taken (INV-10), unless the record joins the set that holds that code
  (INV-8). Repeated codes that come in from a spreadsheet or a JMRI folder are
  kept and pointed out, and are settled by giving one of them a new code or by
  making them one set (INV-8); a record keeping a code it already had is never
  refused for it; any other notice leads to renumbering or to marking the pair
  as intended.
- **INV-45.** A layout or a club can choose to set standards its equipment
  must meet, such as a coupler type, metal wheels, a resistor axle so
  detection sees the car, or a recommended weight for the car's length. Where
  a published recommendation covers the car's scale (the NMRA's RP-20.1 gives
  one for some scales), it can be picked; otherwise the layout enters its own.
  Each car's record then shows its recommended weight next to its own, and
  Dispatch-R lists what falls short of the standards, and any of it can be
  added to the work still to do in one step, so that a club's rules can be
  checked before a show. With no standards set, nothing is checked.
- **INV-46.** Every change of where an item is kept (stored, on display, on
  the layout) is kept as history: where it has been, when, and how it was
  moved (by a person, by scanning a label, or by a tag reader such as RFID). A
  tag read again where the item already is only updates when it was last seen
  there, which is current state and adds no history entry, and passes over
  readers while a train runs are not moves: at most they are summed up in the
  one entry its run may get
  ([0001](architecture/0001-architecture-outline.md), section 4). A list of
  the latest moves updates as they happen.
- **INV-47.** Parts and supplies are kept by quantity: couplers, wheelsets,
  decoders, weights, track and the like, each with a count, a place, and the
  sizes that tell like parts apart (a wheelset's axle length, a coupler's
  shank length).
- **INV-48.** A deleted record is kept where it can be restored from, until
  the person empties it. While it waits there, its JMRI entries, roster file
  included, are kept as they were but left out of JMRI's files. Restoring it
  writes them back unchanged, unless that would repeat a road and number,
  which is handled as in INV-14. Because the record was deleted in Dispatch-R,
  not in JMRI, it is never paired with a new JMRI entry by any rule (a road
  and number made again, as [0001](architecture/0001-architecture-outline.md)
  section 5 allows for an entry deleted in JMRI, or a relabel): any possible
  match is shown to the person, who chooses whether to restore the record onto
  it or treat it as a new item. Emptying the trash, after asking, removes
  those JMRI entries for good and keeps the record's history.
- **INV-49.** A phone at a show with no connection can still record what
  happens: mark something bad-ordered, on the layout or moved, and log a
  purchase. The changes wait on the phone and are sent when it is back in
  touch with Dispatch-R, and anything that changed meanwhile on both sides is
  shown to the person to settle, never overwritten silently.
- **INV-50.** Dispatch-R can suggest what to rotate in: what has not been to a
  show or on the layout for a while, and groups (INV-37) that are short of a
  member, whether one is bad-ordered, missing or sold, or the group is below
  its target size (INV-30).
- **INV-51.** From what is packed, or in any place, Dispatch-R shows which
  trains can be made up and how long each would be, by group or by counting
  cars of chosen kinds, so a person can see before leaving whether what they
  have packed makes up a train of a given length.
- **INV-52.** An item's record keeps its repair history: each bad order, what
  it was, when it was raised and when it was repaired.
- **INV-53.** Marking a bad order repaired offers to return the item to where
  it lives, to put it somewhere else, or to leave it where it is, and adds the
  entry to its repair history. In a folder that keeps bad orders as tracks
  named for their reason (INV-40), marking one repaired always takes the item
  off that track in what JMRI sees.
- **INV-54.** Routine care can be kept for any item as a list of tasks (clean
  the wheels, check the couplers, tune and lubricate the trucks, service a
  locomotive), each with the date it was last done, ticked off from the item's
  record or the shop. A task can repeat after a set time or, for a locomotive,
  a set running time, and what is due is listed with the shop's other work
  (INV-38). A locomotive's running time is the one JMRI keeps in its roster
  entry, where it has one: time run under JMRI and under Dispatch-R both add
  to it, and it can be corrected by hand. A place can carry a repeating task
  too, such as renewing the drying packets in a tub. With no tasks set up,
  nothing is ever due.
- **INV-55.** Documents can be kept with a record, such as a model's or a
  decoder's instruction sheet or a parts diagram: stored in Dispatch-R's own
  part of the layout's folder, or linked from elsewhere, and opened from the
  record.
- **INV-56.** For layouts that run car-card operations, car cards can be
  printed from the collection, in the card sizes the person uses. A car card
  shows what identifies the car at a glance, since printed reporting marks are
  hard to read at small scales: road and number, type, color and markings, and
  a photo where one is linked (INV-16). Its back can carry the car's repair
  history and the date each care task was last done (INV-52, INV-54), so card
  and record stay together.
- **INV-57.** Someone allowed to see everything a layout keeps can take a copy
  of all of it, wherever its profile keeps it, in one step, to keep somewhere
  else. Photos and documents kept in other places stay there and are not part
  of it.
- **INV-58.** A locomotive's record offers, with one tap each, to drive it on
  a throttle and to program its decoder, where those are switched on.

## 8. Running trains and hardware

- **HW-1.** DCC-EX and Digitrax
  ([LocoNet](https://www.digitrax.com/support/loconet/home/)) are the first
  command stations.
- **HW-2.** Native compatibility with the [IoTT](https://myiott.org/) Stick is
  wanted: as a way onto LocoNet over the network, and for its [PurpleHat](https://myiott.org/)'s
  speed readings.
- **HW-3.** LocoNet over USB is supported as well as over the network,
  starting with the [LocoBuffer-USB](https://www.rr-cirkits.com/).
- **HW-4.** The documents acknowledge the ways a train can be reached without
  going through Dispatch-R at all, including a Digitrax throttle talking
  straight to the command station.
- **HW-5.** Programming includes an easy way to speed match locomotives,
  including against a chosen reference locomotive that others are matched to.
  Each locomotive's speed curve and momentum settings are kept with its
  record, and earlier settings, the first settings Dispatch-R read among them,
  are kept so a change can be compared with or taken back. The PurpleHat has a
  method for this that needs a special car; it is worth investigating.
- **HW-6.** Automatic updates and unattended reboots are allowed, with
  safeguards (section 17).
- **HW-7.** Dispatch-R runs on Linux (a PC or a
  [Raspberry Pi](https://www.raspberrypi.com/)), on Windows, and as a
  container. It may well build on a Mac, but it is not tested there.
- **HW-8.** LocoNet is written from Digitrax's published LocoNet Personal
  Edition and other public descriptions of the protocol, "LocoNet" is credited
  as Digitrax's registered trademark in the documentation and on the about and
  licensing screen, and the code lives in crates of its own (HW-9). Digitrax's
  terms for the Personal Edition grant no open-source license. Dispatch-R does
  what other open-source LocoNet projects do: its LocoNet crates are published
  and released under the project's license like the rest, and the question has
  been put to Digitrax. If Digitrax offers terms, the LocoNet crates take them
  on; if Digitrax asks for LocoNet to be withdrawn, only those crates are
  removed (HW-9).
- **HW-9.** Everything specific to one manufacturer is kept isolated from the
  rest of the project: Digitrax's, and equally
  [NCE](https://www.ncedcc.com/)'s or anyone else's. If a manufacturer ever
  sends a cease-and-desist, it takes out that one part and the rest of the
  project lives on.
- **HW-10.** An emergency stop is a button that sets the speed of all trains
  to zero. Every screen that can move a train has it, such as a throttle, the
  dispatcher's desk, a local panel, speed matching, running a locomotive and
  sending an automated train. On a throttle it is the largest control, and so
  it is on every other such screen except the dispatcher's desk and a local
  panel. There it is easy to find, still at least a touch target in size,
  while most of the space serves the job, unless a throttle is attached to
  that screen (either can have one beside its switches, shown or hidden, until
  it is closed or handed to someone else); then it is the largest control
  there too. Any other screen whose top bar can switch track power on shows a
  compact stop key beside the power switch whenever track power is on or its
  state is unknown, and anyone who may switch track power on can press it; on
  a phone the key stays in view even when the top bar slides away. The stop
  raises an event, and it ends the hold that programs have on their
  locomotives: an automation cannot simply carry on afterwards with its next
  speed change, it has to ask for the locomotive again. It gets one only once
  the stop has been cleared. Clearing is a deliberate act, by a person or a
  program that has been given the permission to clear it: a script that
  stopped everything because it detected a derailment can clear the stop once
  the derailment is dealt with, and an engineer can clear it with a spoken
  command. The stop does nothing else. In particular it leaves track power as
  it was, wherever the command station allows, and a person at a throttle can
  still drive.
- **HW-11.** A long address of 0 is refused in ordinary use, because a zero is
  nearly always a missing number. It can still be set on purpose, from an
  advanced setting.
- **HW-12.** An optional module keeps locomotives supplied: when a
  locomotive is set up, it can be given how long it runs between taking on
  water, coal, fuel or gas, in model time or distance. While it runs, its
  supplies go down, the throttle's fuel or tender gauges show them, and it is
  due at a water tank, coal tower or fuel rack when they run low. Filling up
  at one puts them back. On a steam throttle, an injector handle moves water
  from the tender into the boiler, shown in the water glass. Running low
  never stops or slows a train by
  itself; it only warns. Layouts that do not want it leave the module off.
- **HW-13.** An optional radio module carries messages between crews, the
  dispatcher and automated trains: a crew asks for clearance, a train reports
  it is in the clear, an automated train calls the dispatcher when it is held.
  Realistic shows it as a radio with channels and a log of calls; Friendly
  shows it as a chat. Either way a person can type anything, as in a chat
  room, as well as tap a ready-made call or reply. It works on the local
  network with no internet, and can also post through AT Protocol for friends
  operating from afar. It can play made-up traffic for fun, such as a
  trackside defect detector calling out a hot box, which a railroad may answer
  by setting out the car. Setting out a car in answer to made-up traffic is
  part of the operating session (the car leaves the train), never a bad order
  on the model. When the dispatcher of that area (UI-27), signed in to
  Dispatch-R, grants a crew's request for clearance, the route they asked for
  is lined as if set from the panel, and the crew hears the grant only once it
  is lined; if it cannot be lined, both are told and nothing is granted. A
  message read from AT Protocol never counts as a grant, a release or a report
  that a train is clear. The log can be narrowed to one train, and each
  dispatcher's area can have its own channel.
- **HW-14.** A command station can be connected and disconnected from the
  top bar's status line by a person with the permission to manage
  connections. Connecting takes one tap and leaves track power as it was,
  wherever the command station allows.
  Disconnecting while Dispatch-R is driving any train asks first, then makes
  the emergency stop (HW-10) through every connection, this one included,
  and only then disconnects.
- **HW-15.** When track power goes off, every locomotive Dispatch-R drives
  on that track is set to zero, so that power coming back on starts none of
  them. Where a program was driving one, Dispatch-R makes the emergency stop
  (HW-10), as for any stop it makes itself, so no program carries on when
  power returns. A handheld throttle on the command station itself is
  outside this (HW-4).
- **HW-16.** Bad-ordering the locomotive being driven records the bad order
  at once but leaves the locomotive on the throttle until it has stopped;
  then it can be released. No other locomotive is put on the throttle unless
  the person picks one.
- **HW-17.** One layout can use many command-station and bus connections at
  once, some reached through helper machines on the network (such as a
  small computer beside a section of the layout), while one server keeps the
  layout. Its events keep up with about 1,300 trains reporting where they
  are. When any connection or helper machine, a command station's included,
  is lost while Dispatch-R is driving any train, every screen says so and
  the emergency stop is made at once through every connection still
  reached, and through the lost one as soon as it is back.
- **HW-18.** Dispatch-R interlocks the switches and signals it controls the
  way real railways do: a switch does not move under a train, in a locked
  route or inside a track warrant in force (other than for the crew holding
  it); a signal clears only over a route that is lined, clear and free of any
  conflicting or opposing route or warrant; a route a train has been given
  stays locked ahead of it until the train has cleared it, and only a route no
  train has yet entered is released after a set time. A block whose occupancy
  is not known counts as occupied. This holds for every change Dispatch-R
  makes, whether asked for (a tap on a diagram, a lever, a route from the
  train sheet, a radio grant, a local panel, an automation or another program)
  or made by a module or plugin on its own; the safety record sets the rules
  out in full. Two allowances fit model layouts. On track with no detection, a
  person's own tap or route made from the local network counts as their word
  that the track is clear, and a route there ends when the dispatcher or the
  crew reports the train clear of it; one from farther away waits for someone
  on the local network to confirm. A program's own route there counts as its
  word that the track is clear, as its author set it to, since a simple loop
  needs no detection: a flow or script once approved (AUTO-8), any other
  program once the layout's setup lets it act there. All the other rules above
  still apply. A switch without feedback counts as lined once the command
  station accepts the command, and is shown as not proven. Someone with the
  permission can, from the local network, release a lock held by a false
  occupancy reading for a limited time. Paths that reach the track without
  going through Dispatch-R (HW-4) are outside this, and a switch moved that
  way is shown as it is.
- **HW-19.** A decoder can be programmed on the programming track, or on the
  main while its locomotive is on the layout. A write on the main reaches
  every decoder on that address, so Dispatch-R first names the other
  locomotives it knows answer it, and refuses a write that could change a
  locomotive someone else holds, or leave a moving one out of its throttle's
  reach (a new address, direction, speed steps or a reset); the safety record
  sets out which writes those are. A confirmed value is saved to the record
  of the locomotive it was confirmed on, and offered, marked unconfirmed, for
  the others. Within either, Dispatch-R picks the way of reading and writing
  that the command station and the decoder support, so a person never has to
  choose one. Where the hardware cannot read a value
  back, as is usual on the main, the write is confirmed as for any decoder
  write ([0001](architecture/0001-architecture-outline.md) section 1).
- **HW-20.** A locomotive placed on the programming track can be identified
  where the command station can read back: Dispatch-R reads its address and
  its decoder's maker and version, then opens the record with that address,
  among the layout's own locomotives and those visiting it, with a choice
  where several share it. Where none has it, or the address is a decoder's
  factory default, the person picks the locomotive from the roster, those
  with no address or needing programming first, or starts a new record
  filled in with what was read, with the decoder models that match to pick
  from.
- **HW-21.** Someone with the permission to manage connections can watch the
  messages passing on each connection, each described in plain words with its
  raw bytes beside it, narrow them to the kinds wanted, and save them to a
  file to share when asking for help. The saved file leaves out passwords,
  keys, network addresses, the names of people and devices, and the raw bytes
  of any message it cannot describe.

## 9. The friction to remove

- **SETUP-1.** Inventory, the roster and planning work with the layout
  switched off. Nobody should need a second copy of the software, and a shared
  folder between the two, just to do inventory.

## 10. Clubs and shows

- **CLUB-1.** "Easy operation for train clubs at shows" is a design goal.
- **CLUB-2.** A show cannot be counted on to have internet or venue Wi-Fi.
  Clubs run JMRI at shows today.
- **CLUB-3.** It has to work for club members who skip signing in altogether
  and rely on the club's own Digitrax system.
- **CLUB-4.** A club may meet over video calls and keep a calendar. Dispatch-R
  should tie in with club life somehow; how far to take it is open.
- **CLUB-5.** When a file or a record has to pass from one person to another
  (a breakage slip going to a car's owner, for example), the design says
  exactly how it gets there.

## 11. Home Assistant and smart home

- **HA-1.** Dispatch-R connects to Home Assistant and MQTT, and smart lights
  can follow the fast clock.
- **HA-2.** The Home Assistant integration should be explored fully and may go
  maximalist.
- **HA-3.** Every kind of thing Dispatch-R puts into Home Assistant can be
  switched off individually, so it never clutters to-do lists and the like.
- **HA-4.** Home Assistant automations can run the layout too: manage
  trains, timetables, schedules and dispatching. Whether that goes through the
  API or more directly is open.
- **HA-5.** Dispatch-R always assumes the operator may have no smart home at
  all, as at a show. Nothing outside the Home Assistant work depends on one.

## 12. Automation and scripting

- **AUTO-1.** Trains can be automated.
- **AUTO-2.** Visual automation uses Node-RED itself. Do not reinvent it.
  Dispatch-R ships it alongside, or makes running it locally easy.
- **AUTO-3.** If it can be done, Dispatch-R works with the Node-RED that Home
  Assistant already runs.
- **AUTO-4.** The IoTT Stick author's
  [LoconetToolbox](https://github.com/tanner87661/LoconetToolbox) is prior art
  worth staying compatible with.
- **AUTO-5.** A scripting language in the spirit of JMRI's
  [Jython](https://www.jython.org/) would be good to have, and if possible
  existing Jython scripts can be read, so that they can be converted.
- **AUTO-6.** Timetables are in scope, as part of operations or automation.
- **AUTO-7.** With the fast clock on, a scheduled train runs on chosen days
  of the week, and on the model date's weekday trains that do not run that
  day are shown as not running today.
- **AUTO-8.** Layout setup lists the layout's automations, Node-RED flows and
  Python scripts alike, each with a switch to turn it on or off, what it
  says it works on, and a way to open it in Node-RED or the script editor. A
  new flow is started in Node-RED. Turning a flow or a script on is
  approving it to act through Dispatch-R, as section 17 says for scripts,
  and is never offered over the internet. Turning one off withdraws that
  approval, so whatever it sends to Dispatch-R is refused, even where the
  flow itself keeps running in Node-RED, except a stop, which is never
  refused. Turning off one that is driving a train ends its hold with the
  emergency stop, as section 17 says for a program losing its hold. Each
  approved flow or script acts with a token of its own, and turning one off
  revokes that token; flows in one Node-RED, and scripts, can still reach
  whatever else they can reach (section 17), and where another flow in the
  same Node-RED is still on, the list says so beside the one turned off.

## 13. AI assistant

- **AI-1.** The assistant interface (MCP) allows everything a person can do:
  setting Dispatch-R up, running Dispatch-R itself, and running a train. An
  LLM can do the things people can, such as installing a plugin or confirming
  a decoder write (it might check the result through a camera). "Set the Super
  Chief to 50" sets that train's throttle to 50%, and "send the Super Chief to
  Chicago" starts an automated run there, exactly as either would from a
  screen. Neither ends when the conversation does.

## 14. AT Protocol

- **AT-1.** AT Protocol integration is a fun extra. It is never required, and
  Dispatch-R never needs an account to work.
- **AT-2.** It is more than a sign-in button. Dispatch-R actively creates
  records on the user's PDS.
- **AT-3.** Not everything it publishes has to be public. AT Protocol's
  permissioned data is used where it fits.
- **AT-4.** Clubs can be part of it: sessions, crews, a club's calendar.

## 15. Shape of the software

- **ARCH-1.** Functionality is built as reusable crates wherever possible, to
  share with the community. The whole is modular.
- **ARCH-2.** The software is put together by composition: every piece has a
  list of the pieces it depends on, and can be published independently with
  those dependencies. A "helper" piece that is not part of the core can be
  used by several others. The owner floated this, a small base with
  everything else plugging in, and "everything should be a container", as
  ideas. Where a different arrangement is better Rust practice, best practice
  wins. ("Container" means a self-contained package with its own list of
  dependencies, which in Rust is a crate: one crate per piece.)
- **ARCH-3.** One key per thing, kept consistent everywhere. No double keys.
  Build for the most constrained use case.
- **ARCH-4.** The owner expects the project to grow to the size of a small
  community project, not to the size of JMRI. Designs are sized for that.
- **ARCH-5.** Crates that are specific to Dispatch-R are named with the prefix
  `dispatchrr-`, to avoid clashing with other people's crates: `dispatch` and
  `dispatchr` both belong to someone else. A stand-alone crate, which knows
  nothing of Dispatch-R, needs no prefix.
- **ARCH-6.** Dispatch-R is an open book to be built on. It does not limit
  what people can do with it according to what its authors think best practice
  should be. People can extend it, and make things beyond what it made
  possible, and that should be easy. A script, for one, is ordinary
  [Python](https://www.python.org/) with ordinary Python's reach.
- **ARCH-7.** People can find and install extensions other people have made,
  in the manner of the [Home Assistant Community Store](https://hacs.xyz/).
  The catalog is an opt-in online feature, off until someone switches it on.
  There is no store for the project to run: authors tag their repositories
  with an agreed topic, on [GitHub](https://github.com/) first and on
  [Tangled](https://tangled.org/) once it can search by topic. Dispatch-R
  searches those tags, and whoever has the permission to install installs a
  chosen release. The person sees the release's tag, and the exact commit
  behind it is recorded, so an installed extension never changes unless
  someone chooses to update it. The download comes from the author's
  repository over the internet, but the request to install can only be made by
  someone on the local network, never through the internet entry point, as for
  plugins (section 17). Nothing in the catalog is checked by the project, and
  the person installing takes on all the risk: they see one plain warning when
  they install, and an update never installs by itself. Extensions that are
  only files come first (Python scripts, Node-RED flows, translation packs);
  compiled plugins come last, once plugins can be loaded at all. The rules for
  plugins and scripts still hold: a script still needs someone's agreement
  before it runs.
- **ARCH-8.** Every design is tried against the largest layouts as well as
  against a shelf of cars. The largest is taken to be
  [Miniatur Wunderland](https://www.miniatur-wunderland.com/)'s size: 13,000
  cars, an estimated 5,000 locomotives, 3,752 switches, 1,434 signals and
  1,321 trains. Tests load a layout of that size and check that it still
  works.

## 16. The project in public

- **PROJ-2.** The repository is mirrored to Tangled: whenever the main branch
  on GitHub changes, the same main branch is pushed to Tangled, unchanged.
- **PROJ-3.** The README says plainly that the project is co-written with
  the help of LLMs and why, that a person stays in the loop so that nothing
  committed is fully vibe-coded, and points to the contribution rules and the
  AI policy.
- **PROJ-5. Nothing personal is committed.** Anything committed is scrubbed of
  personal details, and no committed file refers to the owner by name. Anyone
  should be able to fork the project and work with it. Three things identify
  whoever runs a repository and are allowed: the copyright line in the
  license, the repository's own address, and the name and address the owner's
  commits are recorded under.
- **PROJ-6. Everything is reviewed before it is committed.** Every design
  document and every change, code included, gets an adversarial review by
  someone unbiased, who did not do the work. Keeping personal details out is
  part of the reviewer's job. If there is truly nobody else to review a
  change, whoever owns the repository it is being committed to decides whether
  it goes in unreviewed: the project's owner, or the owner of a fork.
  - Work done by an AI agent gets three rounds. Each has a fresh reviewer who
    is not given the author's account of what changed or why, and each is on
    the work as the round before left it. They end early only when a reviewer
    says nothing needs changing, and they start again from zero whenever the
    person the work is for overrules a decision the author made on a finding,
    or volunteers guidance that changes the work under review. Their agreement
    with what the author did restarts nothing. After the third round the lead
    agent (the agent that did the work and runs the rounds) judges whether the
    findings still open are genuine, and gets more rounds or commits the
    change as it stands. It tells the person, who can object; their input on
    the work starts three fresh rounds. A finding that would change one of the
    person's own decisions waits for them. More rounds never hurt.
  - Work done by an AI agent reaches the main branch only through a pull
    request, which a person reviews and merges. Nothing is committed without
    a person in the loop: someone has followed the work and reacted to it,
    corrected it or steered it. A person need not approve each commit.
  - A person's change is reviewed by at least one other person. A change sent
    in from outside is reviewed that way by the owner, who reviews and merges
    every pull request.
- **PROJ-7. Nothing committed depends on something outside the repository.** A
  committed file never points at a plan, a phase number, a work-package ID or
  the contents of any other private working note. It never carries a to-do
  that says "implement in" some numbered phase, or calls something "planned
  for" one. It says in plain English what the goal is, so that a person who
  forks the project can pick the work up. Reviewers check this, and an
  automatic check helps.
- **PROJ-8. Written for people.** Everything committed assumes that every LLM
  disappeared tomorrow and people had to carry the work on.
- **PROJ-10. Say what is done, not what is not.** The documents describe what
  the project does. They do not record things it is not doing, unless a reader
  would otherwise be left wondering why.
- **PROJ-11.** There is a comment policy. Comments are as detailed as the code
  needs and no more, so the project does not fill up with comments that say
  nothing. As much of the policy as a program can judge is checked
  automatically. Once a crate is big enough to compare, the automatic checks
  fail it when it has far more comments than comparable crates of its kind.
  That count never fails a crate for having too few comments, and only the
  owner adds an exception to it.

## 17. Design decisions already made

The owner has approved these. They are not requirements, and the owner can
change any of them, but nobody reopens one without asking.

**The program**

- One always-on server program with a web interface. No desktop-app shell.
- The phone side is a web page in the phone's browser. There is no Dispatch-R
  phone app and no change to Engine Driver; existing throttle apps simply
  connect.
- The screens are built with [Dioxus](https://dioxuslabs.com/), compiled to
  [WebAssembly](https://webassembly.org/). [Leptos](https://leptos.dev/) is
  the fallback. Three pieces are not Rust, each because someone else's rules
  require it: the Node-RED node package (JavaScript); the Home Assistant
  integration (Python), which is a real project of its own and needs upkeep as
  Home Assistant changes; and the few lines of JavaScript a browser needs for
  the phone's offline queue.
- A tiny core; modules, each made of a few crates (one for each of its parts),
  that list the modules they build on; a program that is a list of modules.
  Modules are normally built in. A plugin is the same thing delivered while
  the program runs, as an opt-in that comes later (ARCH-2). A plugin runs for
  the whole install, not for one person. A module or a plugin that has been
  switched on stays part of the program until someone switches it off, whoever
  switched it on. Every optional module can be switched off in the office's
  settings. Once it is off, everything about it disappears except its own
  entry in the office's list of modules, where it can be switched back on:
  no screen shows any other button, menu entry, empty space or setting for
  it, and the program otherwise looks and works as if it had never been
  built in. The fast clock and the Node-RED automations are optional modules
  like the rest. With the fast clock off, nothing that runs by it is
  offered: no model date or time, no trains run on their timetable and
  nothing follows the clock; paperwork for running trains shows the real
  date and time. Trains can still be automated in other ways, such as from
  Home Assistant.
- One permanent ID per thing, used everywhere a key is needed, in the
  strictest form a key will ever have to take: the TID, which is the format AT
  Protocol gives to record keys it generates (ARCH-3). The label code a
  person writes on a label is for people, not a key, and JMRI's own
  identifiers stay JMRI's.
- Home Assistant gets a real integration. Everything in it can be switched
  off, and to-do lists, calendar entries and notifications start off.
- Node-RED for visual flows, Python for scripts.
- Dispatch-R has no AI of its own; the user brings an assistant.
- AT Protocol records have an audience: everyone, a group, or only you.

**JMRI**

- The project folder is always a JMRI-compatible folder. Dispatch-R's own
  extras sit in a subfolder that JMRI ignores.
- Dispatch-R keeps rolling backups of every file it writes.
- A folder stays in the JMRI file-format version it was found in. Dispatch-R
  never upgrades it silently.
- JMRI's decoder and signal definitions are converted into Dispatch-R's own
  formats and shipped under the project's license. Each converted file
  starts with a short comment crediting JMRI (jmri.org), and the
  documentation credits JMRI® near the licensing information. JMRI's
  maintainers agreed to this on the public jmriusers list
  (<https://groups.io/g/jmriusers/topic/licensing_question_using/122466233>).
  JMRI's original files are never copied into the repository.
- Code that matches JMRI is written from a description of what JMRI does, put
  in our own words first, never with JMRI's source open beside it (RULE-3).
  The review looks hardest for structure that mirrors JMRI's in the three
  places it is likeliest: building trains, programming decoders, dispatching.
- Whether Dispatch-R's scripting interface may use the same names and calls as
  JMRI's is a license question, to be settled before that interface is
  designed (AUTO-5).
- LocoNet is written from Digitrax's published LocoNet Personal Edition and
  other public descriptions of the protocol, and "LocoNet" is credited as
  Digitrax's registered trademark in the documentation and on the about and
  licensing screen (HW-8). The code lives in its own crate (HW-9), with the
  connection in a separate one; nothing outside the two depends on them, and
  the program builds and runs with them left out. Its license is as HW-8 states.

**Inventory**

- Inventory is built before the rest of operations. It covers physical places,
  boxes and containers, bad orders and work stages, read from the way a
  layout's folder already keeps them in JMRI.
- The read-only inventory screen opens a live JMRI folder, read-only, so its
  owner can look things up while still doing inventory in JMRI.
- The next label code offered is one past the highest in use anywhere in
  the layout's folder, across every railroad it models (INV-10). A lower one
  that happens to be unused is not handed out unless the user says it may be,
  because it may already be written on a label. Each scheme (item codes,
  container codes) counts on its own.
- Labels and label codes are optional (INV-6, INV-14, INV-25), copies that
  share a road and number are numbered as INV-14 says, and amounts are kept
  in one currency per layout (INV-31).
- Whether stored equipment is marked out of service (INV-15) is a setting for
  each layout. It is offered, never assumed: some layouts keep cars in
  off-layout staging that trains are meant to pull from.

**Order**

- Two changes to the order in ORD-4, both built just ahead of decoder
  programming: the second hardware connection, and the part of the Home
  Assistant work that lets a layout already run through JMRI switch over
  without losing what it has there (its locomotives, track power, switches,
  sensors and fast clock as Home Assistant entities, with the commands that go
  with them). LocoNet is the first hardware connection, and DCC-EX's own
  protocol the second. LocoNet is a shared bus: the command station and every
  program on it see the same messages, so Dispatch-R can drive a train beside
  a JMRI that is still in use. The first AT Protocol records can also come
  earlier if the owner wants.

**Security**

- Secrets belong to the install, not to the layout: passwords, sign-in
  sessions, the one-time setup code, and the keys for Home Assistant, MQTT and
  AT Protocol are kept outside the layout's folder. They are never copied by a
  check-out, never carried along with the folder, and never handed to JMRI
  with it.
- Wherever the layout's folder is one someone uses, the read-only inventory
  screen is given it read-only by whatever serves the folder to the program (a
  read-only mount, file permissions or the file share), so that "cannot change
  anything" does not rest on the code being right.
- The server may face the internet. Every web address asks for sign-in or an
  invite. The exceptions are a short fixed list (the sign-in and invite pages,
  the web page's own files, which carry nothing about any layout, the page
  where a one-time setup code creates the first sign-in, which is never
  offered over the internet, an unguessable calendar link that is served on
  the local network only unless the user opens it up, roster pictures for
  throttle apps on the local network, and the files AT Protocol sign-in needs)
  and, until sign-in is built, the read-only inventory screen. That screen is
  offered on the local network only, never through a reverse proxy or a
  tunnel. The exception ends with the first version that has sign-in.
- The open throttle protocols (WiThrottle and the like) have no sign-in of
  their own. They are offered on the local network only, never through a
  proxy.
  The role a throttle app is given is a convenience, not a lock: any app can
  copy another's name. So a limited throttle for the public is offered as a
  web page only.
- Never offered over the internet, whatever the sign-in: the Node-RED editor,
  editing a script, saying that a script may run, the setting that lets every
  script run, approving a flow or a script (AUTO-8), releasing an interlocking
  lock, confirming a block clear, and letting a program other than an approved
  flow or script act on track with no detection (HW-18), installing plugins,
  installing or updating extensions from the catalog, and the open throttle
  protocols.
- A script runs once someone who may allow it has said that it may, and one
  that has changed or arrived from elsewhere needs that word again. An install
  can instead be set to let every script run without asking. A script is not
  fenced in (ARCH-6), and what it goes on to start is its own affair.
- A token that may create other tokens (ACC-7) can pass on only what it holds
  itself.
- A security review comes before each step that exposes more.

**Safety**

- Moving a train is a permission. A person, a guest, a token, an automation or
  a Home Assistant install can move trains only if it has been given that
  permission.
- Switching track power on needs the same permission as moving trains, because
  a command station can start trains again when it powers up.
- Starting the fast clock, changing its speed, date or time, or switching its
  module on, while trains run by it, needs that permission too, because
  trains on the timetable may set off (UI-20).
- Stopping is never refused for lack of permission to move trains. Anyone whose
  permissions open a screen that can move a train, or who holds a throttle
  however limited, can stop a train and can make the emergency stop.
- Emergency stop is on every screen that can move a train through
  Dispatch-R (HW-10), and a throttle app's own emergency-stop button is
  carried out as the same stop of every train.
- A person's controller whose connection goes away, such as a phone that drops
  off the network, has its trains stopped. Whether that stops only those
  trains or every train is a setting. It starts at only those trains, because
  someone in the room knows where their train stopped and can say so. For a
  remote operator, who is not in the room, it starts at every train. Remote
  means reaching Dispatch-R over the internet at the time; someone out of
  sight but on the local network counts as in the room. A speed set over MQTT,
  from Home Assistant or by an assistant holds for as long as that way in to
  Dispatch-R is up; by default it has no time limit of its own. For an
  assistant, that does not end with the conversation: a train it set moving
  keeps running afterwards. So a flow or a script behind MQTT or Home
  Assistant that dies while that link stays up, or an assistant that has gone,
  is not noticed, and its train keeps its last speed. A time limit can be set
  on such a way in by those who want that caught.
- Paths that reach the track without going through Dispatch-R are outside its
  control.
- An assistant or a Home Assistant automation can do whatever a person with
  the same permissions can do (AI-1, HA-4). What it may do is set by the
  permissions it was given, and nobody can give anyone more permission than
  they hold themselves.
- Dispatch-R never chooses to update or restart itself while a train is
  moving, whether one it is driving or one it can see being driven. Whenever
  Dispatch-R itself has to stop a train, other than one person's whose
  controller dropped off or that track power went off under (HW-15), it makes
  an emergency stop: every train on the layout is set to zero, not only that
  one. A train stopped where nobody can see it is there for one that kept
  running to hit. This covers a program losing its hold on a train it was
  driving (not the hold an emergency stop has just ended, since nothing is
  moving by then), a module that is driving trains being switched off,
  Dispatch-R being told from outside to stop or restart while it is driving
  any train (by the operating system, a container or a person), and Dispatch-R
  coming back from a crash to find it had been driving trains. If it is
  driving nothing, it stops nothing. After any restart it never turns track
  power on or resumes a train by itself, and the fast clock comes back stopped
  (HW-6, UI-20).

**Where Dispatch-R parts ways with JMRI**

Someone coming from JMRI will expect these, so the documents say plainly what
they lose (JMRI-7). Each can be revisited if the owner asks, and once
plugins can be loaded, anyone may build one that fills one of these gaps.

- JMRI's Logix and LogixNG rules, and its Jython scripts, do not run in
  Dispatch-R. They stay in the folder untouched and still run in JMRI. So
  anything a JMRI setup does through them, a script run at startup for
  instance, stops while Dispatch-R has the layout. LogixNG is one of the
  largest pieces of JMRI; Dispatch-R offers its own recipes, Node-RED and
  Python for the same jobs. A simple script may be convertible to Dispatch-R's
  Python; one that builds Java windows is not.
- A track diagram edited in Dispatch-R does not show those edits in JMRI's
  Layout Editor. The tables behind it (blocks, signals) are written back; the
  drawing is not, because that format is the hardest in JMRI to write.
- Programs that talk to JMRI's own web and JSON interface need JMRI. Existing
  throttle apps are not affected: they use the WiThrottle protocol, which
  Dispatch-R speaks.
- Command stations other than DCC-EX and LocoNet come later, as people ask.
