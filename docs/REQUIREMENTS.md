# Dispatch-R requirements

What Dispatch-R is meant to be, as the project's owner has set it out. Every
design and every change is measured against this file.

## Rules for this file

- **It states the current position only.** When the owner changes or adds
  something, this file and [VISION.md](VISION.md) are updated together, so
  that VISION.md reflects everything agreed. Dates, reviews, and what the
  text or the plan used to be are all left out.
- **The owner sees the old and new text of every change to this file,** so
  that a misheard requirement is caught by the one person who can catch it.
- **Each requirement has an ID** such as `INV-3`. IDs are never renumbered or
  reused. New ones go at the end of their section. A withdrawn one is deleted.
- **Sections 5 and 7 have files of their own,** so that no file grows too
  long to work with. Section 5 is in
  [requirements/screens.md](requirements/screens.md) and section 7 is in
  [requirements/inventory.md](requirements/inventory.md). They are part of
  this file, and everything said here applies to them.
- **Only what is wanted goes in this file.** How it is built is in the decision
  records under [architecture/](architecture/README.md).
- **These are the project's goals, and only its owner changes them.** The
  owner is whoever maintains the repository that changes are finally meant
  for. Someone working in their own copy may want something different there,
  but a change sent back to the project is measured against this file.
- **It stands on its own.** Nothing here depends on a document that is not in
  this repository. Section 17 lists the design decisions already made, so they
  are not reopened by accident.
- **Nothing personal is in it,** or in any other committed file. Names,
  addresses, and anything about a person's home, network, layout,
  collection, or club stay out. PROJ-5 lists the three places where a name
  may appear. Whoever runs a copy of this project keeps such details in
  files named `*.local.md`, which are never committed.

## Words used here

- **Layout:** one model railroad, or a collection kept without track. A layout
  includes any track it has and everything that goes with it (the equipment,
  where it is stored, the people). Dispatch-R keeps a layout as one folder with
  its own name and scale. A new layout is laid out as
  [JMRI](https://www.jmri.org/) lays out a profile.
- **Railroad:** one of the real or made-up railroads a layout models, with its
  own name, herald, paperwork, region, and era. A layout models one railroad
  or several (UI-15).
- **Box:** the packaging one item or set came in, such as the box a locomotive
  was sold in. In N scale the box is called a jewel case, and screens use that
  name for N-scale items (UI-9). A code on its label is that of the item or set
  it belongs to.
- **Container:** anything that holds boxes or loose models for storage or
  travel, such as a tote, a tub, a drawer, or a foam carry case. Any container
  kept for storage, carry cases included, may have a container code of its own
  (INV-23).

## 1. The goal

- **GOAL-1.** Dispatch-R does everything [JMRI](https://www.jmri.org/) does,
  over time, with a much better interface. JMRI is hard to find your way around,
  because it has many panels and tabs and tucks things away in odd places.
- **GOAL-2.** The railroader comes first. These jobs should be simple,
  straightforward, and obvious:
  - picking a train to run;
  - "programming a new train", which means setting up a new locomotive's
    decoder;
  - managing track switches, and talking to command stations such as
    [DCC-EX](https://dcc-ex.com/) and [Digitrax](https://www.digitrax.com/);
  - getting new rolling stock: categorizing it, recording which industries it
    serves, and storing it on or off the layout;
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
- **GOAL-4. Lean on what already exists.** As a standing principle, when
  something already built does a job better than Dispatch-R would and has a
  workable interface, Dispatch-R connects to what exists instead of rebuilding
  it. [Node-RED](https://nodered.org/) for automation is one case; a photo
  library for photos is another. When a published crate already does most of
  what is wanted, Dispatch-R adopts the crate and, if need be, adds a helper
  crate of its own on top for the rest. Dependencies are audited for safety and
  security, and an unpatched security flaw found in one is mitigated without
  delay, even if that means replacing it with our own code for a while or for
  good.
- **GOAL-5. The guiding principles come first.** The
  [guiding principles](VISION.md#guiding-principles) are the core of the
  project. They are considered first in every decision.

## 2. Order of work

- **ORD-1.** Inventory comes first, before driving trains. The rest of
  operations does not have to come with it.
- **ORD-2.** The first usable thing is a read-only inventory screen.
- **ORD-3.** Early tests, before much is built, check that a web page written
  in [Rust](https://www.rust-lang.org/) works well on a phone, and that real
  JMRI accepts files Dispatch-R has written. Those are the riskiest bets.
- **ORD-4.** After inventory: the basics (roster, throttle, phone throttle,
  turnouts, power), then operations, then decoder programming, then smart
  home, then dispatching with automation.

## 3. Hard rules

- **RULE-1. No `unsafe`.** In the owner's words: "any API we provide and any
  code we control does not use `unsafe`, and we avoid `unsafe` functions
  whenever possible elsewhere." Try everything else before writing unsafe
  code. Loading plugins and running user scripts are the only exceptions,
  because the user has to switch each one on.
- **RULE-2. License.** The project is `MIT OR Apache-2.0`. The license can be
  changed for the whole project or for one crate as needed. A change is made
  with the owner's agreement, and keeps to the terms under which anyone else
  has contributed.
- **RULE-3. JMRI's code is off limits; JMRI compatibility is wanted.** JMRI is
  licensed under version 2 of the GPL only (with a linking exception), so its
  source is never copied or translated. Reading and
  writing JMRI's files, speaking its protocols, and matching its behavior are
  all part of the project. Licensing must not come back later as "we can't do
  this, it is too close to JMRI".
- **RULE-4. Development and testing use no real hardware and no live data by
  default.** Tests and development use simulated command stations. Nothing under
  development writes to a layout's folder that someone uses until its
  owner says so; it is tried on a copy first. Reading such a folder is fine.
- **RULE-5. The screens are written in Rust.** No JavaScript framework is used.
  Section 17 lists the pieces that other people's rules force into another
  language.

## 4. JMRI compatibility

- **JMRI-1.** A new Dispatch-R project does not depend on JMRI in any way.
- **JMRI-2.** With a layout kept for JMRI, someone can close Dispatch-R and
  switch to JMRI with no friction and no "export" button.
- **JMRI-3.** Someone can open an existing JMRI folder and it works.
- **JMRI-4.** How the internals achieve that is open. Dispatch-R may keep
  extra data that JMRI does not read.
- **JMRI-5.** Dispatch-R runs from a folder hosted on a network share (SMB)
  without issues.
- **JMRI-6.** JMRI's decoder library should be usable with as little friction
  as possible, including at a show with no internet. The definitions can
  always be brought up to date: Dispatch-R ships a converted set under the
  project's license with credit to JMRI (section 17), can fetch and convert
  newer decoder and signal definitions from JMRI on demand when online (an
  opt-in, off until someone switches it on, like every online feature), and
  can import them from a JMRI installation or a downloaded archive when
  offline. It shows how old its set is, and keeps the shipped set as the
  fallback. The project keeps a script that does the same fetch and conversion
  and shows what changed, for review before each release.
- **JMRI-7.** If a JMRI feature is left out, the documents explain in plain
  words what a user loses.
- **JMRI-8. Work with JMRI.** As a guiding rule for a layout kept for JMRI, look
  at how JMRI will interpret the data, and always provide it in the way that
  makes the most sense to JMRI. Conventions that help JMRI, such as carrying a
  label code in a car's road number, are fair game. What is not: renaming the
  road names or numbers a person entered, behind their back, to steer JMRI.

## 5. Screens

The screens' requirements, UI-1 onward, are in
[requirements/screens.md](requirements/screens.md).

## 6. Phones, browsers, and reach

- **ACC-1.** A friend can drive a train from their own phone, or by visiting a
  website.
- **ACC-2.** A document that mentions a "phone" also explains what
  the phone runs: a web page, an existing throttle app such as
  [Engine Driver](https://enginedriver.mstevetodd.com/), or something new.
  (Section 17 records the answer.)
- **ACC-3.** Dispatch-R may be reachable from the internet. Because of that,
  security is built early, not added late.
- **ACC-4.** Dispatch-R works properly over HTTPS behind a reverse proxy
  that the user runs.
- **ACC-5.** Using Dispatch-R never requires an account with an outside
  service. Optional extras a user brings, such as an
  [AT Protocol](https://atproto.com/) account or an AI assistant, are theirs
  to choose.
- **ACC-6.** Programs connect with classic API tokens. Each token has its own
  set of permissions and can be revoked. A new token works from the local
  network and from the internet. Whoever makes the token sees an obvious switch
  that limits the token to the local network. The switch is off until someone
  turns it on. The list of tokens shows what each may do, who or which token
  made it, and when it was last used. Revoking a token also revokes every token
  it made. When a token is revoked or runs out while a program is driving a
  train with it, Dispatch-R makes the emergency stop (HW-10) at that moment. A
  token that is not driving a train ends without stopping any. Dispatch-R
  refuses everything sent with a token that was revoked or has run out, even a
  stop (section 17).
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
  collection, log bad orders, or use the radio unless whoever invited the
  guest gives it that permission. A guest can drive with a short code from
  anyone who has permission to invite guests. That person picks when the code
  expires. The code works only on the local network, unless the person also lets
  it work over the internet. The guest types the code into Dispatch-R and gets
  one throttle, with the locomotives they are handed.
- **ACC-11.** The office lists the people of the layout, each with a role
  (such as dispatcher, engineer, or shop crew) and the permissions it gives,
  which can also be changed one by one, and shows whether each has joined.
  Someone allowed to invite people invites a person with a role: the invite is
  a link or code shown on screen, handed over any way, and where the install
  has been set up to send e-mail it can also be e-mailed. They choose their
  own password when they join. An invite can be taken back before it is used,
  and a person can be removed.
- **ACC-12.** Every screen works in each of the three major browser
  engines: [Chromium](https://www.chromium.org/),
  [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko)
  ([Firefox](https://www.firefox.com/)), and [WebKit](https://webkit.org/)
  ([Safari](https://www.apple.com/safari/)), and so in every browser built on
  them, such as Chrome and Edge. Screens use only web features that are
  [Baseline](https://web.dev/baseline) "widely available".

## 7. Inventory and the shop

The inventory and shop requirements, INV-1 onward, are in
[requirements/inventory.md](requirements/inventory.md).

## 8. Running trains and hardware

- **HW-1.** DCC-EX and Digitrax
  ([LocoNet](https://www.digitrax.com/support/loconet/home/)) are the first
  command stations.
- **HW-2.** Native compatibility with the [IoTT](https://myiott.org/) Stick is
  wanted, because the Stick gives a way onto LocoNet over the network and its
  [PurpleHat](https://myiott.org/) gives speed readings.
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
  what other open-source LocoNet projects do, and publishes its LocoNet crates
  under the project's license like the rest. The question has been put to
  Digitrax. If Digitrax offers terms, the LocoNet crates take them on; if
  Digitrax asks for LocoNet to be withdrawn, only those crates are removed
  (HW-9).
- **HW-9.** Everything specific to one manufacturer is kept isolated from the
  rest of the project, whether the manufacturer is Digitrax,
  [NCE](https://www.ncedcc.com/), or anyone else. If a manufacturer ever sends a
  cease-and-desist, it takes out that one part and the rest of the project lives
  on.
- **HW-10.** An emergency stop is a button that sets the speed of all trains
  to zero. Every screen that can move a train has it, such as a throttle, the
  dispatcher's desk, a local panel, speed matching, running a locomotive, and
  sending an automated train. On a throttle it is the largest control, and so
  it is on every other such screen except the dispatcher's desk and a local
  panel. There it is easy to find, still at least a touch target in size,
  while most of the space serves the job, unless a throttle is attached to
  that screen (either can have one beside its switches until it is closed or
  handed to someone else, and the throttle stays attached while hidden); then
  it is the largest control there too. Any other screen whose top bar can
  switch track power on shows a compact stop key beside the power switch
  whenever track power is on or its state is unknown, and anyone who may
  switch track power on can press it; on a phone the key stays in view even
  when the top bar slides away. The stop raises an event, and it ends the hold
  that programs have on their locomotives: an automation cannot simply carry
  on afterwards with its next speed change, it has to ask for the locomotive
  again. It gets one only once the stop has been cleared. Clearing is a
  deliberate act by a person or a program that has been given the permission
  to clear it. For example, a script that stopped everything because it detected
  a derailment can clear the stop once the derailment is dealt with. An engineer
  with the permission can clear the stop with a spoken command. The stop does
  nothing else. In particular it leaves track power as it was, wherever the
  command station allows, and a person at a throttle can still drive.
- **HW-11.** A long address of 0 is refused in ordinary use, because a zero is
  nearly always a missing number. It can still be set on purpose, from an
  advanced setting.
- **HW-12.** An optional module keeps locomotives supplied: when a locomotive is
  set up, it can be given a model time or a distance to run between taking on
  water, coal, fuel, or gas. While it runs, its supplies go down and the
  throttle's fuel or tender gauges show them. The locomotive is due at a water
  tank, coal tower, or fuel rack when its supplies run low. Filling up at one
  puts them back. On a steam throttle, an injector handle moves water from the
  tender into the boiler, shown in the water glass. Running low never stops or
  slows a train by itself; it only warns. Layouts that do not want it leave the
  module off.
- **HW-13.** An optional radio module carries messages between crews, the
  dispatcher, and automated trains: a crew asks for clearance, a train reports
  it is in the clear, an automated train calls the dispatcher when it is held.
  Realistic shows it as a radio with channels and a log of calls; Friendly
  shows it as a chat. Either way a person can type anything, as in a chat
  room, as well as tap a ready-made call or reply. It works on the local
  network with no internet, and can also post through AT Protocol for friends
  operating from afar. It can play made-up traffic for fun, such as a trackside
  defect detector calling out a hot box. A railroad may answer a call like that
  by setting out the car. Setting out a car in answer to made-up traffic is
  part of the operating session (the car leaves the train), never a bad order
  on the model. When the dispatcher of that area (UI-27), signed in to
  Dispatch-R, grants a crew's request for clearance, the route they asked for
  is lined as if set from the panel, and the crew hears the grant only once it
  is lined; if it cannot be lined, both are told and nothing is granted. A
  message read from AT Protocol never counts as a grant, a release, or a report
  that a train is clear. The log can be narrowed to one train, and each
  dispatcher's area can have its own channel.
- **HW-14.** A command station can be connected and disconnected from the
  top bar's status line by a person with the permission to manage
  connections. Connecting takes one tap and leaves track power as it was,
  wherever the command station allows. To add a connection, a person first
  picks its type. Dispatch-R looks for the device on the computers it reaches,
  so nobody has to know a port name.
  Disconnecting while Dispatch-R is driving any train asks first, then makes
  the emergency stop (HW-10) through every connection, this one included,
  and only then disconnects.
- **HW-15.** When track power goes off, every locomotive Dispatch-R drives
  on that track is set to zero, so that power coming back on starts none of
  them. If a program was driving a locomotive on that track, Dispatch-R makes
  the emergency stop (HW-10). No program carries on when power returns. A
  handheld throttle on the command station itself is outside this (HW-4).
- **HW-16.** Bad-ordering the locomotive being driven records the bad order
  at once but leaves the locomotive on the throttle until it has stopped;
  then it can be released. No other locomotive is put on the throttle unless
  the person picks one.
- **HW-17.** One layout can use many command-station and bus connections at
  once, some reached through helper machines on the network (such as a small
  computer beside a section of the layout), while one server keeps the layout.
  Its events keep up with about 1,300 trains reporting where they
  are. If Dispatch-R loses a command station, a helper machine, or any other
  connection to the layout while it is driving a train, every screen shows what
  was lost. The emergency stop is then made at once through every connection
  still reached, and through the lost one the moment it is back. The office
  lists every computer on the layout, including the computer that runs
  Dispatch-R. For each computer, the list shows what the computer runs, its
  state, and when Dispatch-R last heard from it.
- **HW-18.** Dispatch-R interlocks the switches and signals it controls the way
  real railways do: a switch does not move under a train, in a locked route, or
  inside a track warrant in force (other than for the crew holding it); a signal
  clears only over a route that is lined, clear, and free of any conflicting or
  opposing route or warrant; a route a train has been given stays locked ahead
  of it until the train has cleared it, and only a route no train has yet
  entered is released after a set time. A block whose occupancy is not known
  counts as occupied. The interlocking covers every change Dispatch-R makes,
  whether asked for (a tap on a diagram, a lever, a route from the train sheet,
  a radio grant, a local panel, an automation, or another program) or made by a
  module or plugin on its own; the safety record sets the rules out in full.
  Model layouts get these allowances. On track with no detection, a tap or route
  that a person makes counts as their word that the track is clear. A route
  there ends when the dispatcher or the crew reports the train clear of it. A
  route that a program makes there counts as its word that the track is clear,
  as its author set it to, since a simple loop needs no detection: a flow or
  script once approved (AUTO-8), any other program once the layout's setup lets
  it act there. If Dispatch-R picks the track for the program, someone has to
  confirm that the track is clear (HW-23). All the other rules above still
  apply. A switch without feedback counts as lined once the command station
  accepts the command, and is shown as not proven. If a false occupancy reading
  holds a lock, someone with the permission to release locks can release that
  lock for a limited time. Paths that reach the track without going through
  Dispatch-R (HW-4) are outside this, and a switch moved that way is shown as it
  is.
- **HW-19.** A decoder can be programmed on the programming track, or on the
  main while its locomotive is on the layout. A write on the main reaches every
  decoder on that address, so Dispatch-R first names the other locomotives and
  cars on record that answer it, and refuses a write that could change a
  locomotive someone else holds, or leave a moving one out of its throttle's
  reach (a new address, direction, speed steps, or a reset); the full list of
  those writes is for the safety record. A confirmed value is saved to the
  record of the locomotive it was confirmed on, and offered, marked unconfirmed,
  for the others. Within either, Dispatch-R picks the way of reading and writing
  that the command station and the decoder support, so a person never has to
  choose one. Hardware usually cannot read a value back on the main. If the
  value cannot be read back, a person or a program has to confirm that the write
  worked. That person or program must have permission to confirm decoder writes
  ([0001](architecture/0001-architecture-outline.md) section 1). A visiting
  locomotive's record names who it belongs to and asks whoever programs it to
  check with them first; before any write that reaches its decoder, on either
  track, that person confirms its owner said yes, and the record keeps who
  confirmed it.
- **HW-20.** A locomotive placed on the programming track can be identified
  where the command station can read back: Dispatch-R reads its address and the
  decoder's maker and version, then searches for that address among the
  locomotives that belong to the layout and those visiting it. Dispatch-R opens
  the record with that address. If several records share the address, the
  person chooses one. If no record has the address, or the address is a
  decoder's factory default, the person either picks the locomotive from
  the roster or starts a new record. Dispatch-R fills in the new record with
  the values it read, and lists the decoder models that match those values. The
  roster offered there lists first the locomotives that have no address or need
  programming.
- **HW-21.** Someone with the permission to manage connections can watch the
  messages passing on each connection. Each message is described in plain
  words, with its raw bytes beside it. The person can choose which types
  of message to show, and can save the shown messages to a file. The person
  can share the file when asking for help. The file leaves out passwords,
  keys, network addresses, people's names, device names, and the raw bytes of
  any message it cannot describe.
- **HW-22.** Dispatch-R works out a train's length from its locomotives and cars
  (INV-22) and the space their couplers take, and the train's card shows the
  length. Before Dispatch-R sends a train that runs itself to the track where it
  will stop, it checks that the whole train fits there. A train that is too long
  is not sent. Recording lengths is optional, and a missing length never holds a
  train or asks anyone to confirm. If the track's length is missing, the train
  runs without the check. If a locomotive's or car's length is missing, the
  train is too long only when the other lengths already add up to more than the
  track. If Dispatch-R cannot tell whether the train fits on a track, the train's
  card lists that track. The card also names every car, locomotive, or track
  whose length is missing. If a person is driving the train, Dispatch-R warns the
  dispatcher and does not hold the train.
- **HW-23.** A train can be sent to a yard, or to any other place with several
  tracks, without naming a track. Each such place lists its tracks in order of
  preference, and a person can change the order. Dispatch-R picks the first
  track that is free, suitable for the train's locomotives (HW-24), and not too
  short for the train (HW-22). A track with no recorded length can be picked. A
  track with cars recorded on it is not free. The route to the track is then
  lined and locked like any other (HW-18). If the track has no detection,
  someone allowed to dispatch first sees which track was picked and confirms
  that it is clear. This also applies if a program sent the train, because the
  program's author did not choose the track. If a program names the track
  itself, HW-18 applies. If no track will do, the train waits where it is, and
  the dispatcher sees why (UI-30) and can name a track.
- **HW-24.** A layout that models overhead wire or a third rail can record which
  tracks have it and which locomotives need it. This option is off until someone
  turns it on. When it is on, Dispatch-R never sends a train that runs itself
  onto track without the wire or rail its locomotives need. If a person is
  driving the train, Dispatch-R warns the dispatcher and does not hold the
  train.
- **HW-25.** Someone who has already drawn their track plan in
  [AnyRail](https://www.anyrail.com/) can bring the track into Dispatch-R
  instead of drawing it again. An optional module reads the file that AnyRail
  exports in the [Open Model Railroad Interchange
  Format](https://www.omrif.com/) (OMRIF).

## 9. The friction to remove

- **SETUP-1.** Inventory, the roster, and planning work with the layout
  switched off. Nobody should need a second copy of the software, and a shared
  folder between the two, just to do inventory.

## 10. Clubs and shows

- **CLUB-1.** "Easy operation for train clubs at shows" is a design goal.
- **CLUB-2.** A show cannot be counted on to have internet or venue Wi-Fi.
  Clubs run JMRI at shows today.
- **CLUB-3.** It has to work for club members who skip signing in altogether
  and rely on the Digitrax system the club already has.
- **CLUB-4.** A club may meet over video calls and keep a calendar. Dispatch-R
  should tie in with club life somehow; how far to take it is open.
- **CLUB-5.** People sometimes have to hand a file or a record to someone else.
  A breakage slip, for example, goes to the car's owner. If a feature has a
  handover like this, its design explains exactly how one person sends the file
  or record and how the other person gets it.

## 11. Home Assistant and smart home

- **HA-1.** Dispatch-R connects to Home Assistant and MQTT, and smart lights
  can follow the fast clock.
- **HA-2.** The Home Assistant integration should be explored fully and may go
  maximalist.
- **HA-3.** Each type of thing that Dispatch-R adds to Home Assistant has its
  own switch. A person can turn off a type that clutters a to-do list, for
  example.
- **HA-4.** Home Assistant automations can run the layout too: manage
  trains, timetables, schedules, and dispatching. Whether that goes through the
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
- **AUTO-6.** Timetables are in scope as part of operations or automation.
- **AUTO-7.** With the fast clock on, a scheduled train runs on chosen days
  of the week, and on the model date's weekday trains that do not run that
  day are shown as not running today.
- **AUTO-8.** An automation is a Node-RED flow or a
  [Python](https://www.python.org/) script. Layout setup lists all the
  automations on the layout. Every automation has a switch to turn it on or
  off, and a way to open it in Node-RED or the script editor. If the author
  of an automation has described the parts of the layout it works on, the list
  shows that description too. A new flow is started in Node-RED. Turning on
  a flow or a script approves it. An approved flow or script can act through
  Dispatch-R. See section 17 for the rules that scripts follow. If the install's
  owner allows it (section 17), a person can also turn on a flow or a script
  over the internet. Turning off a flow or a script withdraws its approval. A
  flow that is turned off may keep running in Node-RED. Turning off a flow or a
  script while it drives a train sets off the emergency stop. The same happens
  when any other program loses its hold on a train it is driving (section 17).
  Dispatch-R gives a separate token to each approved flow or script, and revokes
  that token when someone turns the flow or script off. After that, Dispatch-R
  refuses everything that the flow or script sends, even a stop (ACC-6). The
  flow or script can still reach anything else it could reach before, such as
  another flow in the same Node-RED or a separate connection to the layout
  (section 17). If one flow is off while another flow in the same Node-RED is
  still on, the list shows a message like "Another flow is still on" next to the
  flow that is off.
- **AUTO-9.** A train that runs itself can be kept to the top speed of its
  slowest locomotive or car. A person can record a top speed for any locomotive
  or car, and one with no top speed recorded sets no limit. This option is off
  until someone turns it on, and is offered for trains whose locomotives have
  had their speed measured.
- **AUTO-10.** A train that runs itself can have a departure routine, which is
  off until someone turns it on. The routine starts once the train's route is
  set and its signal clears. An announcement plays and also shows as text. The
  horn or whistle then sounds. After a short wait, the train leaves if nothing
  has stopped it and its route and signal still allow it. Otherwise the train
  stays where it is.

## 13. AI assistant

- **AI-1.** The assistant interface (MCP) allows everything a person can do:
  setting Dispatch-R up, running Dispatch-R itself, and running a train. An
  LLM can do the things people can, such as installing a plugin or confirming
  a decoder write (it might check the result through a camera). "Set the Super
  Chief to 50" sets that train's throttle to 50%, and "send the Super Chief to
  Chicago" starts an automated run there, exactly as either would from a
  screen. The speed and the run both carry on after the conversation ends.

## 14. AT Protocol

- **AT-1.** AT Protocol integration is a fun extra, never a requirement.
  Dispatch-R never needs an account to work.
- **AT-2.** AT Protocol integration is more than a sign-in button. Dispatch-R
  actively creates records on the user's PDS.
- **AT-3.** Not everything it publishes has to be public. AT Protocol's
  permissioned data is used where it fits.
- **AT-4.** Clubs can be part of it: sessions, crews, a club's calendar.

## 15. Shape of the software

- **ARCH-1.** Functionality is built as reusable crates wherever possible, to
  share with the community. The whole is modular.
- **ARCH-2.** The software is put together by composition. Every piece lists the
  pieces it depends on and can be published independently with those
  dependencies. A "helper" piece that is not part of the core can be used by
  several others. The owner floated this, a small base with everything else
  plugging in, and "everything should be a container", as ideas. If a different
  arrangement is better Rust practice, the project uses that arrangement.
  ("Container" means a self-contained package with its own list of dependencies,
  which in Rust is a crate: one crate per piece.)
- **ARCH-3.** One key per thing, kept consistent everywhere. No double keys.
  Build for the most constrained use case.
- **ARCH-4.** The owner expects the project to grow to the size of a small
  community project, which is much smaller than JMRI. Designs are sized
  for that.
- **ARCH-5.** Crates that are specific to Dispatch-R are named with the prefix
  `dispatchrr-`, to avoid clashing with other people's crates: `dispatch` and
  `dispatchr` both belong to someone else. A stand-alone crate, which has
  nothing in it about Dispatch-R, needs no prefix.
- **ARCH-6.** Dispatch-R is an open book to be built on. It does not limit
  what people can do with it according to what its authors think best practice
  should be. People can extend it, and make things beyond what it made
  possible, and that should be easy. For example, a script is ordinary
  [Python](https://www.python.org/) and can do anything Python can.
- **ARCH-7.** People can find and install extensions other people have made,
  in the manner of the [Home Assistant Community Store](https://hacs.xyz/).
  The catalog is an opt-in online feature, off until someone switches it on.
  The project runs no store. Authors tag their repositories with an agreed topic
  on [GitHub](https://github.com/), and also on [Tangled](https://tangled.org/)
  once Tangled can search by topic. Dispatch-R searches those tags, and whoever
  has the permission to install installs a chosen release. The person sees the
  release's tag, and the exact commit behind it is recorded, so an installed
  extension never changes unless someone chooses to update it. The download
  comes from the author's repository over the internet. If the install's owner
  allows it (section 17), a person can also add an extension over the internet.
  Plugins follow the same rule. Nothing in the catalog is checked by the
  project, and the person installing takes on all the risk. They see one plain
  warning when they install. An update never installs by itself. Extensions that
  are only files come first (Python scripts, Node-RED flows, translation packs);
  compiled plugins come last, once plugins can be loaded at all. The rules for
  plugins and scripts still hold: a script still needs someone's agreement
  before it runs.
- **ARCH-8.** Every design is tried against the largest layouts as well as
  against a shelf of cars. The largest is taken to be
  [Miniatur Wunderland](https://www.miniatur-wunderland.com/)'s size: 13,000
  cars, about 5,000 locomotives, 3,752 switches, 1,434 signals, and 1,321
  trains. Tests load a layout of that size and check that it still works.
- **ARCH-9.** Dispatch-R works with its own records of a layout, and reads and
  saves them through one general interface. Dispatch-R ships with JMRI behind
  that interface. Someone can add another model railroad program there without
  changing the crates that the project publishes. Everything about JMRI, XML
  included, stays in the crates made for JMRI, so that other people can use the
  rest without an XML library.

## 16. The project in public

- **PROJ-2.** The repository is mirrored to Tangled: whenever the main branch
  on GitHub changes, the same main branch is pushed to Tangled, unchanged.
- **PROJ-3.** The README explains plainly that the project is co-written with
  the help of LLMs, and gives the reason. The README also explains that a person
  stays in the loop so that nothing committed is fully vibe-coded, and points to
  the contribution rules and the AI policy.
- **PROJ-5. Nothing personal is committed.** Anything committed is scrubbed of
  personal details, and no committed file refers to the owner by name. Anyone
  should be able to fork the project and work with it. Whoever runs a repository
  may be identified only by the copyright line in the license, the address
  of the repository, and the name and address the owner's commits are
  recorded under.
- **PROJ-6. Everything is reviewed before it is committed.** Every design
  document and every change, code included, gets an adversarial review by
  someone unbiased, who did not do the work. Keeping personal details out is
  part of the reviewer's job. If nobody else can review a change, whoever
  owns the repository it is being committed to decides whether it goes in
  unreviewed. The project's owner decides for the project, and the owner of
  a fork decides for the fork.
  - Work done by an AI agent gets three rounds. Each round has a fresh
    reviewer who is not given the author's account of what changed or why.
    After each round, the author decides what to do about each finding and
    updates the work. The next reviewer reads the updated work. The rounds end
    early only when a reviewer says nothing needs changing, and they start again
    from zero whenever the person the work is for overrules a decision the
    author made on a finding, or volunteers guidance that changes
    the work under review. Their agreement with what the author
    did restarts nothing. After the third round the lead agent (the agent
    that did the work and runs the rounds) judges whether the findings
    still open need fixing, and gets more rounds or commits the change as
    it stands. The lead agent tells the person, who can object; their
    input on the work starts three fresh rounds. A finding that would change
    a decision the person made waits for them. More rounds never hurt.
  - Work done by an AI agent reaches the main branch only through a pull
    request, which a person reviews and merges. Nothing is committed without
    a person in the loop: someone has followed the work and reacted to it,
    corrected it, or steered it. A person need not approve each commit.
  - A person's change is reviewed by at least one other person. A change sent
    in from outside is reviewed that way by the owner, who reviews and merges
    every pull request.
- **PROJ-7. Nothing committed depends on something outside the repository.** A
  committed file never points at a plan, a phase number, a work-package ID, or
  the contents of any other private working note. When a committed file mentions
  unfinished work, it uses plain English to describe the goal, and it never
  gives a phase number. A person who forks the project can then pick the work
  up. Reviewers check this, and an automatic check helps.
- **PROJ-8. Written for people.** Everything committed assumes that every LLM
  disappeared tomorrow and people had to carry the work on.
- **PROJ-10. Say what is done, not what is not.** The documents describe what
  the project does. They record what it is not doing only where a reader
  would otherwise be left wondering why.
- **PROJ-11.** The project has a comment policy. Comments are as detailed as the
  code needs and no more, so the project does not fill up with comments
  that nobody needs. As much of the policy as a program can judge is checked
  automatically. Once a crate is big enough to compare, the automatic checks
  fail it when it has far more comments than comparable crates of its type.
  That count never fails a crate for having too few comments, and only the
  owner adds an exception to it.
- **PROJ-12. People who use no LLM come first.** Contributors can use any LLM
  tool, and nobody has to use one. If a change would help people who use an LLM
  but make the project harder for people who don't, the project does not make
  that change. The project trusts people. People are never told that their work
  looks like an LLM wrote it. The project never requires an LLM tool from one
  company. If an open standard exists and the project can enforce it, the
  project uses that standard.

## 17. Design decisions already made

The owner has approved these. They are not requirements, and the owner can
change any of them, but nobody reopens one without asking.

### The program

- One always-on server program with a web interface. No desktop-app shell.
- The phone side is a web page in the phone's browser. Dispatch-R has no phone
  app of its own and needs no change to Engine Driver; existing throttle apps
  simply connect.
- The screens are built with [Dioxus](https://dioxuslabs.com/), compiled to
  [WebAssembly](https://webassembly.org/). The only pieces not in Rust are
  there because someone else's rules require it: the Node-RED node package
  (JavaScript); the Home Assistant integration (Python), which is a real
  project of its own and needs upkeep as Home Assistant changes; and the few
  lines of JavaScript a browser needs for the phone's offline queue.
- A tiny core; modules, each made of a few crates (one for each of its parts),
  that list the modules they build on; a program that is a list of modules.
  Modules are normally built in. A plugin is the same thing delivered while
  the program runs, as an opt-in that comes later (ARCH-2). A plugin runs for
  the whole install and everyone who uses it. A module or a plugin that has been
  switched on stays part of the program until someone switches it off, whoever
  switched it on. Every optional module can be switched off in the office's
  settings. Once it is off, everything about it disappears except its own
  entry in the office's list of modules, where it can be switched back on.
  No screen shows any other button, menu entry, empty space, or setting for
  it, and the program otherwise looks and works as if it had never been
  built in. The fast clock and the Node-RED automations are optional modules
  like the rest. With the fast clock off, nothing that runs by it is offered.
  The model date and time are gone, trains do not run on their timetable,
  and nothing follows the clock. Paperwork for running trains shows the
  real date and time. Trains can still be automated in other ways, such as
  from Home Assistant.
- One permanent ID per thing, used everywhere a key is needed, in the
  strictest form a key will ever have to take: the TID, which is the format AT
  Protocol gives to record keys it generates (ARCH-3). The label code a person
  writes on a label is never used as a key, because it is there for people.
  The identifiers that JMRI gives things stay JMRI's.
- Home Assistant gets a real integration. Everything in it can be switched
  off, and to-do lists, calendar entries, and notifications start off.
- Node-RED for visual flows, Python for scripts.
- Dispatch-R has no AI of its own; the user brings an assistant.
- AT Protocol records have an audience: everyone, a group, or only you.

### JMRI

- A layout kept for JMRI is always a folder that JMRI can open. A new layout is
  kept for JMRI unless someone picks another program. A layout kept for another
  program follows that program instead (ARCH-9). The extras that only Dispatch-R
  keeps sit in a subfolder that JMRI ignores.
- Dispatch-R keeps rolling backups of every file it writes. A person can undo a
  saved change.
- If another program changes a file that Dispatch-R was about to save, Dispatch-R
  does not write any file until that program has stopped using the files and a
  person confirms which version is accurate.
- A folder stays in the JMRI file-format version it was found in. Dispatch-R
  never upgrades it silently.
- JMRI's decoder and signal definitions are converted into formats made for
  Dispatch-R and shipped under the project's license. Each converted file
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

### Inventory

- Inventory is built before the rest of operations. It covers physical places,
  boxes, containers, bad orders, and work stages. Inventory reads them from
  the way a layout's folder already keeps them in JMRI.
- The read-only inventory screen opens a live JMRI folder, read-only, so its
  owner can look things up while still doing inventory in JMRI.
- The next label code offered is one past the highest in use anywhere in
  the layout's folder, across every railroad it models (INV-10). A lower one
  that happens to be unused is handed out only if the user says it may be,
  because it may already be written on a label. Each scheme (item codes,
  container codes) counts on its own.
- Labels and label codes are optional (INV-6, INV-14, INV-25). A collection can
  have several models with the same road and number. See INV-14 for the ways to
  tell them apart. Amounts are kept in one currency per layout (INV-31).
- Whether stored equipment is marked out of service (INV-15) is a setting for
  each layout. The setting is offered, never assumed: some layouts keep cars in
  off-layout staging that trains are meant to pull from.

### Order

- The second hardware connection is built just before decoder programming,
  which changes the order in ORD-4. The other work done then is the part of the
  Home Assistant work that lets a layout already run through JMRI switch over
  without losing what it has there (its locomotives, track power, switches,
  sensors, and fast clock as Home Assistant entities, with the commands that go
  with them). LocoNet is the first hardware connection, and the DCC-EX
  native protocol is the second. LocoNet is a shared bus: the command
  station and every program on it see the same messages, so Dispatch-R can
  drive a train beside a JMRI that is still in use. The first AT Protocol
  records can also come earlier if the owner wants.

### Security

- Secrets belong to the install: passwords, sign-in sessions, the one-time setup
  code, and the keys for Home Assistant, MQTT, AT Protocol, and any mail server
  are kept outside the layout's folder. They are never copied by a check-out,
  never carried along with the folder, and never handed to JMRI with it.
- Wherever the layout's folder is one someone uses, the read-only inventory
  screen is given it read-only by whatever serves the folder to the program (a
  read-only mount, file permissions, or the file share), so that "cannot change
  anything" does not rest on the code being right.
- The server may face the internet. Every web address asks for sign-in or an
  invite. The exceptions are a short fixed list (the sign-in and invite pages,
  the files the web page is made of, which carry nothing about any layout, the
  page where a one-time setup code creates the first sign-in, which is never
  offered over the internet, an unguessable calendar link that is served on
  the local network only unless the user opens it up, roster pictures for
  throttle apps on the local network, and the files AT Protocol sign-in needs)
  and, until sign-in is built, the read-only inventory screen. That screen is
  offered on the local network only and never through a reverse proxy or a
  tunnel. The exception ends with the first version that has sign-in.
- The open throttle protocols have no sign-in, so they stay on the local
  network. WiThrottle is an example. Dispatch-R never offers these protocols
  through a proxy. The role a throttle app is given is for convenience, and
  cannot keep anyone out, because any app can copy another's name. For the
  public, a limited throttle is offered as a web page only.
- A person or a program that has a permission can use it from anywhere, the
  internet included. This rule covers running trains, confirming that a track is
  clear, and releasing a lock. If a camera shows the track, Dispatch-R shows the
  live picture beside the button.
- Some actions can run code on the Dispatch-R computer or send its sign-in to
  another computer. These are editing or approving a flow or a script,
  installing a plugin or an extension, and approving a network share. They work
  over the internet once the install's owner turns on one setting. The setting
  is off at first, and it can be turned on only from the local network.
- A script runs once someone who may allow it has said that it may, and one
  that has changed or arrived from elsewhere needs that word again. An install
  can instead be set to let every script run without asking. A script can do
  things outside Dispatch-R, such as start other programs (ARCH-6). Dispatch-R
  does not control what those programs do.
- A token that may create other tokens (ACC-7) can pass on only what it holds
  itself.
- A security review comes before each step that exposes more.

### Safety

- Moving a train is a permission. A person, a guest, a token, an automation,
  or a Home Assistant install can move trains only if it has been given that
  permission.
- Switching track power on needs the same permission as moving trains, because
  a command station can start trains again when it powers up.
- While trains run by the fast clock, the permission to move trains is also
  needed to start the clock, to switch its module on, or to change its speed,
  date, or time, because trains on the timetable may set off (UI-20).
- A stop from a valid source is never refused, whatever permissions the source
  has. This rule covers stopping one train and making the emergency stop. A valid
  source is anyone who holds a throttle, however limited, and any person or
  program that comes in through a sign-in, an invite, a token, an adapter, or
  an open throttle protocol. A token that was revoked or has run out is not a
  valid source.
- Emergency stop is on every screen that can move a train through
  Dispatch-R (HW-10), and a press of the emergency-stop button in a throttle
  app is carried out as the same stop of every train.
- A person's controller whose connection goes away, such as a phone that drops
  off the network, has its trains stopped. Whether that stops only those
  trains or every train is a setting. By default, only those
  trains stop, because someone in the room knows where their
  train stopped and can tell everyone else. For a remote operator,
  who is not in the room, every train stops by default. Remote
  means reaching Dispatch-R over the internet at the time; someone out of
  sight but on the local network counts as in the room. A speed set over MQTT,
  from Home Assistant, or by an assistant holds for as long as that way in to
  Dispatch-R is up; by default it has no time limit of its own. For an
  assistant, that does not end with the conversation: a train it set moving
  keeps running afterwards. Dispatch-R does not detect a flow or a script behind
  MQTT or Home Assistant that dies while that link stays up, or an assistant
  that has gone, and its train keeps its last speed. A time limit can be set on
  such a way in by those who want that caught.
- Paths that reach the track without going through Dispatch-R are outside its
  control.
- An assistant or a Home Assistant automation can do whatever a person with
  the same permissions can do (AI-1, HA-4). What it may do is set by the
  permissions it was given, and nobody can give anyone more permission than
  they hold themselves.
- Dispatch-R never chooses to update or restart itself while a train is
  moving, whether one it is driving or one it detects being driven. Whenever
  Dispatch-R itself has to stop a train, other than one person's whose
  controller dropped off or that track power went off under (HW-15), it makes
  an emergency stop: every train on the layout is set to zero, not only that
  one. A train stopped where nobody can see it is there for one that kept
  running to hit. The rule covers a program losing its hold on a train it was
  driving (not the hold an emergency stop has just ended, since nothing is
  moving by then), a module that is driving trains being switched off,
  Dispatch-R being told from outside to stop or restart while it is driving
  any train (by the operating system, a container, or a person), and Dispatch-R
  coming back from a crash to find it had been driving trains. If it is
  driving nothing, it stops nothing. After any restart it never turns track
  power on or resumes a train by itself, and the fast clock comes back stopped
  (HW-6, UI-20).

### Where Dispatch-R parts ways with JMRI

Dispatch-R leaves out some JMRI features and changes how others work.
They are listed below, and the documents explain plainly what a user loses
(JMRI-7). Any of these choices can be revisited if the owner asks, and
once plugins can be loaded, anyone may build one that fills one of these gaps.

- JMRI's Logix and LogixNG rules, and its Jython scripts, do not run in
  Dispatch-R. They stay in the folder untouched and still run in JMRI. Anything
  a JMRI setup does through them, a script run at startup for instance, stops
  while Dispatch-R has the layout. LogixNG is one of the largest pieces of JMRI;
  Dispatch-R offers its own recipes, Node-RED, and Python for the same jobs. A
  simple script may be convertible to Dispatch-R's Python; one that builds Java
  windows is not.
- A track diagram edited in Dispatch-R does not show those edits in JMRI's
  Layout Editor. The tables behind it (blocks, signals) are written back; the
  drawing is not, because that format is the hardest in JMRI to write.
- Programs that talk to JMRI's web and JSON interface need JMRI. Existing
  throttle apps are not affected: they use the WiThrottle protocol, which
  Dispatch-R speaks.
- Command stations other than DCC-EX and LocoNet come later, as people ask.
