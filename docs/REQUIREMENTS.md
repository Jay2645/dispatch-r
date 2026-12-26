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
  collection, or club stay out. PROJ-5 lists the places where a name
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
- **JMRI-5.** Dispatch-R works with a layout whose folder is on a network share
  (SMB) without issues. If the data folder of Dispatch-R is on a network share,
  Dispatch-R still runs, and warns at every start.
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
  label code in a car's road number, are fair game. A person enters the road
  names and numbers. Dispatch-R must never secretly change them to make JMRI
  work better.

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
  it made. If a token is revoked or runs out while a program is driving a train
  with it, the program loses that train. Dispatch-R immediately stops that
  train. Dispatch-R also stops every other train that could reach it (section
  17). A token that is not driving a train ends without stopping any. Dispatch-R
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
  expires. By default, the code works only on the local network. The person can
  also let the code work over the internet. The guest types the code into
  Dispatch-R and gets one throttle, with the locomotives they are handed.
- **ACC-11.** The office lists the people of the layout, each with a role
  (such as dispatcher, engineer, or shop crew) and the permissions it gives,
  which can also be changed one by one, and shows whether each has joined.
  Someone allowed to invite people invites a person with a role: the invite is
  a link or code shown on screen, handed over any way, and where the install
  has been set up to send e-mail it can also be e-mailed. They choose their
  own password when they join. An invite can be taken back before it is used,
  and a person can be removed. The office shows who gave each role and each
  permission.
- **ACC-12.** Every screen works in each of the three major browser
  engines: [Chromium](https://www.chromium.org/),
  [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko)
  ([Firefox](https://www.firefox.com/)), and [WebKit](https://webkit.org/)
  ([Safari](https://www.apple.com/safari/)), and so in every browser built on
  them, such as Chrome and Edge. Screens use only web features that are
  [Baseline](https://web.dev/baseline) "widely available".
- **ACC-13. Any assistant can connect.** Some assistants cannot use an API
  token. A person can connect one of these assistants by approving it on a
  Dispatch-R page. That page uses the sign-in from the
  [MCP](https://modelcontextprotocol.io/) standard, and it works only over
  HTTPS. Dispatch-R treats the approval as an API token, so every rule in ACC-6
  applies to it. The approval stays valid after a conversation ends. It also
  stays valid if the assistant stops renewing the temporary key that it got when
  it signed in. Some assistants run on the servers of the company that makes them.
  Those assistants connect over the internet. Dispatch-R accepts an approved
  assistant from any network address. The person who approves an assistant can
  limit it to the local network.
- **ACC-14. A shared computer needs no sign-in at the keyboard.** A computer
  that people use one after another, such as a club's computer, can be set up so
  that nobody signs in at it. The setup page offers that choice, and someone who
  may manage people can set up such a computer later. The person at the keyboard
  can pick or type a name, and never has to. The history records that name, and
  shows that nobody checked it. Anyone who walks up can do what that computer
  may do, and the page that sets the computer up shows that sentence in plain
  words.
- **ACC-15. An install has no owner.** Several sign-ins can hold every
  permission, and at least one always does. If the people who could help have
  died or left, whoever can open the data folder of the computer that runs
  Dispatch-R gets back in with a one-time link. Everyone who holds every
  permission then sees a notice that such a link was used.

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
  Each locomotive's speed curve and momentum settings are kept with its record.
  The earlier settings are kept too, including the first settings that
  Dispatch-R read. A person can then compare a change with the earlier settings,
  or undo the change. The PurpleHat has a method for speed matching that needs a
  special car. That method is worth investigating.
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
  Digitrax. If Digitrax offers license terms, the LocoNet crates adopt those
  terms. If Digitrax asks for LocoNet to be withdrawn, only the LocoNet crates
  are removed (HW-9).
- **HW-9.** Everything specific to one manufacturer is kept isolated from the
  rest of the project, whether the manufacturer is Digitrax,
  [NCE](https://www.ncedcc.com/), or anyone else. If a manufacturer ever sends a
  cease-and-desist letter, only the part for that manufacturer is removed. The
  rest of the project carries on.
- **HW-10.** An emergency stop is a button that sets the speed of all trains
  to zero. Every screen that can move a train has it, such as a throttle, the
  dispatcher's desk, a local panel, speed matching, running a locomotive, and
  sending an automated train. On a throttle, the button is the largest control.
  The dispatcher's desk and a local panel mostly show what the person there
  needs for their job. On those two screens, the button is easy to find. The
  button is at least the size of a touch target. On every other screen that can
  move a train, the button is the largest control. A person can attach a
  throttle beside the switches on the desk or on a local panel. Hiding the
  throttle does not detach it. The throttle stays attached until someone closes
  it or hands it to someone else. While a throttle is attached, the button is
  the largest control on the desk or the local panel. Some screens cannot move a
  train but can switch track power on from the top bar. Those screens show a
  compact stop key beside the power switch. If track power is on, the key is
  there. If Dispatch-R cannot tell whether track power is on, the key is there
  too. Anyone who may switch track power on can press the key. On a phone, the
  key stays in view even when the top bar slides away. The stop raises an event.
  The stop also ends the hold that programs have on their locomotives. If an
  automation was driving a locomotive, its next speed change is refused. The
  automation has to ask for the locomotive again. If the stop has not been
  cleared yet, Dispatch-R refuses. Clearing the stop is a deliberate act by a
  person or a program that has been given the permission to clear it. For
  example, a script that stopped everything because it detected a derailment can
  clear the stop once the derailment is dealt with. An engineer with the
  permission can clear the stop with a spoken command. The stop does nothing
  else. In particular it leaves track power as it was, wherever the command
  station allows, and a person at a throttle can still drive.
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
  on the model. If the dispatcher of that area (UI-27) is signed in to
  Dispatch-R, they can grant a crew's request for clearance. Dispatch-R then
  lines the route that the crew asked for. A route lined this way works like a
  route that the dispatcher sets from the panel. The crew hears the grant only
  after the route is lined. If the route cannot be lined, the dispatcher and the
  crew are both told, and nothing is granted. A message read from AT Protocol
  never counts as a grant, a release, or a report that a train is clear. The log
  can be narrowed to one train, and each dispatcher's area can have its own
  channel.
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
- **HW-16.** If a locomotive is bad-ordered while someone is driving it,
  Dispatch-R records the bad order at once. The locomotive stays on the throttle
  until it has stopped, and then it can be released. No other locomotive is put
  on the throttle unless the person driving picks one.
- **HW-17.** One layout can use many command-station and bus connections at
  once, some reached through helper machines on the network (such as a small
  computer beside a section of the layout), while one server keeps the layout.
  Its events keep up with about 1,300 trains reporting where they are. If
  Dispatch-R loses a connection to the layout while it is driving a train, every
  screen shows what was lost. Trains depend on command stations, track power,
  detectors, switches, and signals. If the lost connection carries any of these,
  Dispatch-R makes the emergency stop at once through every connection still
  reached, and through the lost one the moment it is back. If Dispatch-R cannot
  tell whether trains depend on something that the connection carries, it makes
  the stop too. A connection that carries only lights or sound stops no train.
  If a helper machine is lost, everything connected to it counts as lost. If a
  program was driving a train through the lost connection, the program has lost
  that train (section 17). The office lists every computer on the layout,
  including the computer that runs Dispatch-R. For each computer, the list shows
  what the computer runs, its state, and when Dispatch-R last heard from it.
- **HW-18.** Dispatch-R interlocks the switches and signals it controls the way
  real railways do: a switch does not move under a train, in a locked route, or
  inside a track warrant in force (other than for the crew holding it, or for a
  crew that shares that track under UI-31); a signal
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
  train that runs itself can make that report for its own train if Dispatch-R
  lined the route for the run, a sensor at the stopping place has reported the
  train, and the lengths of that track and of the train are recorded (HW-22). A
  route that a program makes there counts as its word that the track is clear,
  as its author set it to, since a simple loop needs no detection: a flow or
  script once approved (AUTO-8), any other program once the layout's setup lets
  it act there. If Dispatch-R picks the track for the program, someone has to
  confirm that the track is clear (HW-23). On track with no detection, a signal
  that works by itself follows the switches. If trains share that track under
  UI-31, a signal there stays at stop. All the other rules above still
  apply. A switch without feedback counts as lined once the command station
  accepts the command. If a false occupancy reading holds a lock, someone with
  the permission to release locks can release that lock for a limited time.
  Paths that reach the track without going through Dispatch-R (HW-4) are outside
  this, and a switch moved that way is shown as it is.
- **HW-19.** A decoder can be programmed on the programming track, or on the
  main while its locomotive is on the layout. A write on the main reaches every
  decoder on that address. Before the write, Dispatch-R names the other
  locomotives and cars on record that answer to the address. Dispatch-R refuses
  a write that could change a locomotive that someone else holds. Dispatch-R
  also refuses a write that could make a moving locomotive stop obeying its
  throttle. While a locomotive is moving, a write cannot change its address,
  direction, or speed steps, or reset its decoder. [Record
  0010](architecture/0010-train-safety.md) has the full list of these writes.
  When a value is confirmed on a locomotive, Dispatch-R saves the value to the
  record of that locomotive. If other locomotives or cars share the address,
  Dispatch-R offers to save the value to their records too. Those records show
  the value as unconfirmed. On the programming track and on the main, Dispatch-R
  picks a way of reading and writing that the command station and the decoder
  support. A person never has to choose one. Hardware usually cannot read a
  value back on the main. If the value cannot be read back, a person or a
  program has to confirm that the write worked. That person or program must have
  permission to confirm decoder writes
  ([0001](architecture/0001-architecture-outline.md) section 1). A visiting
  locomotive's record names the locomotive's owner. The record also shows a note
  that asks anyone who programs the locomotive to check with the locomotive's
  owner first. If another locomotive has the same address, a write to that other
  locomotive can also reach the visiting locomotive's decoder. Before any write
  can reach the visiting locomotive's decoder, Dispatch-R asks the person who is
  programming whether the visiting locomotive's owner agreed to the change.
  Dispatch-R sends the write only after the person answers yes. Dispatch-R also
  saves that person's name in the visiting locomotive's record. The rule is the
  same on the programming track and on the main.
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
- **SETUP-2. Dispatch-R opens like any other program.** A person double-clicks
  its icon, and the screen appears. The person types no command, edits no
  settings file, and never has to deal with a server or a network address. While
  Dispatch-R is open, phones and other computers on the network can use it too.
  If this copy of Dispatch-R is already open, the icon shows it again. If
  Dispatch-R cannot start, the reason appears on the screen in plain words.
- **SETUP-3. The first start works with nothing set up.** Dispatch-R chooses its
  own settings. The setup page comes first. There, a person chooses how to sign
  in. Dispatch-R then asks only what it cannot work out. For example, it asks
  which layout to open and whether closing the window quits it. A person picks
  an existing layout from a list or a folder, or starts a new layout.
- **SETUP-4. On Windows and Linux, Dispatch-R opens in a separate window.** An
  installed copy has this window. A copy on a USB stick for Windows has it too.
  The window has the Dispatch-R icon and no address bar or tabs. The window
  shows the same pages that a phone gets. If the computer lacks a part that the
  window needs, or the part is too old, Dispatch-R opens in the browser instead.
  On a computer with no screen, nothing opens.
- **SETUP-5. Installing on Windows is ordinary.** One downloaded file installs
  Dispatch-R. No internet connection is needed. Dispatch-R then has an icon on
  the desktop and in the Start menu. A person removes Dispatch-R in the Windows
  settings, as with any other program. Removing it never deletes a layout.
- **SETUP-6. Dispatch-R runs from a USB stick on a Windows computer, with
  nothing to install.** The stick holds the program, the layout, and the
  install's data folder. A person opens the stick and double-clicks one icon. On
  a computer that is new to the stick, Dispatch-R opens without a password. If
  the person signed out, or someone ended that sign-in, the sign-in page opens
  instead. On such a computer, a person who is signed in chooses which hardware
  to connect to. Until then, Dispatch-R connects to none. While Dispatch-R runs
  from a stick, a reminder beside Quit asks the person to quit before taking the
  stick out. After a person quits, a message shows when the stick can be taken
  out. The message stays until the person closes it. The setup page of a copy on
  a stick shows a warning: whoever holds the stick can do everything in that
  copy of Dispatch-R.
- **SETUP-7. Every screen on the computer that runs Dispatch-R has a visible
  Quit.** If someone else is connected, or if Dispatch-R is driving a train,
  Quit first shows how many people are connected and which trains Dispatch-R is
  driving. If it is driving any trains, Quit also shows that quitting stops
  every train. On the setup and sign-in pages, it shows how many trains instead
  of which ones. The person then quits or keeps Dispatch-R running. The window
  stays until everything is saved. If a save fails, the window shows that in
  plain words. The person can still quit. Anyone at that computer can quit from
  the window, from the icon near the clock, or from the page that Dispatch-R
  opened. They do not have to sign in. Some other page may be open with nobody
  signed in. Quit on that page shows how to get back to the page that Dispatch-R
  opened. A web page from somewhere else cannot quit Dispatch-R by sending it a
  request.
- **SETUP-8. Dispatch-R helps a person connect a phone.** Windows may ask
  whether Dispatch-R can use the network. Before Windows asks, Dispatch-R shows
  which answer lets phones connect. It also shows that an administrator of the
  computer may have to give that answer. If a phone cannot reach Dispatch-R, the
  page for connecting a phone lists the steps to try.
- **SETUP-9. Dispatch-R comes as a `.deb`, an `.rpm`, and a
  [Flatpak](https://flatpak.org/) for Linux.** Each package adds Dispatch-R to
  the menu of programs. A person can also set Dispatch-R to start with the
  computer. Removing the package never deletes a layout.
- **SETUP-10. An installed copy keeps running when its window closes.** Its icon
  stays near the clock, and a message shows that Dispatch-R is still running,
  and how to quit it. The icon is there even when Dispatch-R opens in the
  browser instead. The icon opens the window again. The icon also has a menu
  with "Open Dispatch-R", "Open in the browser", and "Quit Dispatch-R". Setup in
  the window asks whether closing the window keeps Dispatch-R running or quits
  it. "Keep running" is already chosen, and a person can change the answer
  later. A person may be driving a train in the window. If that person closes
  the window, Dispatch-R does what it does when a phone drops off the network
  (section 17). If closing the window quits Dispatch-R, the window first asks
  the same question as Quit (SETUP-7). If Dispatch-R is set to start with the
  computer, closing the window never quits it. The settings show that. In every
  other case, closing the window quits Dispatch-R if the desktop shows no such
  icons. Some Linux desktops do not. Setup then does not ask. A copy on a USB
  stick always quits when its window closes. It offers no choice.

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
- **AUTO-7.** While the fast clock is on, a scheduled train runs on chosen days
  of the week. If a train does not run on the weekday of the model date, the
  train is shown as not running today.
- **AUTO-8.** An automation is a Node-RED flow or a
  [Python](https://www.python.org/) script. Layout setup lists all the
  automations on the layout. Every automation has a switch to turn it on or
  off, and a way to open it in Node-RED or the script editor. If the author
  of an automation has described the parts of the layout it works on, the list
  shows that description too. A new flow is started in Node-RED. Turning on
  a flow or a script approves it. An approved flow or script can act through
  Dispatch-R. See section 17 for the rules that scripts follow. If risky actions
  are allowed over the internet (section 17), a person can also turn on a flow
  or a script over the internet. Turning off a flow or a script withdraws its
  approval. A flow that is turned off may keep running in Node-RED. If someone
  turns off a flow or a script while it is driving a train, Dispatch-R stops
  that train. Dispatch-R also stops every other train that could reach it. The
  same happens when any other program loses its hold on a train it is driving
  (section 17). Dispatch-R gives a separate token to each approved flow or
  script, and revokes that token when someone turns the flow or script off.
  After that, Dispatch-R refuses everything that the flow or script sends, even
  a stop (ACC-6). The flow or script can still reach anything else it could
  reach before, such as another flow in the same Node-RED or a separate
  connection to the layout (section 17). If one flow is off while another flow
  in the same Node-RED is still on, the list shows a message like "Another flow
  is still on" next to the flow that is off.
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
- **ARCH-3.** Each thing has one key, and the same key is used everywhere. A key
  is used in several places, and some places limit what a key can look like.
  Dispatch-R makes every key follow the strictest of those limits.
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
  comes from the author's repository over the internet. If risky actions are
  allowed over the internet (section 17), a person can also add an extension
  over the internet. Plugins follow the same rule. Nothing in the catalog is
  checked by the project, and the person installing takes on all the risk. They
  see one plain warning when they install. An update never installs by itself.
  Extensions that are only files come first (Python scripts, Node-RED flows,
  translation packs); compiled plugins come last, once plugins can be loaded at
  all. The rules for plugins and scripts still hold: a script still needs
  someone's agreement before it runs.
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
  on GitHub changes, the same main branch is pushed to Tangled, unchanged. If
  people set up a clone before GitHub went down, they can still build and check
  changes in it. They review each other's changes on Tangled. If an outage lasts
  a long time, the owner may merge on Tangled. When GitHub is back, GitHub's
  main branch is brought up to date.
- **PROJ-3.** The README explains plainly that the project is co-written with
  the help of LLMs, and gives the reason. The README also explains that a person
  stays in the loop so that nothing committed is fully vibe-coded, and points to
  the contribution rules and the AI policy.
- **PROJ-5. Nothing personal is committed.** Anything committed is scrubbed of
  personal details, and no committed file refers to the owner by name. Anyone
  should be able to fork the project and work with it. Only these things may
  identify the person who runs a repository:
  - the copyright line in the license;
  - the web address of the repository;
  - the web address of the mirror; and
  - the name and e-mail address on that person's commits.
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
    in from outside is reviewed that way by the owner. The owner reviews and
    merges every pull request, with one exception. If every commit in a pull
    request is from
    [Dependabot](https://docs.github.com/code-security/dependabot), an AI agent
    that works for the owner may review and merge it.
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

- One server program with a web interface. It can run all the time, or only
  while someone has it open (SETUP-2). Every screen is a web page. The
  Dispatch-R window on Windows and Linux shows those same pages (SETUP-4).
- The phone side is a web page in the phone's browser. Dispatch-R has no phone
  app of its own and needs no change to Engine Driver; existing throttle apps
  simply connect.
- The screens are built with [Dioxus](https://dioxuslabs.com/), compiled to
  [WebAssembly](https://webassembly.org/). The only pieces not in Rust are
  there because someone else's rules require it: the Node-RED node package
  (JavaScript); the Home Assistant integration (Python), which is a real
  project of its own and needs upkeep as Home Assistant changes; and the few
  lines of JavaScript a browser needs for the phone's offline queue.
- The core is tiny. A module has a few parts, and each part is a crate of its
  own. Each module lists the other modules it builds on. The Dispatch-R program
  is put together from a list of modules. Modules are normally built in. A
  plugin is a module that is loaded while the program runs. Nobody has to use
  plugins. The first modules are all built in, and support for plugins comes
  later (ARCH-2). A plugin runs for the whole install and everyone who uses it.
  A module or a plugin that has been switched on stays part of the program until
  someone switches it off, whoever switched it on. Every optional module can be
  switched off in the office's settings. Once it is off, everything about it
  disappears except its own entry in the office's list of modules, where it can
  be switched back on. No screen shows any other button, menu entry, empty
  space, or setting for it, and the program otherwise looks and works as if it
  had never been built in. The fast clock and the Node-RED automations are
  optional modules like the rest. With the fast clock off, nothing that runs by
  it is offered. The model date and time are gone, trains do not run on their
  timetable, and nothing follows the clock. Paperwork for running trains shows
  the real date and time. Trains can still be automated in other ways, such as
  from Home Assistant.
- Each thing has one permanent ID, and that ID is used everywhere a key is
  needed. The ID is a TID. AT Protocol uses the same format for the record keys
  it generates. Other programs and services that read a key can have rules about
  how the key is written. A TID follows the strictest of those rules (ARCH-3).
  The label code a person writes on a label is never used as a key, because it
  is there for people. The identifiers that JMRI gives things stay JMRI's.
- Home Assistant gets a real integration. Everything in it can be switched
  off, and to-do lists, calendar entries, and notifications start off.
- Node-RED for visual flows, Python for scripts.
- Dispatch-R has no AI of its own; the user brings an assistant.
- AT Protocol records have an audience: everyone, a group, or only you.

### JMRI

- A layout kept for JMRI is always a folder that JMRI can open. A new layout is
  kept for JMRI unless someone picks another program. A layout kept for another
  program follows that program instead (ARCH-9). What only Dispatch-R keeps is
  in a database in the data folder of Dispatch-R. The layout's folder has a
  subfolder that JMRI ignores. A copy of the database is in that subfolder.
- Dispatch-R keeps rolling backups of every file it writes. A person can undo a
  saved change.
- Dispatch-R saves every change in its own database first. When the home
  program's files can take the change, Dispatch-R writes the change there too.
  Dispatch-R never refuses a change only because the home program's files cannot
  take it now.
- If another program changes a file that Dispatch-R was about to save,
  Dispatch-R does not write any of that program's files until that program has
  stopped using the files and a person confirms which version is accurate. If a
  save has moved one of those files aside, Dispatch-R puts the file back under
  its own name before it stops writing.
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
  licensing screen (HW-8). The code for the protocol lives in its own crate
  (HW-9), and the connection lives in a second crate. Nothing outside these two
  crates depends on them, and the program builds and runs without them. HW-8
  covers the license of both crates.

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
  tell them apart. A price is kept as it was paid, and totals are in one
  currency per layout (INV-31).
- Whether stored equipment is marked out of service (INV-15) is a setting for
  each layout. The setting is offered, never assumed: some layouts keep cars in
  off-layout staging that trains are meant to pull from.

### Order

- The second hardware connection is built just before decoder programming,
  which changes the order in ORD-4. Some layouts already use Home Assistant
  through JMRI. Dispatch-R will be able to move those layouts over from JMRI.
  That feature is also built just before decoder programming. After a layout has
  moved over, Home Assistant still has its entities for the locomotives, track
  power, switches, sensors, and fast clock. The commands for those entities
  still work. LocoNet is the first hardware connection, and the DCC-EX native
  protocol is the second. LocoNet is a shared bus: the command station and every
  program on it see the same messages, so Dispatch-R can drive a train beside a
  JMRI that is still in use. The first AT Protocol records can also come earlier
  if the owner wants.

### Security

- Secrets belong to the install: passwords, sign-in sessions, the one-time setup
  code, the one-time code for a forgotten password, and the keys for Home
  Assistant, MQTT, AT Protocol, and any mail server are kept outside the
  layout's folder. They are never copied by a check-out, never carried along
  with the folder, and never handed to JMRI with it.
- If people still work in a layout's folder, the read-only inventory screen must
  have read-only access to the folder. The person who sets up the screen can use
  a read-only mount, file permissions, or the settings of the file share. A bug
  could make the screen try to change a file. If that happens, the computer or
  the file share blocks the change.
- The server may face the internet. Every web address asks for sign-in or an
  invite. The exceptions are a short fixed list:
  - the sign-in and invite pages;
  - the files the web page is made of, which carry nothing about any layout;
  - the page where a one-time setup code creates the first sign-in, which is
    never offered over the internet;
  - the page for a forgotten password, where a one-time link from the data
    folder signs a browser in, which is never offered over the internet;
  - an unguessable calendar link that is served on the local network only unless
    the user opens it up;
  - roster pictures for throttle apps on the local network;
  - the web addresses that Dispatch-R offers for signing in an assistant
    (ACC-13). These addresses work only over HTTPS;
  - the files AT Protocol sign-in needs;
  - Quit, from the page that Dispatch-R opened itself on its own computer
    (SETUP-7);
  - the page that a copy on a USB stick opens itself on its own computer, for
    the person who was signed in there last (SETUP-6);
  - until sign-in is built, the read-only inventory screen. That screen is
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
  over the internet once someone who holds the permission for it turns on one
  setting. The setting is off at first, and it can be turned on only from the
  local network.
- A script runs once someone who may allow it has said that it may, and one
  that has changed or arrived from elsewhere needs that word again. An install
  can instead be set to let every script run without asking. A script can do
  things outside Dispatch-R, such as start other programs (ARCH-6). Dispatch-R
  does not control what those programs do.
- If a token creates another token (ACC-7), the new token can have only
  permissions that the old token has. If the old token is limited to the local
  network, the new token has the same limit. If the old token has an end date,
  the new token ends on that date or earlier.
- A security review comes before each step that exposes more.

### Safety

- Moving a train is a permission. A person, a guest, a token, an automation,
  or a Home Assistant install can move trains only if it has been given that
  permission.
- Switching track power on needs the same permission as moving trains, because
  a command station can start trains again when it powers up.
- While trains run by the fast clock, the permission to move trains is also
  needed to start the clock, to switch its module on, or to change its speed,
  date, or time, because trains on the timetable may set off (UI-20). A train
  that the timetable starts acts with the permissions of whoever last started
  the clock.
- A stop from a valid source is never refused, whatever permissions the source
  has. This rule covers stopping one train and making the emergency stop. A
  valid source is anyone who holds a throttle, however limited, and any person
  or program that comes in through a sign-in, an invite, a token, an adapter, or
  an open throttle protocol. A token that was revoked or has run out is not a
  valid source. If an MQTT broker loses its connection to Dispatch-R, the broker
  may hold a stop until the connection returns. Dispatch-R drops a stop that a
  broker held back in this way, and every screen shows at once that a stop was
  dropped.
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
  sight but on the local network counts as in the room. A speed can also be set
  over MQTT, from Home Assistant, or by an assistant. If the speed came over
  MQTT or from Home Assistant, the train keeps that speed while the MQTT or Home
  Assistant connection is up. If the speed came from an assistant, the train
  keeps that speed while Dispatch-R's assistant interface is running. By
  default, the speed has no time limit of its own. If an assistant set a train
  moving, the train keeps running after the conversation ends. A flow or a
  script can stop working while its MQTT or Home Assistant connection stays up.
  An assistant can disconnect or stop working. Dispatch-R does not detect any of
  these cases, and the train keeps its last speed. A time limit can stop the
  train when a flow, a script, or an assistant stops working. A person can set
  the time limit for the MQTT connection, the Home Assistant connection, or the
  assistant interface.
- Paths that reach the track without going through Dispatch-R are outside its
  control.
- An assistant or a Home Assistant automation can do whatever a person with
  the same permissions can do (AI-1, HA-4). What it may do is set by the
  permissions it was given, and nobody can give anyone more permission than
  they hold themselves.
- Dispatch-R never chooses to update or restart itself while a train is moving.
  If Dispatch-R detects that another program or throttle is driving a train, it
  waits for that train too. If Dispatch-R itself has to stop a train, it makes
  an emergency stop. The emergency stop sets the speed of every train on the
  layout to zero. A train can stop where nobody can see it. If the other trains
  kept running, one of them could hit it. In three cases, Dispatch-R can stop
  only some trains. If a person's controller drops off, Dispatch-R stops either
  that person's trains or every train. A setting controls which. If a track
  loses power, Dispatch-R stops the locomotives it was driving on that track. If
  a program was driving one of them, Dispatch-R makes the emergency stop
  (HW-15). If a program loses its hold on a train it was driving, Dispatch-R
  stops that train. Dispatch-R also stops each train that could reach the
  program's train. Dispatch-R finds those trains by following the track out from
  the program's train in every direction. The way the switches are set makes no
  difference. All the other trains keep running. If Dispatch-R cannot tell where
  a train is, it stops that train too. If Dispatch-R cannot tell which trains
  could reach the program's train, Dispatch-R makes the emergency stop. An
  emergency stop also takes trains away from programs. Every train has been
  stopped by then, and Dispatch-R does not repeat the emergency stop. Dispatch-R
  also makes the emergency stop if a module that is driving trains is switched
  off. The operating system, a container, or a person can tell Dispatch-R to
  stop or restart. If Dispatch-R is driving any train at that moment, it makes
  the emergency stop. Dispatch-R does the same if the computer gives notice that
  it is about to go to sleep. If Dispatch-R comes back from a crash and finds
  that it had been driving trains, it makes the emergency stop too. That stop
  goes only to a connection that is up within five minutes of the crash. After
  five minutes, people have usually dealt with those trains. A stop would then
  surprise whoever is driving. The screen instead shows a message that names
  those trains. The emergency stop is beside their names. Programs may drive
  again after someone who may clear an emergency stop closes that message. If a
  copy on a USB stick comes back on a different computer, the limit is 60
  seconds. Waking from sleep counts as coming back from a crash. While
  Dispatch-R is driving a train, it does not let the computer go to sleep just
  because nobody is using it. If Dispatch-R is driving nothing, it stops
  nothing. After any restart it never turns track power on or resumes a train by
  itself, and the fast clock comes back stopped (HW-6, UI-20).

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
- JMRI has four tools for dispatching: Dispatcher, Warrants, Entry/Exit, and
  CTC. Dispatch-R has one way to dispatch. Dispatch-R does not read the
  sections, transits, recorded warrants, Entry/Exit pairs, or CTC tables that a
  person set up in those tools. That data stays in the folder untouched, and
  JMRI still uses it. Nobody has to enter most of that setup again. Dispatch-R
  finds the routes and works out the locking from the recorded track. JMRI's
  Warrants tool can record a person driving a train and play the recording back.
  Dispatch-R does not play recordings. Dispatch-R drives a train by the signals.
- Programs that talk to JMRI's web and JSON interface need JMRI. Existing
  throttle apps are not affected: they use the WiThrottle protocol, which
  Dispatch-R speaks.
- Command stations other than DCC-EX and LocoNet come later, as people ask.
