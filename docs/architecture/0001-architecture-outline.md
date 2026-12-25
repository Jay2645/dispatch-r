# 0001. Architecture outline

**Status:** Accepted

## Purpose

It draws the whole of Dispatch-R in outline, so that every later record has a
frame to fill in and no two pieces of work build the same thing two ways. It
decides the shape. It does not decide the detail: the last section lists what
is left to later records. Sections 9 to 15 continue in
[0004](0004-architecture-outline-continued.md).

Words used here:

- **Layout:** one model railroad, or a collection kept without track. A layout
  includes any track it has and everything that goes with it (the equipment,
  where it is stored, the people). Dispatch-R keeps a layout as one folder with
  a name and a permanent ID of its own.
- **Home program:** the model railroad program that a layout's data is kept for.
  Each layout has one. Dispatch-R comes with support for
  [JMRI](https://www.jmri.org/), and a new layout is laid out as JMRI lays out a
  profile. This record describes such a layout.
  [0006](0006-reading-and-saving-a-layout.md) covers other home programs.
- **Railroad:** a real or made-up railroad that a layout models, with its own
  name, herald, paperwork, region, and era
  ([0003](0003-label-codes-layouts-and-licenses.md)).
- **Request:** someone or something asking for a change ("move this car to
  shelf 3", "set this locomotive to speed 40"). A request can be refused.
- **Observation:** a report of something that has already happened outside
  Dispatch-R ("a handheld throttle changed this locomotive's speed", "JMRI
  rewrote this file"). An observation is a fact and cannot be refused.
- **Event:** what Dispatch-R announces after either one ("car moved", "track
  power went off").
- **Requester:** the person or program asking, together with how they got in.
- **Entry point:** one of the four ways a browser, or a program using the
  public interface, reaches Dispatch-R.
- **Permission check:** the part of the program that checks every request before
  Dispatch-R carries it out. No other part does this check.
- **Crate:** [Rust](https://www.rust-lang.org/)'s word for a self-contained
  package. It has its own name and version and a declared list of the crates
  it depends on, and it can be published by itself.
- **Module:** a piece that adds something to Dispatch-R: a feature, a hardware
  connection, an integration, or a shared part that other modules build on. A
  module is made of one or more crates, and is normally built in. The word never
  means Rust's `mod` here.
- **Plugin:** a module that is loaded while Dispatch-R runs, instead of being
  built in.
- **Every permission:** the first sign-in made on an install holds every
  permission, also each one that a later module brings. Holding every permission
  is itself a permission, named "Everything". Whoever holds it can give it to
  another person. An install has no owner, so that a club can share one. At
  least one sign-in always holds every permission (0011, section 4). Each
  permission is an ordinary one, and whoever holds one can pass it on to someone
  else or to a program. Record 0011, section 4, gives the limits.
- **Shell:** the part of the program that runs modules. One shell runs in the
  server and one in the browser. Modules handle everything about the layout
  itself, such as its cars and track. A storage module turns the home
  program's files into records and changes into files. The server shell can also
  stop trains. Every hardware connection must have a way to stop trains. The
  hardware abilities module sets that rule. When someone signs in, the server
  shell asks the people module who they are.
- **Storage module:** the module that turns one home program's files into
  records and changes into files ([0006](0006-reading-and-saving-a-layout.md)).
- **The office:** the screens where Dispatch-R is set up.
- **Extras:** a subfolder that Dispatch-R adds to the layout's folder, to
  hold what the home program has no place for. JMRI ignores it.
- **Lease:** a controller's standing claim on the trains it is driving, which
  ends when the controller goes away.

## The decisions, in one page

1. **One server program holds the layout in memory, and nothing else in
   Dispatch-R changes it.** No database is used. JMRI may change the same
   folder; how the two share it is settled in 0004, section 12.
2. **Everything that changes the layout joins one orderly line.** A request
   passes one permission check. An observation is taken as fact. An order to
   stop trains goes straight to the hardware. Every other command to the
   hardware and every change to the files goes through the line.
   Section 1 covers scripts and the paths that lie outside Dispatch-R.
3. **Different types of state are kept apart:** the layout (the folder), the
   install (secrets and this computer's settings), and the live state of the
   layout (in memory only, apart from the list of trains being driven, the
   route locks in force, and the last known place of each train, which section 4
   describes).
4. **Every thing has one permanent ID, in one format, used everywhere.** A thing
   never has a second key. The format is chosen for the strictest place an ID
   will ever be used.
5. **One record per physical thing.** A locomotive is one thing, even though
   JMRI keeps it in separate files.
6. **One public interface covers everything a person can do,** and the web
   page itself uses it. An assistant,
   [Home Assistant](https://www.home-assistant.io/), a flow, or a script can do
   whatever its permissions allow, with nothing added twice.
7. **Each entry point is its own network listener.** Dispatch-R looks only at
   the entry point to decide where a request came from. Nothing written in the
   request can change that.
8. **Everything is a crate with a declared list of what it depends on.** A
   tiny core, modules that build on one another, and a program that is simply
   a list of modules. A plugin is a module delivered a different way.
9. **Protocols and file formats are stand-alone crates** with nothing in them
   about Dispatch-R, and anything specific to one manufacturer is kept in crates
   of its own, so that losing one never touches the rest.
10. **One server runs one layout.**

These decisions follow the standing rules below:

- **Work with JMRI.** Before deciding how to save something, look at how JMRI
  will read it, and save it the way that makes the most sense to JMRI.
- **Lean on what already exists.** When something already built does a job
  better than we would and has a workable interface, Dispatch-R connects to what
  exists instead of rebuilding it. When a published crate does most of a job,
  Dispatch-R uses the crate and, if need be, adds a helper crate of its own on
  top for the rest.
- **Every word a person reads can be translated,** from the first screen.

## The picture

```
 phone / PC browser      throttle apps    MQTT, Home Assistant,     scripts,
 (the web page)          (WiThrottle)     Node-RED, AI assistant    plugins
        |                      |                   |                   |
 [ four entry points ]    [ adapter ]         [ adapters ]        [ adapters ]
        |                      |                   |                   |
        +----------------------+---------+---------+-------------------+
                                         |
                              request + requester
                                         v
                    +---------------------------------------+
                    |          THE PERMISSION CHECK         |
                    |            who is asking?             |
                    |        may they do this, now?         |
                    +---------------------------------------+
                                         |
                                         v            observations
        +---------------------------------------------+  (facts) from
        |  THE LAYOUT, in memory                      |<-- the hardware
        |  each module holds its own part of it       |    and the files
        +---------------------------------------------+
               |                    |                       |
               v                    v                       v
        storage service        events out            hardware connections
        (the home program's    (to every screen,     (DCC-EX, LocoNet,
         data, the extras)      integration and       simulator, Home
                                log that listens)     Assistant devices)

   EMERGENCY STOP skips the line: straight to the hardware.
```

## 1. Requests, observations, and the permission check

- **A request** names the change to make. It carries an ID of its own, chosen by
  whoever sent it. The server looks at the entry point and the sign-in to work
  out who the requester is, and adds that to the request. If the request itself
  gives a name, the server refuses the request. The rule has two exceptions. A
  device on an open throttle protocol has nothing to sign in with and so names
  itself (0004, section 9). A shared computer passes on the name that the person
  at it gave, and the history marks that name as not verified (0011).
- **The permission check** asks one question of one set of rules: may this
  requester do this, now? The answer is not only yes or no. The rules must
  also be able to say "yes, within limits", as for a guest's throttle with a
  speed cap and a time limit. A later record can add a type of answer without
  changing how the check works.
- **A program can do whatever a person with the same permissions can do,** such
  as setting Dispatch-R up, installing a plugin, and confirming a decoder write.
  For permission, the check asks what a requester is permitted, never whether it
  is a person.
- **Nobody can give more than they hold.** A requester can never give anyone,
  itself included, a permission it does not have. A permission that someone has
  passed on lasts only as long as they hold it themselves: the tokens and
  automations a person set up lose whatever permissions that person loses. One
  exception is the declared actions of a module that someone has switched on,
  described below. The other exception is a role or a permission that one
  sign-in gave to another sign-in. It stays until someone takes it away (0011,
  section 4). A role or a permission that a token gave ends with the token, even
  after a sign-in has passed it on. A program's permissions can only have come
  from someone who had them, and "everything a person can do" never becomes
  "anything at all".
- Those rules are plain logic with no I/O, and the same code also builds for the
  browser. The server is the authority. The same rules run in the browser so a
  screen can hide a control the person may not use.
- **The permission check is the only way in.** Only a hardware connection talks
  to hardware, and only to carry out what the permission check has passed. Only
  the storage service touches the layout's folder. These two limits make "one
  set of permissions for every way of moving a train" true in the code and not
  just on paper. The exception is stopping. A request whose only effect is to
  stop a train or bring its speed to zero is never refused when it comes from a
  valid source, whatever permissions that source has. The stop still has to come
  in the way every request does: through sign-in, an invite, a token, an
  adapter, or an open throttle protocol. A guest whose time has run out still
  holds the throttle, and is still a valid source. A token that was taken away
  or has run out is not one, so a stop sent with that token is refused (ACC-6).
  If a broker's link to Dispatch-R was down and the broker held a stop back,
  Dispatch-R drops that stop, and every screen shows it (0004, section 11). An
  emergency stop, the stop when a controller drops off and the stop after a
  crash are never held up by anything (0004, section 11). If a program loses its
  train, Dispatch-R stops that train right away. Dispatch-R also stops every
  other train that could reach it ([0010](0010-train-safety.md), section 3). The
  way Dispatch-R is put together helps hold the line (section 6).
- **Some paths to the track do not pass through Dispatch-R at all,** and it
  cannot police them: a handheld throttle that talks by cable or by radio
  straight to the command station, a network port built into the command
  station, the servers that a network bridge runs, and anything that can
  publish to an [MQTT](https://mqtt.org/) broker that carries
  [LocoNet](https://www.digitrax.com/support/loconet/home/). What comes in that
  way is seen only afterwards, as an observation. A broker used as a transport
  needs access rules of its own, and Dispatch-R warns when it can tell that
  one of these paths is open to guests.
- **A script is one more such path.** A script is
  ordinary [Python](https://www.python.org/), and Python can do whatever the
  computer lets the program do: open the layout's files, open a command
  station's port, start other scripts. Dispatch-R does not fence scripts in.
  People should find it easy to build on Dispatch-R, beyond what its authors
  thought of. Dispatch-R asks only that someone has said a script may run
  (below), and the office explains in plain words what a script can reach.
- **An observation is never put to the permission check.** If a member starts
  a train from a handheld throttle, and Dispatch-R would not have allowed that
  person to, the train is moving all the same, and every screen must show it
  moving. Observations join
  the same line as requests, so everything is in one order and everyone hears
  about it, but the rules can only react to them, never deny them. (A file
  that changed outside Dispatch-R is an observation too, with the safeguards
  in 0004, section 12.)

### Types of request

**Layout changes** alter what is saved: move a car, raise a bad order, add a
locomotive. They must never be lost and are safe to send twice. See 0007,
section 7, for the one way to lose a change that waits.

- A layout change is **answered only when it is on disk.** The web page on a
  phone, once told "saved", can forget the request.
- **A request to change the layout describes how things should end up.**
  "This car is on shelf 3", never "move it along one". A request that creates
  something carries the new thing's ID, chosen by the sender. Carrying out the
  same request twice leaves the layout exactly as carrying it out once.
- **Safe to send twice is not the same as safe to send late.** A phone's queue
  can wait for days, so a change to something that already exists also carries
  what the sender last saw ("it was on shelf 2"). If another person or JMRI has
  changed one of those values since, the request is not carried out. The person
  is shown the request and decides what to do. A late request never quietly puts
  back what someone else changed. Requests that only add something, such as
  logging a new bad order, have nothing to collide with. If the sender is
  allowed to make them, they go through. If the home program's files cannot be
  written now, Dispatch-R saves the change in files that only Dispatch-R uses.
  The change waits there (0004, section 12). The answer is `saved`, so the
  sender can forget the request. A track warrant never waits. Dispatch-R issues
  or releases the warrant at once, or refuses the request (section 5). Every
  record that a request creates carries its own ID. Every entry that a request
  adds to a thing's history also carries an ID. A repeat that arrives after the
  record of request IDs has moved on still finds the entry there under its ID
  and adds nothing. The repeat is answered as done and never overwrites what has
  been changed since.
- **A new label code can collide, so it is treated as a change.** A device
  that creates things while offline may only use item and container codes
  that the layout has set aside for it beforehand, each scheme counted on its
  own. A device that runs out of codes records the new item without one. If
  the layout uses label codes, the item gets a code when the device is back
  in reach. A request to create an item, a set, or a container whose code is
  already taken is shown to the person; it never goes through by itself.
- **Work that spreads across modules is one change.** When a module, while
  carrying out a request, sends further requests to other modules (building a
  train moves dozens of cars), each is checked on its own and counts as coming
  from the person or program that made the original request. A module carrying
  out a request is never a requester in its own right, so it can never do more
  than whoever asked. These requests are saved and answered together with the
  original: all, or none. The one way that can fail is a save that stops partway
  and can be neither finished nor undone, described below; the person is then
  shown exactly which parts were saved.
- **An automation that someone has set up is a requester.** It acts with no
  more than it was given when it was set up, and no more than the person who
  set it up still holds. The module that runs it adds nothing. The office
  shows any automation that has lost a permission it needs, so that one never
  stops working unnoticed.
- **What a module does by itself is part of the program.** Signal logic setting
  a signal, a route being locked, lights following the clock: each is a module
  answering something it has observed, with nobody asking. Switching such a
  module on is a request like any other. It needs every permission the module
  declares that its own actions use, and the install records who made it. After
  that those actions do not hang on that person's permissions, so signals do not
  stop being set because a member has left or a role has changed. They are
  limited to what the module declared, they are recorded under the module's name
  like any other change, and they end when the module is switched off. They
  never include moving a train or switching track power on. Anything that does
  either runs as an automation, with someone's permissions behind it. A plugin
  is a module in this as in everything else. A plugin runs for the whole
  install. Once switched on, it is part of the program until someone switches it
  off. The office always lists every module and plugin that is on. The list
  shows who switched on each module or plugin, and every action the module or
  plugin has declared. The actions a module takes by itself are interlocked like
  any other change, so none throws a switch under a train (0004, section 11);
  see [0010](0010-train-safety.md), section 5, for which of them may touch the
  track.
- **An automation's or a script's permissions are kept with the install, not in
  the layout's folder,** beside a fingerprint of what it contained when they
  were given. For a script the fingerprint covers its whole folder, so that
  changing a file it loads counts as changing the script. What the engine runs
  from that folder is exactly what was fingerprinted, because the storage
  service hands the engine the approved files. The engine writes nothing into
  the layout's folder, not even the cache that Python keeps. How that is done is
  for the scripting record. The folder may sit on a share that others can write
  to. A script runs only once someone who may allow it has said that it may, and
  one that has changed outside Dispatch-R, or has arrived in a folder from
  somewhere else, needs that word again. Someone who holds the permission to
  approve scripts can instead set the install to let every script run without
  asking. What a script itself goes on to start is its own affair. An automation
  also waits for approval when it has changed outside Dispatch-R or arrived in a
  folder from somewhere else.
- **A change that touches several files cannot be saved in one stroke,** and no
  network share offers a way to make it so. Before the first file is written, a
  note of the whole change is written in the extras, and it is cleared when the
  last file is done. Whenever a save stops partway, whether the program was cut
  off or a file would not write while it was running, that note is used to
  finish the change or to undo the part already written, before anything else
  happens. First, though, the program looks for a file that the save left
  missing. If the program finds one, it puts the old file back. Then each file
  is compared with what the note expected. If another program has changed one in
  the meantime (someone carried on in JMRI after a crash), the program leaves
  the other program's files as they are. The write guard then trips (0004,
  section 12). The user is shown which changes were not applied. If the change
  can be neither finished nor undone, the user is shown exactly which parts were
  saved and which were not, never a blanket "not saved". A change that such a
  save could not write waits (0004, section 12). Record
  [0007](0007-saving-changes-to-a-layout.md) designs this.
- The IDs of requests already carried out are **kept with the layout**, in
  the extras, and are written only after the change itself is on disk. They
  survive a restart and travel with a check-out, for at least as long as a
  phone's queue may wait.
- **A request's ID counts only together with who sent it and what it said.**
  The record holds the sender and a fingerprint of the request beside the ID.
  The sender here is the person, the token, or the shared computer, not the
  sign-in session, so a phone that had to sign in again is still the same
  sender. A token and a shared computer belong to the install. For each of them,
  the record keeps a fingerprint made for this purpose alone, which is no use
  for signing in, and not the identity of the token or the computer. For a
  shared computer, the record also holds the name that the person at the
  computer gave, marked as not verified (0011, section 5). Nothing about the
  install travels with the folder. A repeat is skipped only if all three match.
  The same ID arriving from someone else, or with different contents, is
  refused, never skipped, so one sender cannot cancel another's change and a
  careless program cannot lose its own.
- **A request that asks for what is already so is answered as done.** The
  checks come in a fixed order. First the request's ID against the record
  above: an exact repeat from the same sender is answered as done even if that
  sender's permissions have since been reduced, which gives away nothing they
  did not know. Then the permission check, then this one, and only then any
  other reason to refuse it, so that a refusal gives a requester nothing they
  were not allowed to see, beyond the bare fact that a request ID is already
  taken. If the server stopped between saving a change and noting its ID, the
  repeat finds the car already on the shelf it asks for, and that is success,
  not a conflict.
- The offline queue is a list of layout changes waiting to go through the same
  permission check. The web page keeps the queue in the browser. If the
  connection drops while a page is open, a person can keep making changes, and
  the page puts them in the queue. To open a page with no connection, the phone
  needs a saved copy of the page. The phone's browser saves such a copy only for
  a page loaded over HTTPS.
- **A queued request waits for the person who made it.** If somebody else signs
  in on the same phone, the page does not send the request. The page shows a
  note that somebody else has unsent changes. The page does not show those
  changes. The page sends the request after the person who made it signs in
  again. The request also names the person who made it
  ([0012](0012-the-public-interface.md), section 2). If a session ends just
  before the page sends the request, the server may find a different sender. In
  that case, the server refuses the request. The rule in this section about a
  name in a request does not cover this one field. The server only compares the
  field with the sender, and still works out the sender from the sign-in.
- **Dispatch-R never drops a queued request silently.** If it is refused, or the
  phone has to sign in again first, it stays on the phone and the person is
  shown it. A browser can still clear a page's storage by itself, and no code of
  ours runs at that moment. If the browser allows it, the page asks the browser
  to keep its storage. The page always shows how many requests are waiting.
- **A phone's queue may wait for 30 days.** The page no longer sends an older
  request by itself. The person sees the old request beside the layout's current
  values, and decides whether to send it. Dispatch-R keeps the ID of each
  request for at least 30 days after the request was carried out. If the page
  sends a request a second time by itself, Dispatch-R recognizes the repeat.

**Live control** acts on the layout now: speed, direction, a horn, track
power, throwing a switch. It passes the same permission check, and in every
other way it is the opposite.

- A live-control request is acted on at once or not at all. Such a request is
  **never queued for later, never retried by the server, never replayed** from a
  phone's queue, and it goes stale within moments. Only a stop may be sent
  again, until the hardware confirms it. A speed of zero counts as a stop.
- **Anything sent to hardware is live control, whatever it also saves.**
  Writing to a decoder is the case in point. The write is live control. Saving
  the new values is a separate layout change, made only after the write is
  confirmed. Some hardware can confirm a write itself. If the hardware cannot,
  a person or a program has to confirm that the write worked. That person or
  program must have permission to confirm decoder writes. Record
  [0008](0008-hardware-connections.md) lists which writes the hardware can
  confirm. Because a decoder write is live control, a queued or repeated request
  can never reprogram whatever locomotive happens to be on the programming track
  later.
- An emergency stop goes ahead of every other request, and ends the leases that
  programs hold (0004, section 11).

## 2. Events tell everyone what happened

- After a change, the layout publishes events. Screens, integrations (MQTT,
  Home Assistant, [AT Protocol](https://atproto.com/)) and automations all
  listen to the same stream.
- **A listener receives only what its requester may see.** The same permission
  rules that answer questions decide which events reach whom, so a guest's
  throttle does not receive every change to the inventory.
- Events are numbered, and each run of the program has its own marker. A
  listener is not sent everything, so each event it is sent also names the
  last earlier event that this listener was allowed to see. An event held back
  then never looks like one that was lost. A screen that finds a real gap, or
  a new marker, asks for a fresh copy of what it is showing. A web page on a
  phone that slept, or a server that restarted, is caught up cleanly.
- **An event only announces a change.** The record is the layout's files.
  Dispatch-R does not rebuild its state by replaying events, because JMRI can
  change the files at any time. After such a change, Dispatch-R has to read the
  files again.

## 3. One task holds the layout

- Inside the server, one task owns the layout's data and takes requests and
  observations one after another, in order. No two changes to the layout's
  data ever run at once, so that data needs no lock and behavior is repeatable
  in tests.
- **The safety state of live control belongs to the server shell, outside that
  task.** Leases, the count of emergency stops so far, and the written list of
  what is being driven (section 4) are the shell's. Every movement command
  carries the stop count it was checked under, and a connection refuses one
  whose count is lower than the shell's. A command checked before a stop is
  never sent after the stop, whichever task the command came from. If someone
  stops one train, the connection refuses any speed for that train that was
  checked before that stop. The list is written by the shell before a command is
  handed to a connection, so that disk write never happens in the layout's task.
  The line also hands route locks to another task to be written. The route is
  not given until the write is done. See [0010](0010-train-safety.md) for the
  detail.
- **Nothing slow happens in that task.** Saving files and talking to hardware
  are handed to other tasks. Even at the size of the largest layouts
  (ARCH-8), with about 1,300 trains reporting where they are (HW-17), changes
  come far slower than one task can take them, so one orderly line is fast
  enough. The tests that load a layout of that size check it.
- Reading never waits on writing. Screens read from a finished copy of the
  layout and never touch the one being worked on.
- **For a layout change, disk comes first.** The task works out the change,
  hands it to be saved, and only when the save has succeeded does the finished
  copy that screens read change and the event go out. If the save fails, it is
  finished or undone as section 1 describes, the layout in memory is brought
  back in line with what is on disk, and each request is told what became of it.
  For a change that was requested, memory never shows anyone something the disk
  does not have. If a change waits for the home program's files, the change is
  already on disk in the files that only Dispatch-R uses.
- The logic that decides things has no clock and makes no random numbers of its
  own. The time and any new ID are handed in from outside, so the same code runs
  in the server, in the browser, and in tests. Time limits in seconds or minutes
  are measured with a clock that only runs forward. If someone corrects the
  computer's time, a limit of ten seconds still lasts ten seconds. The one
  exception is the limit after a crash, which has to outlast a restart of the
  computer (section 4).

## 4. Types of state

| | Contents | Location | Survives a restart? |
|---|---|---|---|
| **The layout** | Equipment, places, roster, operations, track, automations, scripts, people as names, history (repairs, sessions), and the IDs of requests already carried out | The layout's folder: JMRI's files, plus Dispatch-R's extras subfolder | Yes |
| **The install** | Everyone's sign-ins; sessions, paired devices, invites, the one-time setup code, the one-time code for a forgotten password, API tokens, the permissions given to each automation and script, which modules are switched on and who switched each on, which hardware connections this computer uses, keys for Home Assistant, MQTT, AT Protocol, and any mail server, which entry points are open, what starts with the program, where the layout's folder is, and what waits to be written to that folder (0007, section 7) | A data folder belonging to this computer, container, or USB stick. The folder on a stick moves with the stick from one computer to the next. The data folder is never inside the layout's folder or on a network share that other computers can read | Yes |
| **The live layout** | Speeds, directions, track power, occupancy, which devices are connected, route locks | Memory. Dispatch-R also saves a few of these facts in files. The list under this table names them | Only the facts that Dispatch-R saves in files |

- The layout's folder can be copied, checked out to a show laptop, or handed
  to JMRI, and none of Dispatch-R's secrets travel with it. The connection
  settings that JMRI saves can hold a password, such as one for an MQTT broker;
  those are JMRI's, they stay where JMRI put them, and what a check-out does
  with them is in 0007, section 9.
- A person's name on a car or a crew list is layout data. That person's password
  or paired phone is install data. A person's sign-in is linked to the person it
  is for by that person's ID in the layout, which is also what the record of
  requests holds as the sender, so the two still match after a check-out. A
  shared computer's sign-in is for no person, and has no such link (0011,
  section 5). A person's sign-in can exist before that link does, as it must on
  a folder that nobody has set up in Dispatch-R yet. Until the link is made, the
  sign-in can make no layout change. The one exception is the request that makes
  the link (0011, section 6). If Dispatch-R cannot write in a folder that is
  already set up, the link waits like any other change (0007, section 7), and
  the sign-in can make changes. Sign-ins are install data: a show laptop starts
  with the layout and none of the home sign-ins.
- **Each computer has its own choice of hardware connections, which is never
  part of the layout.** The address of a network bridge or the name of a serial
  port differs from one computer to the next, so a layout arriving on a show
  laptop asks which connections to use there and never assumes the home ones.
  Dispatch-R keeps its own choice of connections with the install. JMRI keeps
  its connection settings inside the folder too. Some are shared, and some are
  in a subfolder for each computer. What Dispatch-R reads from those and what it
  writes to them is in 0007, section 9.
- **The install keeps a copy of the layout's records.** If the server starts
  while the layout's folder cannot be reached, the server uses that copy (0007,
  section 7). The files in the layout's folder are still the layout, and the
  copy never replaces them.
- Live state is rebuilt by asking the hardware after a restart. Dispatch-R
  never restores a speed or turns track power back on from memory of what it
  was doing before.
- **One scrap of live state is written down: which locomotives Dispatch-R last
  commanded and has not since brought to a stop.** The list is kept in the
  install's data folder. A locomotive is added, and the list is on disk, before
  the first command that gives it a speed is sent. The list records the DCC
  address that each command was sent to. Someone may change the locomotive's
  address while the locomotive runs (0010, section 2). The locomotive comes off
  the list when it is next seen at zero, however it came to stop, or when
  Dispatch-R can see that a handheld throttle has taken it over, since it is
  then no longer Dispatch-R's to stop. A train from before a crash also comes
  off when someone closes the message about it (below). While the locomotive
  runs, a change of speed does not touch the list. Switching track power on
  through Dispatch-R counts as driving too, because a command station can start
  trains again when it powers up: a mark that Dispatch-R switched power on goes
  on the list before that command is sent. It comes off once Dispatch-R has seen
  what that power-up set moving. Each train that started goes on the list in its
  own right. The mark itself is cleared, so that power switched on for a session
  in which Dispatch-R drives nothing leaves the list empty. The list goes by
  what a locomotive was last told, whoever holds a lease on it. A container can
  restart the program within seconds of a crash. If the list is not empty when
  the program comes back, and the time limit below has not passed, the program
  makes an emergency stop before doing anything else. The emergency stop covers
  every train on the layout, even a train that is not on the list (0004, section
  11). With an empty list it does nothing. Without the list, a crash would leave
  a train running with nobody holding it and a fresh server with no record of
  it. This only helps if the program comes back. It does not replace a stop that
  works without Dispatch-R (a button on the command station, a handheld
  throttle, the power switch), which every layout should have within reach. The
  stopping is done as each hardware connection comes up, before that connection
  accepts any request. A mark that an emergency stop is standing is kept beside
  the list. The mark does not count as a train being driven, and it keeps
  programs from driving after a restart until someone clears the stop. If a
  program loses its train, Dispatch-R stops that train and the trains that could
  reach it ([0010](0010-train-safety.md), section 3). A mark for that stop is
  kept beside the list too. The trains that programs have to wait for, because a
  person stopped them, are kept there too and do not count as being driven
  ([0010](0010-train-safety.md), section 3).
- **If Dispatch-R cannot read one of these notes after a restart, it assumes
  that it was driving trains and that an emergency stop is standing.** The notes
  are the list of trains being driven, the marks for stops, and the list of
  trains that programs have to wait for. Dispatch-R writes every note when it is
  set up. If a note is missing later, Dispatch-R treats it as a note that it
  cannot read. After Dispatch-R has made the emergency stop, or after someone
  closes the message below, it writes the notes again. If it could not read
  which trains programs have to wait for, programs have to wait for every
  locomotive. Someone can then give back one locomotive, or give them all back
  in one step. If Dispatch-R cannot write the mark for a stop, every screen
  warns that a restart would clear the stop.
- **The emergency stop after a crash has a time limit of five minutes.** After
  five minutes, people have usually dealt with the trains. A stop would then
  surprise whoever is driving.
  - **The time of the crash.** While Dispatch-R drives a train, it saves the
    time beside that train on the list every five seconds. The mark for track
    power has a time beside it too. After a crash, that time stays as it is
    until someone drives the train again. If Dispatch-R cannot save the time,
    every screen warns that a restart may not stop the trains.
  - **What the limit covers.** It starts at the newest time that was on the list
    when Dispatch-R started again. Driving a train after that does not move it.
    If a connection comes up after the limit, it does not get that stop. The
    limit also covers a stop that Dispatch-R made because it was shutting down,
    or because the computer was going to sleep. It covers no other stop. If
    someone had already made an emergency stop, a connection that missed it
    still gets it, however late it is back (HW-17).
  - **After the limit,** a message on every screen names the trains that got no
    stop. The emergency stop is beside their names. If the mark for track power
    is on the list, the message shows that trains may have started. If the list
    cannot be read, the message shows that the names are lost. The message
    stays, also through a restart, until someone who may clear an emergency stop
    closes it. If nobody has driven those trains since the crash, closing the
    message takes them off the list.
  - **Programs wait.** After a crash, programs get no locomotive and cannot
    switch track power on until each connection that had a train on the list has
    the stop. If the limit passes first, programs wait until someone closes the
    message. Clearing the emergency stop does not end that wait.
  - **If Dispatch-R cannot tell how long ago the crash was,** it counts the five
    minutes from its own start, with the clock that only runs forward (section
    3). A [Raspberry Pi](https://www.raspberrypi.com/) without a clock battery
    can start with an old time.
  - **On a USB stick,** the limit is 60 seconds if the stick has moved to a
    different computer. The copy saves the ID that the operating system gives
    the computer. The stick has moved only if that ID can be read and is a
    different one. The copy saves a new ID only when no train from before the
    crash is left on the list. If the stick has moved and Dispatch-R cannot tell
    how long ago the crash was, it makes no stop and shows the message.
  - **Waking from sleep** counts as a start after a crash if a train is still on
    the list. Every lease then ends. A lease that ends this way makes no stop of
    its own. A connection that was lost during the sleep makes none either.
- **A second scrap is written down: the route locks in force,** in the install's
  data folder, so that a restart never releases a route a train has been given.
  A lock is on disk before its route is given. See [0010](0010-train-safety.md),
  section 6, for what a lock holds.
- **A third scrap is written down: which train was last on which track,** in the
  install's data folder. Detectors show that a block is occupied, but most
  cannot tell which train is there. After a restart the trains come back marked
  "last known", and the list never decides that track is clear
  ([0009](0009-track-model.md), section 5). If the home program keeps the names
  of trains in the layout's folder, as JMRI does, Dispatch-R also saves them
  there when it closes or hands the layout over.
- **For dispatching, Dispatch-R also writes down the holder of each area, the
  signals that someone holds at stop, and the list of trains that run
  themselves.** Those scraps are in the install's data folder too
  ([0013](0013-track-diagrams-and-signals.md), section 3, and
  [0014](0014-dispatching.md)).
- A history entry is saved as part of the change it records, whether that change
  was requested or observed. Nothing that listens to events writes an entry
  afterwards. Live control is not history. A train's run may be summed up in one
  entry but is never logged notch by notch. What JMRI changed while Dispatch-R
  was not running is entered when Dispatch-R catches up, as an observed change
  with no exact time. History only grows, and the record of request IDs is long
  and trimmed only by age, so both are kept in pieces by period, and adding to
  them never rewrites a large file. An observed entry that cannot be written
  because the folder is read-only is kept in the install's data folder, which
  can always be written, and moved into the layout when the folder can be. The
  office shows what is waiting. The details are in 0007, section 7.

## 5. The model in outline

### Identity: one ID, one format, everywhere

- **Every thing Dispatch-R keeps a record of has a permanent ID of its own:**
  each locomotive, car, place, box, storage container, person, train, route,
  piece of track, each entry in a thing's history (a bad order, a repair),
  and the layout itself.
- **Each thing has exactly one ID.** The same ID is used in the extras, in the
  public interface, in a web address, in Home Assistant (with the layout's ID in
  front of it there), and as the key of a record published through AT Protocol.
  (A thing that belongs to another layout is addressed by a pair of IDs wherever
  the layout it is visiting uses it, as described below, and that layout
  publishes no AT Protocol record for it.) Nothing is ever given a second key
  for a second purpose.
- **The format is AT Protocol's TID.** AT Protocol uses TIDs for record
  keys that are generated. A TID is 13 characters made from the time and a
  little randomness. Its characters are lowercase letters and the digits 2 to
  7, and the first comes from a shorter list (2 to 7 and a to j). This format
  is chosen because TIDs are lowercase and short, and so are also safe in a web
  address, an MQTT topic, a Home Assistant identifier, and a file name on a
  disk that ignores capitals. Every AT Protocol record has a key, and the type
  of the record sets the format of that key. Dispatch-R's record types for cars,
  locomotives, and other things all use a TID. The profile record of a layout
  is keyed by the layout's ID, and every published record carries that ID too.
  Before it writes a record, Dispatch-R checks whether a record is already
  there. If one is there and does not belong to the same layout, nothing is
  written and the person is told. That check is what keeps two layouts published
  by one person from writing over each other.
- **In Home Assistant, the hidden unique ID** that Home Assistant keeps for
  each entity is the layout's ID and the thing's ID together, joined by a
  hyphen, since one Home Assistant may be fed by more than one layout. The
  entity ID a person sees there is the name Home Assistant gives the thing. That
  name can be taken over from an entity that already exists, and the user can
  change it. A name is not a second key.
- Any device can make one with no coordination, including a phone that is
  offline. A clash between two devices of the same layout is so unlikely it
  can be ignored in practice, and one that did happen would be caught: a
  request to create something whose ID already belongs to something else is
  refused. The server checks the form of every ID a sender supplies, and
  trusts nothing an ID appears to say about when it was made.
- An ID is unique within its layout. Together with the ID of the layout, it
  is unique in the world. An ID that arrives from someone else's layout is
  never trusted to be unique by itself; it is always read together with the
  layout it came from.
- **A thing that belongs to another layout keeps that pair as its address:**
  the other layout's ID and its own. A member's locomotive checked in to a
  club's layout for the day, a visiting car that gets a bad-order slip, a
  car forwarded on from a friend's layout: none of them is given a new local
  ID, which would be a second key for one physical thing. What a visiting
  thing is given when it comes from no Dispatch-R layout at all, as a
  member's locomotive kept in JMRI or on paper does, is for the show record.
  A web address, an MQTT topic, and Home Assistant's hidden ID each hold only
  one key. To make that key for a visiting thing, Dispatch-R joins two IDs with
  a hyphen. The ID of the thing's home layout comes first, and the ID of the
  thing comes second. Every hidden ID in Home Assistant has this form. A layout
  never publishes an AT Protocol record for a visiting thing. Only the person
  who owns the thing can publish that record from their own layout.
- One consequence to know: this type of ID shows when a thing was first
  recorded. Publishing the record publicly shows everyone that date too.
- **The code on a label is something else.** The short code on a label ("0042")
  is a unique code that the user gives an item or a set. The code is kept in
  that item's or set's record. People read and type the code, and search by it.
  The permanent ID works behind the scenes and is never something a person has
  to see. Record [0003](0003-label-codes-layouts-and-licenses.md) has the rules
  for giving out label codes and for the text on a label. (How JMRI treats the
  convention of putting a code after the road number: when it prints a road
  number, it drops everything after the first hyphen if the piece that follows
  is a whole number or begins with a left parenthesis. A road number with a
  hyphen of its own is cut at that hyphen if a number follows it, and printed
  whole, code included, if anything else does.) How a code is carried in JMRI's
  fields is a setting of the layout, not built in.
- **The permanent ID is not JMRI's identifier either.** JMRI names a car by its
  road and number, which change when a car is renumbered. Dispatch-R keeps, in
  its extras, which of its IDs goes with which JMRI entry, and matches them up
  again each time it loads.
- **An entry deleted in JMRI and made again under the same road and number
  looks like the same thing,** and keeps its ID and history. Dispatch-R
  has nothing to tell the two apart by.
- **The inventory record ([0005](0005-inventory.md)) decides what becomes of
  an ID whose JMRI entry has simply gone,** and of its history and Home
  Assistant entity.
- **Something new in JMRI simply gets an ID.** A car, a locomotive, a location,
  a track, a train, or a route can appear in JMRI's files. If no ID has gone
  missing in the same load, it is new, and it is given an ID with no fuss. If
  the folder cannot be written at that moment, Dispatch-R keeps the new ID in
  the install's data folder. Until Dispatch-R has written the ID to the layout's
  folder, the new thing is sent to no integration. If two installs each gave the
  thing an ID in that time, Dispatch-R keeps the ID that is written to the
  layout's folder first. The other install then uses that ID in its waiting
  changes.
- **A match that fails is never patched up silently.** If an ID has lost its
  JMRI entry and an unfamiliar entry has appeared in the same load (a
  renumbering, a relabel, or a thing deleted and added again), Dispatch-R does
  not guess, because quietly making a new ID would leave Home Assistant, and
  anything already published, pointing at an ID that no longer stands for
  anything. It lists the pair and the user decides. If a rule settles the match,
  Dispatch-R links the ID to the new entry without asking the user. If a layout
  carries its label codes in the road number, a car relabeled in JMRI comes back
  with a different label code and everything else the same. Under such a scheme,
  road numbers often repeat, so the rule pairs entries one for one: it settles a
  relabel when one entry has gone missing and one has appeared that agree on
  road, type, and base number. If several entries fit at once, Dispatch-R
  compares the item number and the other things JMRI holds for a car (its color,
  length, owner, date built, and the like). Only when two entries are alike in
  everything JMRI records is the user asked (INV-18). The inventory record sets
  the rules out.
- A check-out is a deliberate, marked copy that shares the layout's ID. Any
  other copy of a folder, such as one made to try something out, must not be
  mistaken for the original by a phone's queue or a check-in; how the two are
  told apart is in 0007, section 8. Until a copy has been told apart from
  the original, it sends nothing to Home Assistant, MQTT, or AT Protocol,
  where it would overwrite the original's entries under the same IDs. A copy
  that is kept as a layout of its own gets a new ID for the layout and for
  every thing in it before it serves or publishes anything, because a record
  published by the same person under the same key would replace the
  original's.
- IDs live in the extras, so a folder gets them the first time Dispatch-R is
  allowed to write to it. From then on they are read and served whenever the
  folder is open, including while it is read-only for a time (checked out, or
  after a failed save), and nothing else is used to address a thing that has
  one.
- **The extras are never read-only while the rest of a folder is being
  written.** A folder Dispatch-R has never written, as with the first
  read-only inventory screen, has no IDs yet. Things in the folder are shown by
  JMRI's identifiers. Dispatch-R offers no interface there for other programs to
  build on.

### What the model contains

- **Equipment.** One record per physical thing. A locomotive has an equipment
  side (road, number, type, where it is, what is wrong with it) and a DCC side
  (address, decoder, function names, settings). A car with a decoder, such as a
  lit caboose, has a DCC side too. The equipment module owns the thing and its
  ID, and the roster module attaches the DCC side to that same ID. Recording a
  new locomotive is one change across both, saved together as section 1
  describes.
- **Places.** One tree of any depth: a room, a shelf, a drawer, a tote, a
  tub, a box; or a yard and its tracks. A box is a place like any
  other ([0003](0003-label-codes-layouts-and-licenses.md)). JMRI has two levels
  (location, track). Deeper levels are kept in the extras. An item need not
  have a place or a label code. One that has just been acquired can be recorded
  as it is, and waits in intake, the shop stage for things received and not yet
  categorized, until someone places it.
- **Shop state.** A bad order with its reason and history, and a work stage.
  Shop state is a separate fact from the place.
- **People.** Owners of equipment, club members, crew. Names only; no
  credentials.
- **The layout's devices.** Switches, signals, lights, and sensors, each with
  its addresses on a named system and a record of its own (UI-36). One
  "accessory" idea covers what JMRI keeps as separate turnout and light
  tables. The layout can be split into dispatchers' areas, and each switch and
  signal belongs to one area at a time (UI-27).
- **The track.** How track is joined together, the blocks it is divided into,
  and what occupies them.
- **Operations.** Industries, routes, trains, schedules, and timetables. They
  are built on places and equipment. Every train has a type, such as passenger,
  freight, local, or mixed (UI-34), and a scheduled train has the days of the
  week it runs (AUTO-7). If JMRI has fields for the type and the days,
  Dispatch-R saves them there. If not, Dispatch-R saves them in the extras. A
  track warrant (UI-31) is the dispatcher's paperwork, kept with the layout; it
  is a different thing from JMRI's warrants for running a train automatically,
  which belong to automation. Its track is held from the moment the line takes
  it, and issuing or releasing one is never queued, held, or carried out late
  (sections 1 and 8; 0004, section 12). See [0010](0010-train-safety.md) for the
  rules it follows on the track.
- **Model time.** The fast clock.

Each of these parts of the model is a module of its own, which other modules
build on (section 6). None of them is in the core.

### Layers that stand on their own

Each layer works without the layers after it, and they refer to each other only
by ID.

1. **The collection** (equipment, places, shop state). Needs no layout at all.
   This layer is the inventory.
2. **The layout's devices** (accessories, signals, sensors). Needs no track
   diagram. If layer 3 exists, a signal can point to the track it protects.
3. **The track** (how it joins up, blocks, occupancy).

Operations sits on layer 1 and may point into layer 3. **A spot where cars are
set out and a length of physical track are different things, linked by
reference.** JMRI does not tie an Operations track to a block, so Dispatch-R
must load a folder where no link exists and must never require one.
[0009](0009-track-model.md) designs the track.

### Working with JMRI

- **The guiding rule is to look at how JMRI will read what Dispatch-R writes,
  then write it the way that makes the most sense to JMRI.** The JMRI folder is
  not just a format to satisfy. JMRI is a program that will act on it.
- **Conventions are fair game.** Carrying a label code after the road
  number, for example, works because of how JMRI treats what follows a hyphen
  when it prints. Dispatch-R may use a convention like that wherever it helps
  JMRI make sense of the data, and each one is a setting of the layout, so that
  it travels with the folder, and anyone who may change the layout's settings
  can see it.
- **Silently changing what a person typed is not.** JMRI pairs a locomotive's
  equipment entry with its roster entry by guesswork, taking the first match:
  road and number, then number alone, then the number against the DCC address,
  then the number against the roster entry's ID. On real
  folders that guess often fails or picks the wrong entry. Dispatch-R keeps
  its own explicit link in the extras. Dispatch-R writes every new entry so that
  JMRI guesses the right pair. An older entry may need a new road name or number
  before JMRI can pair it. Dispatch-R offers that change and explains what JMRI
  will do with the new name or number. Dispatch-R never makes that change by
  itself.

## 6. Crates and modules

### Everything is a crate

Every piece is a crate, the unit Rust provides for this: a self-contained
package with its own version and a declared list of the crates it depends on.
The build refuses a circle of ordinary dependencies, so the pieces always form
layers. Any crate can be published and used by itself, once the crates it
lists are published too. Dispatch-R is built entirely this way, so keeping it
modular means drawing the crate lines well.

```
 stand-alone crates      protocols, file formats, algorithms. Nothing in them
        ^                is about Dispatch-R, and they work in any Rust program.
        |
 the core                tiny: IDs, the shapes of requests, events, and
        ^                requesters, the framework for permission rules, the
        |                contract a module fulfills, text lookup. No trains,
        |                cars, or track in it.
        |
 modules                 each with a declared list of the modules it builds on
   shared-model modules    equipment and places · roster · layout devices ·
        ^                  track · operations · clock · people
        |
   storage modules         JMRI · ...
   feature modules         inventory · decoder programming · dispatching ·
   connection modules      automation · DCC-EX · LocoNet · simulator · ...
   integration modules     MQTT · Home Assistant · assistant interface ·
        ^                  photo library · AT Protocol · Node-RED
        |
 the program             a list of modules, plus the two shells that run them:
                         the server shell and the web shell
```

Arrows point at what a crate may depend on.

### The core is tiny

The core holds only what every module needs: the ID scheme, the shapes of
requests, events, and requesters, the framework that permission rules plug into,
the contract a module fulfills, and text lookup. The core does no I/O and builds
for the browser. **Trains, cars, and track are left to the modules.** (The
server shell depends on the module that defines hardware abilities, for the sake
of stopping, and on the people module, because a sign-in is linked to a person.
Every build carries both, an inventory-only build included.) If something is
needed by several modules but not by every one, it does not go in the core; it
becomes a module that those modules list as a dependency.

Crates that are specific to Dispatch-R carry the prefix `dispatchrr-`, so
they cannot be confused with anyone else's. The existing `dispatchrr-core`
crate becomes this tiny core. The DCC address type it holds moves out to the
[NMRA](https://www.nmra.org/) basics crate when that crate exists.

Around the core sit the server shell and the web shell, which run the modules.
Like the core, the shells leave trains, cars, and track to the modules.

- **the server shell:** the storage service, the permission check, the event
  stream, sign-in, tokens, and the web server with its entry points. The storage
  service reads and writes the layout's files and keeps the extras. The layout's
  storage module works out what the home program's files should hold
  ([0007](0007-saving-changes-to-a-layout.md)). The server shell also holds the
  safety spine: emergency stop and leases (0004, section 11). For that it needs
  two things from every connection, and the module that defines the hardware
  abilities (0004, section 10), which the server shell lists as a dependency,
  requires them: a way to bring every train on that command station to zero,
  whoever is driving it, leaving track power as it was wherever the command
  station offers a way to; and a way to stop one thing it has been handed.
  If someone presses the emergency stop button, Dispatch-R stops every train.
  Section 11 of [0004](0004-architecture-outline-continued.md) lists the other
  reasons for stopping every train. When Dispatch-R stops every train, the
  connection also throws away the movement commands that are still waiting to be
  sent. If one person's controller drops off, Dispatch-R can stop just that
  person's train. Some command stations can stop every train only with a message
  that also changes track power. See [0008](0008-hardware-connections.md) for
  what each connection sends. What the shell holds for each train is a handle it
  never looks inside. The shell can stop the train behind each handle. If a
  program loses its train, the shell stops that train and every train that could
  reach it. The track module sends the shell the handle of each of those trains
  ([0010](0010-train-safety.md), section 3);
- **the web shell:** navigation by job, the office, the look switch, language,
  and the emergency stop control, which every screen that can move a train
  places, and, as a compact key beside the power switch while track power is
  on or its state is unknown, every other screen that can switch track power
  on.

### Modules build on one another

- **A shared-model module** holds one part of the model in section 5, and the
  requests that change that part. Equipment and places is one; operations is
  another. These are the "helper" pieces: not core, but used by several others.
  Operations lists equipment as a dependency. Dispatching lists track and
  operations.
- **A storage module** turns one home program's files into records and changes
  into files ([0006](0006-reading-and-saving-a-layout.md)). A server runs one
  storage module, and the storage module that its layout uses cannot be switched
  off.
- **A feature module** is something a person does: inventory, programming a
  decoder, dispatching. **A connection module** reaches hardware. **An
  integration module** connects to something outside.
- **A module has up to three parts, each a crate of its own:**
  - a *shared* part: its types, requests, events, and permission rules. No I/O
    and no UI framework, so it builds for the server and the browser;
  - a *server* part: carrying out its requests, saving its data, and any work
    with hardware or the network;
  - a *screens* part: what it shows in the browser.

  The shared part carries the module's name, and the other two add to it:
  `dispatchrr-equipment`, `dispatchrr-equipment-server`,
  `dispatchrr-equipment-screens`. Separate crates give each part the same
  shape in every build and check. If the parts were optional features of
  one crate, Cargo would merge the features that the crates in one build
  ask for. A workspace-wide check would then run with all the parts
  switched on together, and the combination that the browser uses would be easy
  to leave unchecked. The browser never builds a server part, and the server
  never builds a screens part. A module that is only a library for others may
  have just the shared part.

Rules for dependencies, fixed now:

- **Every dependency is declared, and none runs in a circle.** If two modules
  would each need the other, what they have in common becomes a third module
  that both list.
- **A module depends on another module's shared part,** and its screens may
  reuse another's screens. **Nothing depends on another module's server
  part.** When one module needs another to act, it sends a request, so the
  action is checked and recorded like any other.
- **A server part builds against a small contract crate for the server side,**
  which lists what the server shell offers a module: the storage service, the
  request it is carrying out, the means to do slow work. A screens part builds
  against one for the web side. The shells fulfill those contracts. Neither
  contract crate is the core, which stays free of I/O. The module-contract
  record names and designs them.
- **The core stays tiny.** Adding to it needs a reason that holds for every
  module.

What a module declares to the shells:

- the requests it handles and the questions it answers, each with a name, the
  shape of its data, a sentence saying what it does, and the permission it
  needs (section 7);
- the events it publishes;
- the records it saves;
- its screens and where they sit in the navigation, and its settings page and
  on/off switch;
- whether it starts with the program.

Rules for saving a module's data and for what the module may touch:

- **Only the storage service opens the home program's files and the extras.**
  Only the storage module is given the contents of the home program's files.
  Every other module defines its records, and is given only its own. Its data is
  saved in the home program's files if they have a place for the data, and
  otherwise in the module's part of the extras.
- A module may read files that are its own business and live outside the
  layout's folder: the decoder definitions (the set shipped with the program
  and any newer set fetched or imported), a plugin. Only the module that owns
  the files may read them. Automations and scripts are part of the layout, so
  they live in the folder and are read through the storage service like
  everything else there, which is also where their fingerprints are taken.
- **Only a connection module talks to hardware,** and only to carry out what
  the permission check has passed.
- These lines are held by the build wherever it can check them, for
  example, by forbidding file-system calls in crates that have no business
  making them.
- Every integration module starts switched off. Anything that would put entries
  into someone's to-do list, calendar, or notifications also starts switched
  off.
- A switched-off module handles no requests and shows no screens. Its data
  stays in the folder untouched. Switching a module off also switches off the
  modules that list it as a dependency. Before that happens, the office shows a
  warning.
- **Switching a module off that is driving trains makes an emergency stop
  first.** Every lease held by an automation the module runs, or by one that
  goes off with it, is ended, and every train on the layout is stopped (0004,
  section 11) while the connections that reach them are still on. The office
  shows a warning before the trains stop. Switching a connection module off
  while Dispatch-R is driving any train is disconnecting it (HW-14). Dispatch-R
  asks first. The stop is sent through every connection, that one included,
  before the connection goes.

### The program is a list of modules

- The top-level crate is little more than a list: these modules, in the two
  shells. A different list is a different program: everything, inventory only,
  a club's show build.
- One list drives both the server program and the web page, which are built
  from it. How one list does that is for the module-contract record.
  Until that record exists, the program simply names its modules twice, once
  for each of the two.
- Anyone can write a module as a crate of their own, publish it, and build a
  Dispatch-R that includes it.
- **Anything specific to one manufacturer lives in crates of its own:** its
  protocol crate and connection module. The rule covers
  [Digitrax](https://www.digitrax.com/)'s LocoNet, and would cover
  [NCE](https://www.ncedcc.com/) or anyone else. Nothing depends on them
  except their one line in the program's list. If a manufacturer ever
  objected, taking that line out removes it, and everything else
  builds and runs as before.
- The build proves that regularly: a program with each manufacturer's modules
  left out is built and tested as part of the automatic checks.

### A plugin is a module delivered another way

- A **module** is built in. Ours all are: they ship in one download, work
  offline, and are tested together.
- A **plugin** is a module that is loaded while Dispatch-R runs, so that
  someone can add a piece without building their own Dispatch-R. It fulfills
  the same contract: it declares requests, questions, and events, it acts only
  through requests, and it can be switched off.
- The first plugins run in a sandbox. A plugin in a sandbox can be built from
  the same shared crates, but it shares no memory with the program. It speaks
  the contract through the public interface instead. How much of the contract a
  sandbox can offer, screens above all, is for the plugin record.
- If risky actions are allowed over the internet, a plugin can also be installed
  or changed through the internet entry point (0004, section 9).
- A module and a plugin are the same idea under the same contract, arriving two
  ways. Plugins are an opt-in that someone who holds the permission to install
  plugins switches on.

**The exact contract is not designed here.** The contract gets a record of its
own once inventory and the first connection to real hardware both exist, and is
drawn from those two. Until then, the rules above are the contract. Only these
modules can be started before the contract is written:

- inventory, and the shared modules that inventory needs
- the storage module for JMRI
- the people module that sign-in needs
- the Friendly look and the Realistic look
- the modules for the first train: the roster, a throttle with track power, the
  simulator, and the first connection to real hardware

### The stand-alone crates

- **Before one is written, someone looks for it.** If a published crate
  already does most of what is wanted, Dispatch-R depends on that crate and
  does not write a rival. What it lacks goes in a small helper crate of ours
  that sits on top of it, or is offered back to its authors. A crate is
  adopted only if its license is one the project allows, it is looked after,
  and it does not drag `unsafe` into our own code. Given a choice of two crates,
  Dispatch-R uses the safer one. Whoever chooses records what was found and why
  it was or was not used, in the README of the crate that needed it.
- A stand-alone crate has a plain name with no prefix, checked to be free
  before it is used, its own README, examples, and version, and never depends
  on a `dispatchrr-` crate. Types that belong to a
  standard live with the standard: a DCC address belongs in the NMRA basics
  crate.
- Protocol crates do no I/O. They turn bytes into messages and messages into
  bytes; the server supplies the socket or serial port. With no I/O of their
  own, protocol crates stay usable in any Rust program and testable from
  captured messages.
- **A stand-alone crate is pulled in only where it is needed.** The crate that
  reads JMRI's files is used by the storage module for JMRI and by nothing else.
  Each crate that speaks a command station's or a throttle's protocol
  ([DCC-EX](https://dcc-ex.com/), LocoNet,
  [WiThrottle](https://withrottle.com/)) is used by its own connection or
  adapter module and never reaches the browser. The NMRA basics crate is
  different: it holds plain types such as an address, does no system-specific
  encoding, and is used on both sides.

## 7. The public interface

- **One interface covers everything a person can do:** setting Dispatch-R up,
  running it, and running a train. Our own screens use the same interface for
  every action.
- **The interface is produced from what the modules declare.** Each request
  and each question comes with its name, the shape of its data, a description,
  and the permission it needs. From those descriptions come the interface
  itself, its documentation, and the assistant interface
  ([MCP](https://modelcontextprotocol.io/)). Nothing has to be added a second
  time for an assistant to reach it, so the assistant interface can never lag
  behind the screens.
- **The same reach is there for Home Assistant,
  [Node-RED](https://nodered.org/), and scripts.** A Home Assistant automation
  can manage trains, timetables, schedules, and dispatching through the
  interface. The devices and controls Home Assistant shows are chosen by hand
  on top of that.
- Reach is not permission. What a program may do is set by its token
  (0004, section 9), and the safety rules in 0004, section 11 apply to it as to
  everyone.
- The interface is JSON over ordinary HTTP, with a WebSocket for the event
  stream. JSON because Node-RED, Python, and Home Assistant all speak it and a
  person can read it when something goes wrong. See
  [0012](0012-the-public-interface.md) for the design.
- Its types are written once in Rust and shared with the web page, so the two
  cannot drift apart.
- **The web page does not use the server-call shortcuts built into its
  framework.** Those would be a private back channel, would tie the server
  to one UI framework, and would make a later change of framework expensive.
- From the first release that runs a train, the interface is offered to other
  programs with API tokens and a version number. Before that, only the web
  page that comes with Dispatch-R uses it. The interface is marked
  experimental until the module-contract record is written.

## 8. The screens

- The web page is a Rust program compiled to
  [WebAssembly](https://webassembly.org/) and served, with everything it
  needs, from the Dispatch-R computer itself. Nothing is fetched from the
  internet.
- **The Realistic and Friendly looks show the same information, offer the same
  functions, and allow the same changes.** A look never has abilities the other
  lacks. Beyond presentation, how a change is made may differ where that fits
  the look's purpose. The Friendly look works like a model railroad's panel,
  where pressing a button makes it happen. The Realistic look works like a real
  railroad, where things are set up and then sent (UI-2). In both looks, a
  change acts at once when it comes from a throttle's controls, sets a signal to
  stop, turns track power off, or has no effect other than stopping a train.
- A Realistic screen can hold changes that are set up but not yet sent. They
  belong to the person who set them up, are kept on that person's device, never
  in the layout's folder, and are sent as ordinary requests, checked like any
  other. A reload, sign-out, or switch of looks never sends or loses them. When
  a stop discards them, the person is told.
- **A staged change never moves a train that a stop or a failure is holding.** A
  staged change records what the person saw when it was set up, and sending it
  shows a conflict if that has changed or a stop it would undo has been made
  since (section 1). Layout changes staged together go all or none; if a group
  partly fails, the person is shown exactly which parts went through, and a
  signal clears only once its route is lined (HW-18). Live control and track
  warrants are never sent offline or late. See
  [0012](0012-the-public-interface.md), section 4, for how to send layout changes
  as a group. See [0010](0010-train-safety.md), section 4, for the order of the
  changes in a group and how long a group may wait.
- If only some looks have a control, the shared list of views and controls
  (UI-21) may mark the control as optional. An example is the Code button of a
  CTC machine. In a look that leaves the control out, a person must have another
  way to do the same thing.
- The browser draws every view, and the server sends only files and data, so
  each screen is built for one place. An early experiment compared this with a
  server that draws the first view, on a simulated phone with a slow
  connection:

  | First view drawn by | View appears | Answers a tap |
  |---|---|---|
  | The browser | 2.2 seconds | 2.2 seconds |
  | The server | 0.6 seconds | 2.6 seconds |

  TODO: Start to download the page's WebAssembly file together with its script.
  The times in the table depend on that, and the browser now waits for the
  script first.

  TODO: Try the page on a real phone, to check that it is quick enough there.

### Translation, from the first screen

- **No word a person reads is written into the code.** Every piece of text has
  a key, and the words live in plain files that a translator can edit without
  knowing Rust.
- The rule covers everything: screens, printed paperwork, notifications, error
  messages, and the names Dispatch-R gives things in Home Assistant. Printed
  paperwork includes manifests and switch lists.
- A sentence is stored whole, with marked gaps for the parts that vary. Text
  is never glued together from fragments, because word order and plurals
  differ between languages.
- Dates, numbers, and units go through one formatting step.
- Screens do not assume how long a word is.
- **Language and region are two settings.** Language is which words a person
  reads, and belongs to the person or the device: the web page on a guest's
  phone can show their own language. Region is which railroad practice a
  railroad follows, and belongs to each railroad the layout models, so one
  layout can follow more than one region; era is the same.
- **A region is a set of Realistic presentations plus its own terms:** how a
  signal is drawn, what the paperwork looks like, what the dispatcher's desk
  is modeled on, what things are called. An era can change the same things. Only
  North American practice in American English is built at first.
- The automatic checks include a make-believe language, so a piece of text
  that was written into the code by mistake shows up at once.
- [0002](0002-translation.md) sets out the translation tool and how the
  text files are laid out.

## Decisions left to later records

Each of these gets a decision record of its own, written before the work that
depends on it.

| Decision | Needed before |
|---|---|
| **What the sign-in record leaves open.** [0011](0011-sign-in.md) covers sign-in. Record 0011 leaves the length of a session at the internet entry point open. It also leaves open whether scripts and plugins are switched off when someone sets Dispatch-R up again. Until that is decided, they stay on | The internet entry point, for the length of a session. Any work on scripting or plugins, for the other question. Record 0011 is reviewed for security as a whole before Dispatch-R is opened to the internet |
| **The token record.** API tokens, and the permissions given to automations and scripts; tokens that make tokens are part of the security review before Dispatch-R is opened to the internet | The first release that runs a train, which is the first to offer the interface to other programs |
| **The live-control record.** How the public interface carries live control, including a group of switches and signals that is sent together; how an adapter can tell that a broker or the sending program held a command back. See [0012](0012-the-public-interface.md) for questions, events, and all other requests | The first version that sends a command to the hardware |
| **The module-contract record.** The module contract, including how a module declares itself to the two shells and how its requests are described | Section 6 lists the modules that can be started early. Every other module waits for this record. The contract is drawn from inventory and the first connection to real hardware |
| **The operations record.** Routes, trains, and building a train and its paperwork, written from a description of what JMRI does | Any work on building trains |
| **The decoder record.** Reading and writing decoders, and the format of decoder definitions and their conversion from JMRI's | Any work on decoder programming |
| **The plugin record.** Loading plugins, and the limits on a sandboxed plugin's use of the module contract | Any work on plugins |
| **The scripting record.** The script engine, how a script is allowed to run, whether the setting that lets every script run counts as the approval that HW-18 asks for before a script may make a route on track with no detection, how what runs is kept to what was approved, and whether the scripting interface may use the same names and calls as JMRI's | Any work on scripting |
| **The AT Protocol record.** Record types and audiences | Any record is published |
| **The Home Assistant record.** Which types of thing appear there, each with a switch of its own; how an entity is identified, including a visiting thing whose home layout feeds the same Home Assistant; taking over entities that already exist | Any work on Home Assistant |
| **The show record.** Equipment that belongs to someone else: checking it in for the day, how it is addressed and shown while it visits, and how a bad-order slip gets back to its owner | The first build meant for a show |
