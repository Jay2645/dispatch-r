# 0001. Architecture outline

**Status:** Accepted

## What this record is for

It draws the whole of Dispatch-R in outline, so that every later record has a
frame to fill in and no two pieces of work build the same thing two ways. It
decides the shape. It does not decide the detail: the last section lists what
is left to later records.

Words used here:

- **Layout:** one model railroad, or a collection kept without track: its
  track, if any, and everything that goes with it (the equipment, where it is
  stored, the people). Dispatch-R keeps it as one folder, laid out as
  [JMRI](https://www.jmri.org/) lays out a profile, with a name and a
  permanent ID of its own.
- **Railroad:** one of the railroads a layout models, real or made up, with
  its own name, herald, paperwork, region and era
  ([0003](0003-label-codes-layouts-and-licenses.md)).
- **Request:** someone or something asking for a change ("move this car to
  shelf 3", "set this locomotive to speed 40"). A request can be refused.
- **Observation:** a report of something that has already happened outside
  Dispatch-R ("a handheld throttle changed this locomotive's speed", "JMRI
  rewrote this file"). An observation is a fact and cannot be refused.
- **Event:** what Dispatch-R announces after either one ("car moved", "track
  power went off").
- **Requester:** who or what is asking, and how they got in.
- **Entry point:** one of the four ways a browser, or a program using the
  public interface, reaches Dispatch-R.
- **Permission check:** the one place where every request is checked before it
  is carried out.
- **Crate:** [Rust](https://www.rust-lang.org/)'s word for a self-contained
  package. It has its own name and version and a declared list of the crates
  it depends on, and it can be published by itself.
- **Module:** a piece that adds something to Dispatch-R: a feature, a hardware
  connection, an integration, or a shared part that other modules build on. It
  is made of one or more crates, and is normally built in. The word never
  means Rust's `mod` here.
- **Plugin:** a module that is loaded while Dispatch-R runs, instead of being
  built in.
- **The install's owner:** whoever is in charge of one install of Dispatch-R
  and the layout it runs. The first sign-in made there is theirs, and it
  holds every permission. It is a role in the program, not ownership of the
  project. Whatever this record says the install's owner may do or allow, they
  can pass on to someone else or to a program like any other permission.
- **Shell:** the part of the program that runs modules. There are two: one in
  the server, one in the browser. What a layout is, a shell leaves to the
  modules. Of layouts, the server shell knows only which files a JMRI folder
  has; through the module that defines hardware abilities, how to have a train
  stopped; and through the people module, who a sign-in is for.
- **The office:** the screens where Dispatch-R is set up.
- **Extras:** Dispatch-R's own subfolder inside the layout's folder, holding
  what JMRI's files have no place for. JMRI ignores it.
- **Lease:** a controller's standing claim on the trains it is driving, which
  ends when the controller goes away.

## The decisions, in one page

1. **One server program holds the layout in memory, and nothing else in
   Dispatch-R changes it.** There is no database. JMRI may change the same
   folder; section 12 says how the two share it.
2. **Everything that changes the layout joins one orderly line.** A request
   passes a single permission check. An observation is taken as fact. Nothing
   reaches the hardware or the files any other way from inside Dispatch-R's
   own code, except stopping trains, which goes straight to the hardware.
   Section 1 covers scripts and the paths that lie outside Dispatch-R.
3. **Three kinds of state are kept apart:** the layout (the folder), the
   install (secrets and this computer's settings), and the live state of the
   layout (in memory only, apart from the list of trains being driven and the
   route locks in force, which section 4 describes).
4. **Every thing has one permanent ID, in one format, used everywhere.** There
   is never a second key for the same thing. The format is chosen for the
   strictest place an ID will ever be used.
5. **One record per physical thing.** A locomotive is one thing, even though
   JMRI keeps it in separate files.
6. **One public interface covers everything a person can do,** and the web
   page itself uses it. An assistant,
   [Home Assistant](https://www.home-assistant.io/), a flow or a script can do
   whatever its permissions allow, with nothing added twice.
7. **Each entry point is its own network listener.** Where a request came from
   is decided by the entry point it used, never by what it says about itself.
8. **Everything is a crate with a declared list of what it depends on.** A
   tiny core, modules that build on one another, and a program that is simply
   a list of modules. A plugin is a module delivered a different way.
9. **Protocols and file formats are stand-alone crates** that know nothing of
   Dispatch-R, and anything specific to one manufacturer is kept in crates of
   its own, so that losing one never touches the rest.
10. **One server runs one layout.**

Three standing rules sit behind all of them:

- **Work with JMRI.** Before deciding how to save something, look at how JMRI
  will read it, and save it the way that makes the most sense to JMRI.
- **Lean on what already exists.** Where something already built does a job
  better than we would, and offers a workable interface, Dispatch-R connects
  to it and does not rebuild it. That goes for crates as much as for programs:
  a published crate that does most of the job is adopted, with a helper crate
  of our own on top for the rest.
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
        (the JMRI folder       (to every screen,     (DCC-EX, LocoNet,
         and the extras)        integration and       simulator, Home
                                log that listens)     Assistant devices)

   EMERGENCY STOP skips the line: straight to the hardware.
```

## 1. Requests, observations and the permission check

- **A request** says what should change. It carries an ID of its own, chosen
  by whoever sent it. The server attaches the requester itself, from the entry
  point and the sign-in the request came in on; a request never gets to say
  who it is from. The one exception is a device on an open throttle protocol,
  which has nothing to sign in with and so names itself (section 9).
- **The permission check** asks one question of one set of rules: may this
  requester do this, now? The answer is not only yes or no. The rules must
  also be able to say "yes, within limits", as for a guest's throttle with a
  speed cap and a time limit. A later record can add a kind of answer without
  changing how the check works.
- **A program can do whatever a person with the same permissions can do.**
  That includes setting Dispatch-R up, installing a plugin and confirming a
  decoder write. For permission, the check asks what a requester is
  permitted, never whether it is a person.
- **Nobody can give more than they hold.** A requester can never give anyone,
  itself included, a permission it does not have. What someone has passed on
  lasts only as long as they hold it themselves: when a person's permissions
  are reduced, the tokens and automations they set up lose the same. The one
  exception is the declared actions of a module that someone has switched on,
  described below. So a program's permissions can only have come from someone
  who had them, and "everything a person can do" never becomes "anything at
  all".
- Those rules are plain logic with no I/O, in code that also builds for the
  browser. The server is the authority. The same rules run in the browser so a
  screen can hide a control the person may not use.
- **There is no second way in.** Only a hardware connection talks to hardware,
  and only to carry out what the permission check has passed. Nothing but the
  storage service touches the layout's folder. That is what makes "one set of
  permissions for every way of moving a train" true in the code and not just
  on paper. The exception is stopping. A request whose only effect is to stop
  a train or bring its speed to zero is never refused for lack of permission
  to move trains. Anyone whose permissions open a screen that can move a train
  (HW-10) can make one, and so can anyone who holds a throttle, however
  limited that throttle is or has become (a guest whose time has run out still
  holds it). It still has to come in the way every request does: through
  sign-in, an invite, a token, an adapter or an open throttle protocol. Who
  else may stop a train, such as a requester with no throttle at all, is for
  the safety record. An emergency stop, the stop when a controller drops off
  and the stop after a crash are never held up by anything (section 11).
  Section 6 says how the build helps hold the line.
- **Some paths to the track do not pass through Dispatch-R at all,** and it
  cannot police them: a handheld throttle that talks straight to the command
  station, by cable or by radio, the command station's own network port, a
  network bridge's own servers, and anything that can publish to an
  [MQTT](https://mqtt.org/) broker that carries
  [LocoNet](https://www.digitrax.com/support/loconet/home/). What comes in
  that way is seen only afterwards, as an observation. A broker used as a
  transport needs access rules of its own, and Dispatch-R warns, where it can
  tell, when one of these paths is open to guests.
- **A script is one more such path, and that is by design.** A script is
  ordinary [Python](https://www.python.org/), and Python can do whatever the
  computer lets the program do: open the layout's files, open a command
  station's port, start other scripts. Dispatch-R does not fence scripts in.
  It is meant to be built on, beyond what its authors thought of, and that
  should be easy. What it asks is that someone has said a script may run
  (below), and the office says in plain words what reach a script has.
- **An observation is never put to the permission check.** If a member starts
  a train from a handheld throttle, and Dispatch-R would not have allowed that
  person to, the train is moving all the same, and every screen must show it
  moving. Observations join
  the same line as requests, so everything is in one order and everyone hears
  about it, but the rules can only react to them, never deny them. (A file
  that changed outside Dispatch-R is an observation too, with the safeguards
  in section 12.)

### Two kinds of request

**Layout changes** alter what is saved: move a car, raise a bad order, add a
locomotive. They must never be lost and are safe to send twice.

- A layout change is **answered only when it is on disk.** The web page on a
  phone, once told "saved", can forget the request.
- **Every layout change says what should be so, not "one more".** "This car
  is on shelf 3", never "move it along one". A request that creates something
  carries the new thing's ID, chosen by the sender. So carrying out the same
  request twice leaves the layout exactly as carrying it out once.
- **Safe to send twice is not the same as safe to send late.** A phone's queue
  can wait for days. So a change to something that already exists also says
  what the sender last saw ("it was on shelf 2"). If the thing has changed
  since, whether by another person or by JMRI, the request is not carried out.
  It is shown to the person to decide. A late request never quietly puts back
  what someone else changed. Requests that only add something, such as logging
  a new bad order, have nothing to collide with and, if the sender is allowed
  to make them, go through whenever the area they belong to can be written.
  Where it cannot, section 12 says which requests are held and which are
  refused. Issuing or releasing a track warrant is the exception (section 5):
  the web page never queues one, and it is carried out at once or refused,
  never held; the interface record says how a request that arrives late is
  recognized. A held request is answered as held, never as saved, and the
  sender keeps it queued until it is answered as saved. What they add carries
  an ID of its own like anything else that is created, an entry in a thing's
  history included. So a repeat that arrives after the record of request IDs
  has moved on still finds the entry there under its ID and adds nothing. It is
  answered as done, and it never overwrites what has been changed since.
- **A new label code can collide, so it is treated as a change.** A device
  that creates things while offline may only use item and container codes
  that the layout has set aside for it beforehand, each scheme counted on its
  own. One that has used them up records the new item with no label code yet,
  and, where label codes are used, the code is given when the device is back
  in reach. A request to create an item, a set or a container whose code is
  already taken is shown to the person; it never goes through by itself.
- **Work that spreads across modules is one change.** When a module, while
  carrying out a request, sends further requests to other modules (building a
  train moves dozens of cars), each is checked on its own, as the person or
  program that made the original request. A module carrying out a request is
  never a requester in its own right, so it can never do more than whoever
  asked. All of them are saved and answered together with the original: all,
  or none. The one way that can fail is a save that stops partway and can be
  neither finished nor undone, described below; the person is then shown
  exactly which parts were saved.
- **An automation that someone has set up is a requester.** It acts with no
  more than it was given when it was set up, and no more than the person who
  set it up still holds. The module that runs it adds nothing. The office
  shows any automation that has lost a permission it needs, so that one never
  stops working unnoticed.
- **What a module does by itself is part of the program.** Signal logic
  setting a signal, a route being locked, lights following the clock: each is
  a module answering something it has observed, with nobody asking. Switching
  such a module on is a request like any other. It needs every permission the
  module declares that its own actions use, and the install records who made
  it. After that those actions do not hang on that person's permissions, so
  signals do not stop being set because a member has left or a role has
  changed. They are limited to what the module declared, they are recorded
  under the module's name like any other change, and they end when the module
  is switched off. They never include moving a train or switching track power
  on. Anything that does either runs as an automation, with someone's
  permissions behind it. A plugin is a module in this as in everything else:
  it runs for the whole install, and once switched on it is part of the
  program until someone switches it off. The office lists every module and
  plugin that is on, who switched it on and what it has declared it may do, so
  that nothing of the kind is hidden. A module's own actions are interlocked
  like any other change, so none throws a switch under a train (section 11);
  which of them may touch the track at all is for the safety and dispatching
  records.
- **An automation's or a script's permissions are kept with the install, not
  in the layout's folder,** beside a fingerprint of what it contained when
  they were given. For a script the fingerprint covers its whole folder, so
  that changing a file it loads counts as changing the script. What the engine
  runs from that folder is exactly what was fingerprinted: the storage service
  hands it the approved files, and the engine writes nothing into the layout's
  folder, Python's own cache included. How that is done is for the scripting
  record. The folder may sit on a share that others can write to. So a script
  runs only once someone who may allow it has said that it may, and one that
  has changed outside Dispatch-R, or has arrived in a folder from somewhere
  else, needs that word again. The install's owner can instead set the install
  to let every script run without asking. What a script itself goes on to
  start is its own affair. An automation that has changed or arrived the same
  way waits for approval likewise.
- **A change that touches several files cannot be saved in one stroke,** and
  no network share offers a way to make it so. So before the first file is
  written, a note of the whole change is written in the extras, and it is
  cleared when the last file is done. Whenever a save stops partway, whether
  the program was cut off or a file would not write while it was running, that
  note is used to finish the change or to undo the part already written,
  before anything else happens. First, though, each file is compared with what
  the note expected. If another program has changed one in the meantime
  (someone carried on in JMRI after a crash), nothing is finished or undone:
  it is a case for the write guard in section 12, and the user is shown what
  was left unapplied. If neither can be done, the user is shown
  exactly which parts were saved and which were not, never a blanket "not
  saved". Any change that had been worked out on top of the failed one fails
  with it. The storage record designs this.
- The IDs of requests already carried out are **kept with the layout**, in
  the extras, and are written only after the change itself is on disk. They
  survive a restart and travel with a check-out, for at least as long as a
  phone's queue may wait.
- **A request's ID counts only together with who sent it and what it said.**
  The record holds the sender and a fingerprint of the request beside the ID.
  The sender here is the person or the token, not the sign-in session, so a
  phone that had to sign in again is still the same sender. A token belongs to
  the install, so for a token the record keeps a fingerprint made for this
  purpose alone, which is no use for signing in, and not the token's identity.
  Nothing about the install travels with the folder. A repeat is skipped only
  if all three match. The same ID arriving from someone else, or with
  different contents, is refused, never skipped, so one sender cannot cancel
  another's change and a careless program cannot lose its own.
- **A request that asks for what is already so is answered as done.** The
  checks come in a fixed order. First the request's ID against the record
  above: an exact repeat from the same sender is answered as done even if that
  sender's permissions have since been reduced, which tells them nothing they
  did not know. Then the permission check, then this one, and only then any
  other reason to refuse it, so that a refusal tells a requester nothing they
  were not allowed to see, beyond the bare fact that a request ID is already
  taken. If the server stopped between saving a change and noting its ID, the
  repeat finds the car already on the shelf it asks for, and that is success,
  not a conflict.
- The offline queue is a list of layout changes waiting to go through the
  same permission check. It belongs to the web page saved to a phone, which a
  browser allows only for a page loaded over HTTPS.
- **Dispatch-R never drops a queued request silently.** If it is refused, or
  the phone has to sign in again first, it stays on the phone and the person
  is shown it. A browser can still clear a page's storage by itself, and no
  code of ours runs when it does. So the page asks the browser to keep its
  storage, and always shows how many requests are waiting.
- **A queued request does not wait for ever.** Past a set age it is no longer
  sent by itself; the person is shown it and decides. The IDs of requests
  already carried out are kept at least that long, so a late repeat is always
  recognized.

**Live control** acts on the layout now: speed, direction, a horn, track
power, throwing a switch. It passes the same permission check, and in every
other way it is the opposite.

- A live-control request is acted on at once or not at all. It is **never
  queued for later, never retried by the server, never replayed** from a
  phone's queue, and it goes stale within moments.
- **Anything sent to hardware is live control, whatever it also saves.**
  Writing to a decoder is the case in point: the write is live control, and
  saving the new values is a separate layout change, made only after the
  write is confirmed: by the hardware where it can tell, otherwise by a
  requester allowed to confirm decoder writes. Which writes the hardware can
  confirm is for the hardware record. A queued or repeated request can
  therefore never reprogram whatever locomotive happens to be on the
  programming track later.
- An emergency stop goes ahead of all of it, and ends the leases that
  programs hold (section 11).

## 2. Events tell everyone what happened

- After a change, the layout publishes events. Screens, integrations (MQTT,
  Home Assistant, [AT Protocol](https://atproto.com/)) and automations all
  listen to the same stream.
- **A listener hears only what its requester may see.** The same permission
  rules that answer questions decide which events reach whom, so a guest's
  throttle does not receive every change to the inventory.
- Events are numbered, and each run of the program has its own marker. A
  listener is not sent everything, so each event it is sent also names the
  last one before it that this listener was allowed to see, and an event held
  back never looks like one that was lost. A screen that finds a real gap, or
  a new marker, asks for a fresh copy of what it is showing. A web page on a
  phone that slept, or a server that restarted, is caught up cleanly.
- **Events are announcements, not the record.** The record is the layout's
  files. Dispatch-R does not rebuild its state by replaying events, because
  JMRI can change the files at any time and JMRI's files win.

## 3. One task holds the layout

- Inside the server, one task owns the layout's data and takes requests and
  observations one after another, in order. No two changes to the layout's
  data ever run at once, so that data needs no lock and behavior is repeatable
  in tests.
- **The safety state of live control belongs to the server shell, not to that
  task.** Leases, the count of emergency stops so far, and the written list of
  what is being driven (section 4) are the shell's. Every movement command
  carries the stop count it was checked under, and a connection refuses one
  whose count is older than the latest stop. That is how a command checked
  before a stop is never sent after it, whichever task it came from. The list
  is written by the shell before a command is handed to a connection, so that
  disk write never happens in the layout's task. Route locks are written the
  same way: handed by the line to another task, and the route is not given
  until the write is done. The safety record designs the detail.
- **Nothing slow happens in that task.** Saving files and talking to hardware
  are handed to other tasks. Even at the size of the largest layouts
  (ARCH-8), with about 1,300 trains reporting where they are (HW-17), changes
  come far slower than one task can take them, so one orderly line is fast
  enough. The tests that load a layout of that size check it.
- Reading never waits on writing. Screens read from a finished copy of the
  layout, not from the one being worked on.
- **For a layout change, disk comes first.** The task works out the change,
  hands it to be saved, and only when the save has succeeded does the finished
  copy that screens read change and the event go out. If the save fails, it is
  finished or undone as section 1 describes, the layout in memory is brought
  back in line with what is on disk, and each request is told what became of
  it. For a change that was requested, memory never shows anyone something the
  disk does not have.
- The logic that decides things has no clock and makes no random numbers of
  its own. The time and any new ID are handed in from outside, so the same
  code runs in the server, in the browser and in tests.

## 4. Three kinds of state

| | What it is | Where it lives | Survives a restart? |
|---|---|---|---|
| **The layout** | Equipment, places, roster, operations, track, automations and scripts, people as names, history (repairs, sessions), the IDs of requests already carried out | The layout's folder: JMRI's files, plus Dispatch-R's extras subfolder | Yes |
| **The install** | Everyone's sign-ins, the install's owner's first; sessions, paired devices, invites, the one-time setup code, API tokens, the permissions given to automations and scripts, which modules are switched on and who switched each on, which hardware connections this computer uses, keys for Home Assistant, MQTT and AT Protocol, which entry points are open, what starts with the program, where the layout's folder is | A data folder belonging to this computer or container: never inside the layout's folder, and not on a network share that other computers can read | Yes |
| **The live layout** | Speeds, directions, track power, occupancy, which devices are connected, route locks | Memory only, apart from the two pieces written down below | No, apart from those two |

- The layout's folder can be copied, checked out to a show laptop, or handed
  to JMRI, and none of Dispatch-R's secrets travel with it. JMRI's own
  connection settings can hold a password, such as one for an MQTT broker;
  those are JMRI's, they stay where JMRI put them, and the storage record says
  what a check-out does with them.
- A person's name on a car or a crew list is layout data. That person's
  password or paired phone is install data. A sign-in is linked to the person
  it is for by that person's ID in the layout, which is also what the record
  of requests holds as the sender, so the two still match after a check-out. A
  sign-in can exist before that link does, as it must on a folder that cannot
  be written yet. The link is made when the folder can next be written, and
  until then the sign-in can make no layout change, which a folder that
  cannot be written would not take anyway. A show laptop therefore starts with
  the layout and none of the home sign-ins.
- **Which hardware connections to use is a matter for each computer, not for
  the layout.** The address of a network bridge or the name of a serial port
  differs from one computer to the next, so a layout arriving on a show
  laptop asks which connections to use there and never assumes the home ones.
  Dispatch-R keeps its own choice of connections with the install. JMRI keeps
  its connection settings inside the folder too, partly shared and partly in a
  subfolder for each computer. What Dispatch-R reads from those and what it
  writes to them is for the storage record.
- Live state is rebuilt by asking the hardware after a restart. Dispatch-R
  never restores a speed or turns track power back on from memory of what it
  was doing before.
- **One scrap of live state is written down: which locomotives Dispatch-R last
  commanded and has not since brought to a stop.** It is kept in the install's
  data folder. A locomotive is added, and the list is on disk, before the
  first command that gives it a speed is sent. It comes off when it is next
  seen at zero, however it came to stop, or when Dispatch-R can see that a
  handheld throttle has taken it over, since it is then no longer Dispatch-R's
  to stop. Speed changes in between do not touch the list. Switching track
  power on through Dispatch-R counts as driving too, because a command station
  can start trains again when it powers up: a mark that Dispatch-R switched
  power on goes on the list before that command is sent. It comes off as soon
  as Dispatch-R has seen what that power-up set moving: each train that
  started goes on the list in its own right, and the mark itself is cleared,
  so that power switched on for a session in which Dispatch-R drives nothing
  leaves the list empty. The list goes by what a locomotive was last told, not
  by who holds a lease on it. If the program dies and comes back, as a
  container does within seconds, and the list is not empty, it makes an
  emergency stop before doing anything else: every train on the layout, not
  only the ones on the list (section 11 says why). With an empty list it does
  nothing. Without the list, a crash would leave a train running with nobody
  holding it and a fresh server that does not know. This only helps if the
  program comes back. It does not replace a stop that works without Dispatch-R
  (a button on the command station, a handheld throttle, the power switch),
  which every layout should have within reach. The stopping is done as each
  hardware connection comes up, before that connection accepts any request.
  The safety record settles the detail.
- **A second scrap is written down: the route locks in force,** in the
  install's data folder, so that a restart never releases a route a train has
  been given. A lock is on disk before its route is given. The safety record
  says how.
- A history entry is saved as part of the change it records, whether that
  change was requested or observed. It is never written afterwards by
  something listening to events. Live control is not history: a train's run
  may be summed up in one entry, and is never logged notch by notch. What JMRI
  changed while Dispatch-R was not running is entered when Dispatch-R catches
  up, as an observed change with no exact time. History only grows, and the
  record of request IDs is long and trimmed only by age, so both are kept in
  pieces by period, and adding to them never rewrites a large file. An
  observed entry that cannot be written because the folder is read-only is
  kept in the install's data folder, which can always be written, and moved
  into the layout when the folder can be. The office shows what is waiting.
  The storage record says how.

## 5. The model in outline

### Identity: one ID, one format, everywhere

- **Every thing Dispatch-R knows about has a permanent ID of its own:** each
  locomotive, car, place, box, storage container, person, train, route,
  piece of track, each entry in a thing's history (a bad order, a repair),
  and the layout itself.
- **There is exactly one ID per thing.** The same ID is used in the extras, in
  the public interface, in a web address, in Home Assistant (with the
  layout's ID in front of it there), and as the key of a record published
  through AT Protocol. (A thing that belongs to another layout is addressed
  by a pair of IDs wherever the layout it is visiting uses it, as described
  below, and that layout publishes no AT Protocol record for it.) Nothing is
  ever given a second key for a second purpose.
- **The format is AT Protocol's TID,** the form AT Protocol gives to record
  keys that are generated. It is 13 characters, lowercase letters and the
  digits 2 to 7, the first of them from a shorter list (2 to 7 and a to j),
  made from the time and a little randomness. It is chosen because it is
  lowercase and short, and so is also safe in a web address, an MQTT topic, a
  Home Assistant identifier and a file name on a disk that ignores capitals.
  Any AT Protocol record type that carries a thing is declared to take this
  kind of key. A layout's own profile is keyed by the layout's ID, and
  every published record carries the layout's ID too. Before it writes a
  record, Dispatch-R checks that the record already there, if any, belongs to
  the same layout. If it does not, nothing is written and the person is
  told. That check is what keeps two layouts published by one person from
  writing over each other.
- **In Home Assistant, the hidden unique ID** that Home Assistant keeps for
  each entity is the layout's ID and the thing's ID together, joined by a
  hyphen, since one Home Assistant may be fed by more than one layout. The
  entity ID a person sees there is Home Assistant's own name for the thing: it
  can be taken over from an entity that already exists, and the user can
  rename it. A name is not a second key.
- Any device can make one with no coordination, including a phone that is
  offline. A clash between two devices of the same layout is so unlikely it
  can be ignored in practice, and one that did happen would be caught: a
  request to create something whose ID already belongs to something else is
  refused. The server checks the form of every ID a sender supplies, and
  trusts nothing an ID appears to say about when it was made.
- An ID is unique within its layout, and the layout's own ID makes it
  unique in the world. An ID that arrives from someone else's layout is
  never trusted to be unique by itself; it is always read together with the
  layout it came from.
- **A thing that belongs to another layout keeps that pair as its address:**
  the other layout's ID and its own. A member's locomotive checked in to a
  club's layout for the day, a visiting car that gets a bad-order slip, a
  car forwarded on from a friend's layout: none of them is given a new local
  ID, which would be a second key for one physical thing. What a visiting
  thing is given when it comes from no Dispatch-R layout at all, as a
  member's locomotive kept in JMRI or on paper does, is for the show record.
  Where a single key has to do, as in a web address, an MQTT topic or Home
  Assistant's hidden ID, the two are written together, layout first with a
  hyphen between, which is how Home Assistant's hidden ID is made for every
  thing anyway. The layout it is visiting never publishes an AT Protocol
  record for it. Only its owner does, from the layout it belongs to.
- One consequence to know: this kind of ID shows when a thing was first
  recorded. A record published publicly therefore shows that too.
- **The code on a label is something else.** The short code on a label ("0042")
  is the user's own unique code for an item or a set, kept in that item's or
  set's record. It is what a person reads, types and searches by. The permanent
  ID works behind the scenes and is never something a person has to see. How
  label codes are given out, and what a label shows, is set out in
  [0003](0003-label-codes-layouts-and-licenses.md). (How JMRI treats the
  convention of putting a code after the road number: when it prints a road
  number, it drops everything after the first hyphen if the piece that follows
  is a whole number or begins with a left parenthesis. So a road number with a
  hyphen of its own is cut at that hyphen if a number follows it, and printed
  whole, code included, if anything else does.) How a code is carried in JMRI's
  fields is a setting of the layout, not built in.
- **It is not JMRI's identifier either.** JMRI names a car by its road and
  number, which change when a car is renumbered. Dispatch-R keeps, in its
  extras, which of its IDs goes with which JMRI entry, and matches them up
  again each time it loads.
- **An entry deleted in JMRI and made again under the same road and number
  looks like the same thing,** and keeps its ID and its history. Dispatch-R
  has nothing to tell the two apart by.
- **What becomes of an ID whose JMRI entry has simply gone,** with its history
  and its Home Assistant entity, is for the inventory record.
- **Something new in JMRI simply gets an ID.** A car, a locomotive, a place, a
  train or a route that appears in JMRI's files, with no ID gone missing in
  the same load, is new, and is given an ID with no fuss. If the folder cannot
  be written at that moment, the new thing is shown by its JMRI identifier, is
  sent to no integration, and gets its ID when the folder can next be written.
- **A match that fails is never patched up silently.** If an ID has lost its
  JMRI entry and an unfamiliar entry has appeared in the same load (a
  renumbering, a relabel, or a thing deleted and added again), Dispatch-R does
  not guess, because quietly making a new ID would orphan the old one in Home
  Assistant and in anything already published. It lists the pair and the user
  decides, unless a rule settles the match; a match that follows from a rule
  is not a guess. Where a layout carries its label codes in the road number, a
  car relabeled in JMRI comes back with a different label code and everything
  else the same. Road numbers repeat as a matter of course under such a
  scheme, so the rule pairs entries one for one: it settles a relabel when one
  entry has gone missing and one has appeared that agree on road, type and
  base number. Where several fit at once, the item number and the other things
  JMRI holds for a car (its color, length, owner, date built and the like)
  tell them apart. Only when two entries are alike in everything JMRI records
  is the user asked (INV-18). The inventory record sets the rules out.
- A check-out is a deliberate, marked copy that shares the layout's ID. Any
  other copy of a folder, such as one made to try something out, must not be
  mistaken for the original by a phone's queue or a check-in; the storage
  record says how the two are told apart. Until a copy has been told apart
  from the original, it sends nothing to Home Assistant, MQTT or AT Protocol,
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
  read-only inventory screen, has no IDs yet: its things are shown by JMRI's
  identifiers, and it offers no interface for other programs to build on.

### What the model contains

- **Equipment.** One record per physical thing. A locomotive has an equipment
  side (road, number, type, where it is, what is wrong with it) and a DCC side
  (address, decoder, function names, settings). The equipment module owns the
  thing and its ID, and the roster module attaches the DCC side to that same
  ID. Recording a new locomotive is one change across both, saved together as
  section 1 describes.
- **Places.** One tree of any depth: a room, a shelf, a drawer, a tote, a
  tub, a box; or a yard and its tracks. A box is a place like any
  other ([0003](0003-label-codes-layouts-and-licenses.md)). JMRI has two levels
  (location, track). Deeper levels are kept in the extras. An item need not
  have a place or a label code. One that has just been acquired can be recorded
  as it is, and waits in intake, the shop stage for things received and not yet
  categorized, until someone places it.
- **Shop state.** A bad order with its reason and history, and a work stage.
  It is a separate fact from the place.
- **People.** Owners of equipment, club members, crew. Names only; no
  credentials.
- **The layout's devices.** Switches, signals, lights and sensors, each with
  its addresses on a named system and a record of its own (UI-36). One
  "accessory" idea covers what JMRI keeps as separate turnout and light
  tables. The layout can be split into dispatchers' areas, and each switch and
  signal belongs to one area at a time (UI-27).
- **The track.** How track is joined together, the blocks it is divided into,
  and what occupies them.
- **Operations.** Industries, routes, trains, schedules and timetables, built
  on places and equipment. Every train has a kind, such as passenger, freight,
  local or mixed (UI-34), and a scheduled train has the days of the week it
  runs (AUTO-7). Both are kept in JMRI's own fields where JMRI has them, and in
  the extras where it does not. A track warrant (UI-31) is the dispatcher's
  paperwork, kept with the layout; it is a different thing from JMRI's warrants
  for running a train automatically, which belong to automation. Its track is
  held from the moment the line takes it, and issuing or releasing one is never
  queued, held or carried out late (sections 1, 8 and 12). The storage and
  safety records say how.
- **Model time.** The fast clock.

Each of these parts of the model is a module of its own, which other modules
build on (section 6). None of them is in the core.

### Three layers that stand on their own

Each layer works without the ones after it, and they refer to each other only
by ID.

1. **What you own and where it sits** (equipment, places, shop state). Needs
   no layout at all. This is the inventory.
2. **The layout's devices** (accessories, signals, sensors). Needs no track
   diagram; what a signal protects may point into layer 3 where it exists.
3. **The track** (how it joins up, blocks, occupancy).

Operations sits on layer 1 and may point into layer 3. **A spot where cars are
set out and a length of physical track are different things, linked by
reference.** JMRI does not tie an Operations track to a block, so Dispatch-R
must load a folder where no link exists and must never require one. The
record that designs the track model works inside this constraint.

### Working with JMRI

- **The guiding rule: look at how JMRI will read what Dispatch-R writes, and
  write it the way that makes the most sense to JMRI.** The JMRI folder is not
  just a format to satisfy. JMRI is a program that will act on it.
- **Conventions are fair game.** Carrying a label code after the road
  number, for example, works because of how JMRI treats what follows a hyphen
  when it prints. Dispatch-R may use a convention like that wherever it helps
  JMRI make sense of the data, and each one is a setting of the layout, so that
  it travels with the folder, and the install's owner can see it.
- **Silently changing what a person typed is not.** JMRI pairs a locomotive's
  equipment entry with its roster entry by guesswork, taking the first match:
  road and number, then number alone, then the number against the DCC address,
  then the number against the roster entry's ID. On real
  folders that guess often fails or picks the wrong entry. Dispatch-R keeps
  its own explicit link in the extras, writes anything new so that JMRI's
  guess lands on the right pair, and where an existing entry would need its
  road name or number changed for JMRI to pair it, it offers the change and
  says what JMRI will do with it. It never makes that change by itself.

## 6. How it is put together

### Everything is a crate

Every piece is a crate, which is Rust's own model for this: a self-contained
package with its own version and a declared list of the crates it depends on.
The build refuses a circle of ordinary dependencies, so the pieces always form
layers. Any crate can be published and used by itself, once the crates it
lists are published too. Dispatch-R is built entirely this way, so keeping it
modular means drawing the crate lines well.

```
 stand-alone crates      protocols, file formats, algorithms. They know nothing
        ^                of Dispatch-R and work in any Rust program.
        |
 the core                tiny: IDs, the shape of a request, an event and a
        ^                requester, the framework for permission rules, the
        |                contract a module fulfils, text lookup. No trains,
        |                cars or track in it.
        |
 modules                 each with a declared list of the modules it builds on
   shared-model modules    equipment and places · roster · layout devices ·
        ^                  track · operations · clock · people
        |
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

The core holds only what every module needs: the ID scheme, the shape of a
request, an event and a requester, the framework that permission rules plug
into, the contract a module fulfils, and text lookup. It has no I/O and builds
for the browser. **It knows nothing about trains.** (The server shell lists
two modules as dependencies: the one that defines hardware abilities, for the
sake of stopping, and the people module, because a sign-in is linked to a
person. Every build carries those two, an inventory-only build included.) If
something is needed by several modules but not by all of them, it does not go
in the core; it becomes a module that those modules list as a dependency.

Crates that are specific to Dispatch-R carry the prefix `dispatchrr-`, so
they cannot be confused with anyone else's. The existing `dispatchrr-core`
crate becomes this tiny core. The DCC address type it holds moves out to the
[NMRA](https://www.nmra.org/) basics crate when that crate exists.

Around the core sit two shells, which run the modules. They know nothing
about trains, cars or track either:

- **the server shell:** the storage service, the permission check, the event
  stream, sign-in and tokens, and the web server with its entry points. The
  storage service does know the shape of a JMRI folder: which files there are
  and which area each belongs to. Every module's data lives in that one
  folder, so this cannot be left to a module. What the files mean is the
  modules' business, not the shell's. The server shell also holds the safety
  spine: emergency stop and leases (section 11). For that it needs two things
  from every connection, and the module that defines the hardware abilities
  (section 10), which the server shell lists as a dependency, requires them: a
  way to bring every train on that command station to zero, whoever is driving
  it, leaving track power as it was wherever the command station offers a way
  to; and a way to stop one thing it has been handed. The emergency stop
  button uses the first, and with it the connection drops every movement
  command it had queued. So does Dispatch-R itself in every case where it has
  to stop trains on its own account, other than one person's controller
  dropping off (section 11). The second stops one person's train when their
  controller drops off. Where a command station's only stop-everything message
  also changes track power, the hardware record says what its connection does
  instead. What the shell holds for each train is a handle it never looks
  inside. So it knows one thing about a layout and no more: that what is on it
  can be stopped;
- **the web shell:** navigation by job, the office, the look switch, language,
  and the emergency stop control, which every screen that can move a train
  places, and, as a compact key beside the power switch while track power is
  on or its state is unknown, every other screen that can switch track power
  on.

### Modules build on one another

- **A shared-model module** holds one part of the model in section 5, with the
  requests that change it. Equipment and places is one; operations is another.
  These are the "helper" pieces: not core, but used by several others.
  Operations lists equipment as a dependency. Dispatching lists track and
  operations.
- **A feature module** is something a person does: inventory, programming a
  decoder, dispatching. **A connection module** reaches hardware. **An
  integration module** connects to something outside.
- **A module has up to three parts, each a crate of its own:**
  - a *shared* part: its types, its requests and events, its permission rules.
    No I/O and no UI framework, so it builds for the server and the browser;
  - a *server* part: carrying out its requests, saving its data, any hardware
    or network work;
  - a *screens* part: what it shows in the browser.

  The shared part carries the module's name, and the other two add to it:
  `dispatchrr-equipment`, `dispatchrr-equipment-server`,
  `dispatchrr-equipment-screens`. They are separate crates, not optional
  features of one crate, so that each has a single shape that every build and
  check sees. Cargo merges the features that the crates in one build ask for,
  so with features a workspace-wide check sees all the parts switched on
  together, and the browser's own combination is easy to leave unchecked. The
  browser never has to build server code. The server has to build the screens
  parts only if it is to render pages itself, which section 8 leaves to an
  experiment. A module that is only a library for others may have just the
  shared part.

Rules for dependencies, fixed now:

- **Every dependency is declared, and none runs in a circle.** If two modules
  would each need the other, what they have in common becomes a third module
  that both list.
- **A module depends on another module's shared part,** and its screens may
  reuse another's screens. **Nothing depends on another module's server
  part.** When one module needs another to act, it sends a request, so the
  action is checked and recorded like any other.
- **A server part builds against a small contract crate for the server side,**
  which says what the server shell offers a module: the storage service, the
  request it is carrying out, the means to do slow work. A screens part builds
  against one for the web side. The shells fulfil those contracts. Neither
  contract crate is the core, which stays free of I/O. The module-contract
  record names and designs them.
- **The core stays tiny.** Adding to it needs a reason that holds for every
  module.

What a module declares to the shells:

- the requests it handles and the questions it answers, each with a name, the
  shape of its data, a sentence saying what it does, and the permission it
  needs (section 7 says why);
- the events it publishes;
- the data it saves and which part of which file that is;
- its screens and where they sit in the navigation, its settings page and its
  on/off switch;
- whether it starts with the program.

How a module's data is saved and what it may touch:

- **No module opens anything inside the layout's folder.** The storage service
  owns every file there. A module tells it which parts of which files are its
  own, and the storage service reads and writes them: in JMRI's file where
  JMRI has a place for the data, otherwise in the module's part of the extras.
  One JMRI file often holds parts belonging to two modules, and each sees only
  its own.
- A module may read files that are its own business and live outside the
  layout's folder: the decoder definitions (the set shipped with the program
  and any newer set fetched or imported), a plugin. Only the module that owns
  them does so. Automations and scripts are part of the layout, so
  they live in the folder and are read through the storage service like
  everything else there, which is also where their fingerprints are taken.
- **Only a connection module talks to hardware,** and only to carry out what
  the permission check has passed.
- These lines are held by the build wherever it can check them (for example,
  by forbidding file-system calls in crates that have no business making
  them), not by good intentions alone.
- An integration module starts switched off, and so does anything that would
  put entries into someone's to-do list, calendar or notifications.
- A switched-off module handles no requests and shows no screens. Its data
  stays in the folder untouched. Switching a module off also switches off the
  modules that list it as a dependency, and the office says so first.
- **Switching a module off that is driving trains makes an emergency stop
  first.** Every lease held by an automation the module runs, or by one that
  goes off with it, is ended, and every train on the layout is stopped
  (section 11 says why) while the connections that reach them are still on.
  The office says so before it happens. Switching a connection module off
  while Dispatch-R is driving any train is disconnecting it (HW-14): it asks
  first, and the stop is sent through every connection, that one included,
  before the connection goes.

### The program is a list of modules

- The top-level crate is little more than a list: these modules, in the two
  shells. A different list is a different program: everything, inventory only,
  a club's show build.
- One list drives both things that get built from it, the server program and
  the web page. How a single list does that is for the module-contract record.
  Until that record exists, the program simply names its modules twice, once
  for each of the two.
- Anyone can write a module as a crate of their own, publish it, and build a
  Dispatch-R that includes it.
- **Anything specific to one manufacturer lives in crates of its own:** its
  protocol crate and its connection module. That covers
  [Digitrax](https://www.digitrax.com/)'s LocoNet, and would cover
  [NCE](https://www.ncedcc.com/) or anyone else. Nothing depends on them
  except their one line in the program's list. If a manufacturer ever
  objected, taking that line out removes it completely, and everything else
  builds and runs as before.
- The build proves that regularly: a program with each manufacturer's modules
  left out is built and tested as part of the automatic checks.

### A plugin is a module delivered another way

- A **module** is built in. Ours all are: they ship in one download, work
  offline and are tested together.
- A **plugin** is a module that is loaded while Dispatch-R runs, so that
  someone can add a piece without building their own Dispatch-R. It fulfils
  the same contract: it declares requests, questions and events, it acts only
  through requests, and it can be switched off.
- The first kind of plugin runs in a sandbox, so it shares no memory with the
  program, though it can be built from the same shared crates. It speaks the
  contract through the public interface instead. How much of the contract a
  sandbox can offer, screens above all, is for the plugin record.
- A plugin can never be installed or changed through the internet entry point.
- A module and a plugin are the same idea under the same contract, arriving
  two ways. Plugins are an opt-in the install's owner switches on.

**The exact contract is not designed here.** It is written down as its own
record once inventory and the first connection to real hardware both exist,
and it is drawn from those two. No module is started before then beyond
inventory with the shared modules it needs, the people module that sign-in
needs, and what it takes to run the first train: the roster, a throttle with
track power, the simulator and that first real connection. Until then the
rules above are the contract.

### The stand-alone crates

- **Before one is written, someone looks for it.** If a published crate
  already does most of what is wanted, Dispatch-R depends on that crate and
  does not write a rival. What it lacks goes in a small helper crate of ours
  that sits on top of it, or is offered back to its authors. A crate is
  adopted only if its license is one the project allows, it is looked after,
  and it does not drag `unsafe` into our own code; where two would do, the
  safer one is preferred. Whoever chooses records what was found and why it
  was or was not used, in the README of the crate that needed it.
- A stand-alone crate has a plain name with no prefix, checked to be free
  before it is used, its own README, examples and version, and never depends
  on a `dispatchrr-` crate. Types that belong to a
  standard live with the standard: a DCC address belongs in the NMRA basics
  crate.
- Protocol crates do no I/O. They turn bytes into messages and messages into
  bytes; the server supplies the socket or serial port. That keeps them usable
  in any Rust program and testable from captured messages.
- **A stand-alone crate is pulled in only where it is needed.** The JMRI files
  crate is used by the server shell's storage service and by the modules whose
  data lives in JMRI's files. Each crate that speaks a command station's or a
  throttle's protocol ([DCC-EX](https://dcc-ex.com/), LocoNet,
  [WiThrottle](https://withrottle.com/)) is used by its own connection or
  adapter module and never reaches the browser. The NMRA basics crate is
  different: it holds plain types such as an address, does no encoding for any
  one system, and is used on both sides.

## 7. The public interface

- **One interface covers everything a person can do:** setting Dispatch-R up,
  running it, and running a train. There is no private back channel for our
  own screens, so if a screen can do it, the interface can do it.
- **The interface is produced from what the modules declare.** Each request
  and each question comes with its name, the shape of its data, a description
  and the permission it needs. From those descriptions come the interface
  itself, its documentation, and the assistant interface
  ([MCP](https://modelcontextprotocol.io/)). Nothing has to be added a second
  time for an assistant to reach it, so the assistant interface can never lag
  behind the screens.
- **The same reach is there for Home Assistant,
  [Node-RED](https://nodered.org/) and scripts.** A Home Assistant automation
  can manage trains, timetables, schedules and dispatching through the
  interface. The devices and controls Home Assistant shows are chosen by hand
  on top of that.
- Reach is not permission. What a program may actually do is set by its token
  (section 9), and the safety rules in section 11 apply to it as to everyone.
- It is JSON over ordinary HTTP, with a WebSocket for the event stream. JSON
  because Node-RED, Python and Home Assistant all speak it and a person can
  read it when something goes wrong.
- Its types are written once in Rust and shared with the web page, so the two
  cannot drift apart.
- **The web page does not use its framework's own server-call shortcuts.**
  Those would be a private back channel, would tie the server to one UI
  framework, and would make a later change of framework expensive.
- It is offered to other programs, with API tokens and a version number, from
  the first release that runs a train. Before that only Dispatch-R's own web
  page uses it. It is marked experimental until the module-contract record is
  written.

## 8. The screens

- The web page is a Rust program compiled to
  [WebAssembly](https://webassembly.org/) and served, with everything it
  needs, from the Dispatch-R computer itself. Nothing is fetched from the
  internet.
- **The Realistic and Friendly looks show the same information, offer the same
  functions and allow the same changes.** A look never has abilities the other
  lacks. Beyond presentation, how a change is made may differ where that fits
  the look's purpose: the Friendly look works like a model railroad's panel,
  where pressing a button makes it happen, and the Realistic look like a real
  railroad, where things are set up and then sent (UI-2). A throttle's
  controls, the emergency stop, a signal set to stop, any request whose only
  effect is to stop a train or bring its speed to zero, and turning track
  power off act at once in both. A stop made at once also discards the
  person's own staged changes that would undo it, such as a clear of that
  signal or turning that power back on, and the person is shown that it did.
  Any other staged change that would undo a stop made since it was set up, by
  anyone, is shown as a conflict when sent, even if the thing looks as it did
  then.
- A Realistic screen can hold changes that are set up but not yet sent. They
  belong to the person who set them up and are sent as ordinary requests,
  checked like any other. They are kept on that person's device, never in the
  layout's folder, with the offline queue's protections (section 1) as far as
  the browser allows; they survive a reload or a look switch, and closing the
  screen or signing out with them unsent asks first; if the session ends
  without asking, they are kept and shown at the person's next sign-in on that
  device. Nobody else signed in on the same device is shown them or can send
  them; this is not a privacy guarantee against someone reading the browser's
  storage. Switching looks never sends them: the look switched to shows them
  and lets the person send or discard them, and if the Realistic look is
  switched off, the remaining look shows them in the same way, since the list
  of staged changes belongs to the screens rather than to any look.
- A staged change records what the person saw when they set it up. If the
  thing has changed since, sending it shows the conflict instead of applying
  it ("Safe to send twice is not the same as safe to send late", section 1).
  Layout changes staged together are sent as one request, all or none, the way
  work that spreads across modules is one change (section 1). Live control
  staged with them is sent only after those are saved. Within it, a signal is
  cleared only once every switch in its route is lined (UI-2, HW-18), and
  track power is never turned on after a switch in the group has been refused
  or has failed. Whether power or the switches go first depends on how the
  layout's switches are wired (some take their commands from the track
  itself), and the safety record sets that order. If any switch is refused or
  fails, the signals that depend on it stay at stop and the person is shown
  exactly which parts went through. Offline, layout changes staged together
  join the offline queue as one change, all or none; a group with live control
  or a track warrant in it cannot be sent; it stays staged, and the person
  sends it once the device is back in reach. The interface record says how a
  group is carried. A staged change past a set age, a short one for live
  control and track warrants, is shown again
  for the person to confirm, not sent with one press. Staged live control,
  such as a route, is checked the same way; if it still matches, it is sent as
  fresh live control against the layout as it stands, never queued. A staged
  track warrant is sent the same way, as a fresh warrant.
- A screen's list of views and controls (UI-21) may mark a control as one that
  only some looks have, such as a CTC machine's Code button, as long as the
  function behind it is reachable in every look.
- An early experiment on a real phone settles two things: that a Rust page
  compiled this way is small and quick enough there, and whether the server
  also renders the first view of a page, to make a phone's first load faster.
  If it does, the server program links the screens parts as well, and a
  screens part has to build for the server as well as for the browser. A
  screens part still depends on shared parts and other screens only, never on
  a server part, so the dependency rules in section 6 stand. The rule in
  section 7 holds either way.

### Translation, from the first screen

- **No word a person reads is written into the code.** Every piece of text has
  a key, and the words live in plain files that a translator can edit without
  knowing Rust.
- This covers everything: screens, printed paperwork such as manifests and
  switch lists, notifications, error messages, and the names Dispatch-R gives
  things in Home Assistant.
- A sentence is stored whole, with marked gaps for the parts that vary. Text
  is never glued together from fragments, because word order and plurals
  differ between languages.
- Dates, numbers and units go through one formatting step.
- Screens do not assume how long a word is.
- **Language and region are two settings.** Language is which words a person
  reads, and belongs to the person or the device: the web page on a guest's
  phone can show their own language. Region is which railroad practice a
  railroad follows, and belongs to each railroad the layout models, so one
  layout can follow more than one region; era is the same.
- **A region is a set of Realistic presentations plus its own terms:** how a
  signal is drawn, what the paperwork looks like, what the dispatcher's desk
  is modeled on, what things are called. Only North American practice in
  American English is built at first.
- The automatic checks include a make-believe language, so a piece of text
  that was written into the code by mistake shows up at once.
- [0002](0002-translation.md) sets out the translation tool and how the
  text files are laid out.

## 9. Ways in: entry points, sign-in, tokens and adapters

### Entry points

- The four entry points are four separate listeners: the computer's own screen
  (reachable only from the computer itself), plain http on the local network,
  HTTPS from the local network, and HTTPS from the internet.
- **No entry point serves anything without sign-in or an invite,** and no web
  request is ever treated as coming from nobody in particular. The complete
  list of exceptions:
  - the sign-in page, and the page where an invite is used;
  - the page where the one-time setup code creates the install's owner, which
    is never offered over the internet;
  - the calendar link: long, unguessable, replaceable, and offered on the
    local network only unless the user opens it up;
  - roster pictures for throttle apps, on the local network only;
  - the web page's own files (its code, loader, styles and translations),
    which carry nothing about any layout;
  - once AT Protocol sign-in exists, the few files and the return address it
    needs.

  The first read-only inventory screen is one temporary exception more; see
  section 15.
- **A request belongs to the entry point it arrived at.** Nothing in the
  request can raise its standing. What a request says about itself can only
  lower it: a request at the own-screen or plain-http entry point that carries
  a proxy's forwarding marks is refused, because it means a proxy or a router
  has been pointed at the wrong place, and outside traffic would otherwise be
  treated as local.
- **The local entry points also check where a connection comes from.** The
  own-screen and plain-http entry points, and the open throttle protocols,
  refuse any connection whose source address is not a local one (or one of the
  ranges the user has named). A router or a container set up wrongly adds no
  forwarding marks, so this is a second, independent line of defence. Where a
  network setup hides the real source address, this check cannot help, and the
  install guide has to say so. Some container setups do that, and so does a
  proxy or a tunnel running on the Dispatch-R computer itself, whose
  connections all come from that computer. The security review that comes
  before Dispatch-R is first opened to the internet checks both lines by name.
- **Every entry point checks which address a request was sent to and which
  page sent it,** and refuses one that another site's page has made the
  browser send. The own-screen entry point needs this most: any web page open
  on that computer can try to reach it.
- The two HTTPS entry points answer only to a reverse proxy that presents that
  entry point's secret. If Dispatch-R holds the certificate itself, with no
  proxy, that listener follows the rules for the internet.
- **The local HTTPS entry point starts switched off.** It is switched on only
  once the proxy is known to send it local visitors and nobody else. A proxy
  that cannot tell the two kinds of visitor apart sends everything to the
  internet entry point. The check made from outside before Dispatch-R is
  opened to the internet tries the local HTTPS entry point as well.
- **The link between a proxy and Dispatch-R carries everything:** passwords
  as they are typed, every session and every token. Where the two are on
  different computers, that link is as open as any other plain http on the
  network between them. The install guide has to say how to encrypt it.
- A computer with no screen of its own, such as a container, has the
  own-screen entry point switched off.
- **Some things are never offered over the internet,** whatever the sign-in:
  the Node-RED editor, editing a script, saying that a script may run, the
  setting that lets every script run, installing or changing a plugin, and the
  open throttle protocols. A token cannot carry the permission for any of them
  over the internet either.

### Sessions

**The entry point decides what may be done. How a session was made decides
which entry points will accept it.**

- **A password can be typed at any entry point,** the plain-http one on the
  local network included. Anything typed over plain http can be read by
  whoever is listening on that network, so on a network shared with strangers,
  as at a show, a pairing code or an invite is the better way in, and the
  sign-in page says so when the connection is not encrypted.
- A session made over **plain http**, however it was made, is good at the
  plain-http entry point only.
- A session made by a full sign-in at **either HTTPS entry point** is good at
  both. The web page on a phone, signed in on the local network, keeps working
  when the phone leaves. What it may do over the internet is still limited:
  some things are never offered there.
- **An invite says where it may be used,** as a token does. Unless the person
  who made it says otherwise, it works only at the entry point it was first
  used at, so a guest invited on the local network is not also let in from the
  internet.
- A session made at **the computer's own screen** is good there only.

### API tokens for programs

Home Assistant, Node-RED, an assistant and anyone's own script use the same
interface as the web page, and none of them can type a password. They use API
tokens of the ordinary kind.

- **A token has a name and its own set of permissions,** chosen when it is
  made: read the inventory, drive trains, change settings, manage connections,
  and so on. It need not match any person's role.
- **A token can be taken away at any time** without disturbing the others, and
  can be given an end date. It is shown once when made, and kept only in a
  form that cannot be read back.
- **Each token is a requester in its own right,** so the rules and the history
  can tell which program did what.
- **A token says where it may be used.** The default is the local network
  only. A token handed out over plain http can never be used over the
  internet.
- **A token may be allowed to make other tokens.** This is what lets an
  assistant, once the install's owner has allowed it, set up another
  connection by itself, such as joining Dispatch-R to Home Assistant with
  nobody copying a key by hand. These limits apply:
  - it can pass on only permissions it holds itself, never more;
  - a token it makes can be used in no more places than it can, and lasts no
    longer. A token that works only on the local network can never make one
    that works over the internet;
  - every token it makes is listed under it, and taking the parent away takes
    those away too. So a connection that an assistant's token set up, to Home
    Assistant for one, ends when the assistant's token does, and its trains
    are stopped (section 11). The office shows which tokens hang on which;
  - whether a token may make tokens at all is a permission the install's owner
    grants, and it starts off.

### Adapters

Every other way in is an adapter: the WiThrottle server, MQTT, the Home
Assistant integration, Node-RED nodes, the assistant interface, scripts,
plugins. An adapter does two things only. It works out the requester as well
as its protocol allows, and it turns what it hears into requests for the
permission check. It has no abilities of its own.

**An adapter can start with the program.** The WiThrottle server, for one, can
be set to start by itself whenever Dispatch-R starts, the way JMRI's startup
list does it, so throttle apps find it without anyone opening a screen.

**The open throttle protocols are the stated exception to sign-in.**
WiThrottle and its kind have no sign-in to give, and club members must be able
to use the throttle apps they know without one. So:

- a device on an open protocol is a requester with a *device role*: owner,
  member or guest, and an unknown device is a guest. A device role says only
  what a throttle may do over that protocol; the role called owner is not the
  standing of the install's owner;
- a device names itself, so its role is a convenience and not a lock. That is
  why a limited throttle for the public is offered as a web page only;
- these protocols are offered on the local network only, never through a
  proxy and never over the internet.

### Requesters

A requester is: who (a person, or a named program, automation or integration),
what they are allowed (a role, or a token's permissions), the device, and the
entry point or adapter they came through. A script, a flow and an assistant
are each a requester in their own right, so that the history shows which of
them did what. For permission, the check never asks whether a requester is a
person. The one place the difference counts is a lease: an emergency stop ends
the leases programs hold and leaves a person's throttle alone (section 11).

## 10. Hardware

- **A connection is a path to a command station or a bus.** It is a module
  that offers some of a set of abilities: throttle, track power, accessories,
  sensors, programming, clock, and measurements such as speed and current. The
  set is defined in one place, a shared module of its own that every
  connection and every module that drives hardware lists, and it grows only
  there. A module that needs a
  reading asks for the ability, never for one manufacturer's crate.
- The server reaches a command station through a network bridge at the
  layout, the station's own network port, or a USB or serial cable. Over the
  network, nothing of ours has to be installed on a computer at the layout, so
  the server can live wherever it is always on.
- Several connections run at once, and two can lead to the same command
  station (LocoNet through a bridge, and the station's own protocol). A large
  layout can use many command-station and bus connections, some reached
  through helper machines on the network, such as a small computer beside a
  section of the layout, while one server keeps the layout. The event stream
  keeps up with about 1,300 trains reporting where they are (HW-17).
- **A locomotive is not tied to a connection.** The same locomotive runs at
  home on one system and at a show on another with nothing to change in its
  record.
- **Each computer's settings name the one connection that drives
  locomotives** on each command station it can reach. Where two connections
  lead to the same command station, only the named one sends throttle
  commands, so the two never give a locomotive conflicting orders; the other
  still listens. Where a layout has several command stations, each
  locomotive is driven through exactly one, which the computer's connection
  settings give or the person taking a throttle picks; a command is never
  sent to every station (UI-26). Who holds a locomotive belongs to its address
  on its command station, whichever roster entry or typed address reaches it.
  Choosing by where the locomotive is standing is a refinement for when the
  track model exists.
- **An accessory or a sensor is tied to a named system,** the way JMRI's own
  tables name them. Each computer's connection settings say which of its
  connections serves that name.
- The built-in simulated command station is a connection like any other, so
  everything can be built and tested with no layout.
- A connection is a stand-alone protocol crate plus a thin transport (network,
  serial, MQTT). What it sees on the layout comes back as observations, so a
  train run from a handheld throttle shows up on every screen.
- Home Assistant is also a connection: its lights, plugs, sensors, cameras and
  speakers are accessories and sensors like any others.
- **Each manufacturer's connection stands alone** (section 6). Nothing else is
  built on the assumption that a particular one is present.

## 11. Safety, as the structure provides it

- **Emergency stop is one button that sets the speed of every train to zero.**
  It is on every screen that can move a train (HW-10). Anyone whose
  permissions open such a screen can press it, and so can anyone holding a
  throttle, however limited that throttle is, and anyone who may switch track
  power on. Dispatch-R makes the same stop itself when it has to stop its own
  trains (below). A throttle app's own emergency-stop button, arriving over an
  open protocol, is carried out as this stop, though the protocol itself asks
  only for that app's trains to stop. A handheld throttle that talks straight
  to the command station is outside Dispatch-R, and its stop button does
  whatever the command station makes of it. Track power stays as it was,
  wherever the command station allows (section 6).
- **It does not wait in the line.** Like any request it comes in through one
  of the ways in (section 9); what it skips is the line. The same permission
  rules are applied to it in the server shell, from what the shell already
  holds about the requester, without waiting for the layout's task. It goes
  straight to every hardware connection, and the layout's own task is told
  afterwards. Each connection sends it at once and throws away every movement
  command it had queued. A movement command that passed the permission check
  before the stop is never sent after it.
- **It is announced as an event,** like anything else that happens, so every
  screen, automation and integration knows.
- **It ends every lease held by a program,** in the server shell and at the
  moment the stop goes out, not when the layout's task hears of it. An
  automation, a flow, a script or an assistant that was driving a train cannot
  carry on from where it was: a speed change sent on the old lease is refused.
  It has to ask for the locomotive again, and it is given one only once the
  stop has been cleared (below). A person at a throttle is not affected: they
  move it, and the train moves.
- **An emergency stop stays in force until it is cleared.** Clearing it is a
  deliberate request with a permission of its own. A person can make it, with
  a button or a spoken command, and so can a program that holds the
  permission: a script that stopped everything because it detected a
  derailment can clear the stop once the derailment has been dealt with. Until
  then no program is given a locomotive. That the stop is standing, and that
  it has been cleared, are both announced as events.
- **A lease is a person's or a program's.** A person's is one held by a
  throttle someone is working by hand: a throttle page in a browser, or a
  throttle app on one of the open protocols. A program's is one held through a
  token, or by an automation, a script or a flow. What comes in with no sender
  named, as over MQTT, is settled by the safety record.
- **A controller holds a lease on what it controls.** A throttle page on a
  phone, a remote operator and a running automation each hold a lease on their
  trains. A lease ends when the controller's connection goes away, or when the
  requester loses the permission to drive: a token is taken away or runs out,
  its parent token is taken away, or the person behind a token or an
  automation loses that permission. A train whose lease has ended is stopped,
  unless it was taken over.
- **A locomotive can be taken over.** One held on another of Dispatch-R's
  throttles (a throttle page or a throttle app) can be taken over by the
  dispatcher or stolen by another throttle. It keeps the speed and direction
  it had and answers the new throttle from then on; whoever held it is told,
  and nothing else on the old throttle changes. The takeover ends the old
  lease without stopping the train. One held on a handheld throttle of the
  command station stays with it, and one a program holds cannot be taken:
  the automation is stopped first by someone allowed to (UI-26).
- **How much is stopped depends on who was driving.** Driving a train means
  having last commanded it through Dispatch-R, until it is next seen at zero,
  however it came to stop, or is seen to have been taken over by a handheld
  throttle. That is what the list in section 4 records. A lease on a
  locomotive that is standing still ends quietly, and nothing is stopped. When
  the lease was a program's and it was driving, Dispatch-R makes an emergency
  stop of every train, because nobody may know where that train has come to
  rest (below). When it was a person's, only that person's trains are stopped
  by default: someone in the room knows where their train is and can say so. A
  setting makes that the full stop as well. A remote operator is not in the
  room to say so, so for one the full stop is the default. Remote here means a
  controller whose connection is arriving through the internet entry point at
  the time, wherever its session was first made. Someone out of sight but on
  the local network counts as in the room.
- **A connection that drops while Dispatch-R is driving trains through it
  leaves them running where no throttle and no stop button can reach them.**
  When any connection or helper machine, a command station's included, is
  lost while Dispatch-R is driving any train, every screen says so at once,
  and the emergency stop is made at once through every connection still
  reached, and through the lost one as soon as it is back, before it accepts
  anything else, as after a crash (section 4; HW-17).
- **A command that was waiting when a link came up is never acted on.** A
  broker can hold a message and hand it over the moment Dispatch-R connects,
  and such a message has no time on it. So an adapter acts on a movement or
  power command only if it saw it sent after both its link and Dispatch-R were
  up. Anything held back from before is dropped and reported, which is what
  keeps a restart from starting a train.
- **Every way in has to say what holds its lease.** A sender with no
  connection of its own to keep alive (a command over MQTT or from Home
  Assistant, a one-shot script, an assistant's single call) is covered by its
  adapter's link: the lease lapses when the broker or the integration drops
  off, not when the one message is done. So a speed set from a Home Assistant
  dashboard holds for as long as Home Assistant is connected. An assistant is
  treated the same way. Its lease is held by the assistant interface, not by
  one conversation, so a train an assistant has set moving keeps its speed
  when the conversation ends. It also means that a flow which dies behind a
  broker that stays up, or an assistant whose conversation has ended, is not
  noticed: the train keeps its last speed, as it would under any throttle left
  alone. A time limit can be set on an adapter's link by those who want that
  caught; it is off unless someone sets it. A program that drives trains
  through the public interface with a token of its own, with no such adapter
  in between, has to keep its lease alive itself, by holding the event stream
  open or by renewing on a timer. The safety record says exactly how.
- **When Dispatch-R itself has to stop a train, it stops every train,** unless
  the train is one person's whose controller dropped off (above), or a train a
  person is driving that track power went off under, which sets it to zero
  (below). Not every part of a layout can be seen, and a train stopped out of
  sight is there for one that kept running to hit. So in each of these cases it
  makes an emergency stop, and every train on the layout is set to zero, trains
  run from handheld throttles included: a program's lease ends; a module that
  is driving trains is switched off; a connection is lost while Dispatch-R is
  driving any train (above); someone disconnects a command station, or switches
  a connection module off, while Dispatch-R is driving any train, which asks
  first and sends the stop through every connection, that one included, before
  letting go (HW-14); track power goes off while a program is driving a train
  on that track (below); Dispatch-R is told to shut down or restart while it is
  driving any train; or it comes back from a crash and finds that it had been
  (section 4). Its own trains are those last commanded through it, by whatever
  way in. If it is driving nothing, it stops nothing, and a shutdown or a crash
  leaves the layout as it was.
- **Dispatch-R does not update or restart itself while a train is moving:**
  any train it knows to be moving, whether one of its own or one it can see
  being run from a handheld throttle. When something outside it tells it to
  stop while it is driving trains (the operating system, a container, a
  person), it makes that emergency stop first.
- **Every switch and signal Dispatch-R controls is interlocked as HW-18 sets
  out,** for every change that reaches one, whatever asked for it, a module's
  or plugin's own actions included. It is checked in the line, so no way in
  goes around it. Paths that reach the track without Dispatch-R are outside it.
  The safety record sets out the rules.
- **Switching track power on needs the same permission as moving trains,**
  because a command station can start trains again when it powers up.
- **Starting the fast clock, changing its speed, date or time, or switching
  its module on, while trains run by it needs it too,** because trains on the
  timetable may set off. After a restart the fast clock comes back
  stopped (UI-20).
- **When track power goes off, every locomotive Dispatch-R drives on that
  track is set to zero,** so that power coming back on starts none of them.
  Where a program was driving one, that is the emergency stop above (HW-15).
- **Bad-ordering a locomotive that is being driven never takes it off its
  throttle.** The bad order is recorded at once, and the locomotive stays on
  the throttle until it has stopped; then it can be released, and no other
  locomotive is put on the throttle unless the person picks one (HW-16).
- **A throttle's brake has an emergency position of its own,** which stops at
  once every locomotive the throttle drives together as this train and sets
  this throttle's speed to zero, so moving the handle out of it starts
  nothing. It stops that train only; the emergency stop of every train is the
  button above (UI-4).

The rules themselves (who may do what, speed caps, time limits) belong to the
safety record, which is written before the first code that
moves a train.

## 12. Storage, as the frame for the storage record

The storage record, which is written before the first code that writes to a
layout's folder someone uses, works inside these:

- The folder is a JMRI folder. For anything JMRI can represent, JMRI's file is
  the record, written the way JMRI will read it best (section 5).
- **An area set read-only is never written, whatever is asked.** A request that
  would write there is refused with that reason, or, for the kinds of request
  that only add something (a new locomotive while another program still owns
  the roster, a new bad order), held and written when the area opens; never a
  track warrant, which is refused (section 5). A held request is kept in the
  extras where those can be written. Where they cannot, the sender's own copy
  is the only one, which is why a sender keeps a held request until it is told
  it is saved. The storage record says which requests are held and how a person
  sees what is waiting.
- **When a file changes outside Dispatch-R, what happens depends on what
  Dispatch-R was doing with it:**
  - A file Dispatch-R only reads is reloaded, and the file wins.
  - A file caught in the middle of someone else's save, missing or not
    readable, is not a change at all. It is tried again and the last good copy
    kept. It is never shown as an empty layout.
  - A file Dispatch-R writes, changed by another program, trips the write
    guard: Dispatch-R stops writing, goes read-only, warns, and lists which of
    its own changes were undone so they can be applied again. It does not
    quietly accept the loss and it does not knowingly overwrite.
- **The guard has a limit, stated plainly.** JMRI takes no locks on the files
  it writes, so a lock cannot keep the two programs apart, and Dispatch-R can
  only look. It looks again immediately before every save, and it keeps a
  backup of the copy it replaces. A save by another program that lands in the
  instant between that look and the write can still be overwritten. That can
  only happen while two programs are writing the same file, which sharing a
  folder by area exists to prevent. Making the backup from the file that is
  actually there at the moment of writing keeps the overwritten copy in nearly
  every case; the storage record says how, and what window is left.
- **JMRI lets a profile keep its user files or its roster somewhere else,**
  and its user files in a different place on each computer. Dispatch-R reads
  where they are from the profile and never assumes. What it does with a
  layout whose parts lie outside its folder (whether it can be checked out,
  and where its extras go) is for the storage record.
- **A save that fails is never hidden.** The layout goes read-only, the
  person is told, and the change is listed as not saved. Nobody, on any
  screen, is told a layout change happened until it is on disk.
- Dispatch-R's own facts go in the extras subfolder, as plain files.
- **A folder stays in the version of JMRI's file formats it was found in.**
  Dispatch-R never upgrades one silently, so the JMRI that was using the
  folder can still open it.
- **Unknown content survives.** JMRI's files are edited as a whole document in
  which the parts Dispatch-R understands are changed and everything else is
  carried through. They are never read into a fixed set of fields and written
  back out, which would silently drop what a newer JMRI added.
- Each file is saved whole. Nothing in the folder needs a lock, a change
  notification, file permissions or links between files, because a network
  share may provide none of them. Changes made by other programs are found by
  looking.
- Changes are gathered for a moment and written together, and always written
  before the folder is handed over or the program stops. A request is answered
  only once its change has been written (section 1).
- **While a layout is checked out, the home copy is read-only** to
  Dispatch-R, and a phone's queued changes wait until it is back.
- **Checking a layout back in never replaces a home copy that changed
  unnoticed.** JMRI knows nothing of a check-out, so the home copy may have
  been edited while the layout was away. Check-in compares it with what was
  checked out and asks before replacing anything.
- **The storage service knows the folder by area** (operations, the roster,
  the layout tables, the panels), and each area can be set read-only. The
  areas are Dispatch-R's own division of a layout and do not follow from how
  JMRI lays out its files. How each area falls onto those files, and what is
  done where JMRI keeps two of them in one file, belongs to saving and is for
  the storage record. The extras are read-only only when the whole folder is.
  That is how a folder is shared with a JMRI that is still running: Dispatch-R
  writes only the areas it has been given.
- The whole layout is small enough to hold in memory: tens of thousands of
  items at the largest (ARCH-8). That is why no database is needed, and why a
  database file, which needs locking, never appears in the folder.

## 13. The no-unsafe rule in the structure

- Every crate opts in to the workspace setting that forbids `unsafe`. The
  build has to check that none has left it out.
- If the plugin loader or the script engine truly needs it, that code goes in
  a small crate of its own, one for plugins and one for scripts. Such a crate
  cannot inherit the workspace setting, so it restates every other rule itself
  and allows `unsafe` only at named places. The build's own check for `unsafe`
  then has to carry the list of these crates and fail on `unsafe` in any crate
  that is not on it. The list is capped at two, and a change to it is
  something a reviewer looks at.
- When choosing a dependency, a safe one is preferred.

## 14. Running it

- One executable with the web page built in. It needs two folders: the
  layout's folder and the install's data folder.
- On a PC it starts from an icon, opens the browser, and has a visible Quit.
- In a container, the layout's folder and the data folder are both mounted
  from outside, so the container can be replaced without losing either. The
  data folder holds the install's secrets, so it is not put on a network share
  that other computers can read.
- **What starts with the program is a setting.** Any module can be set to
  start by itself, which is how the WiThrottle server and the hardware
  connections come up without anyone opening a screen. Dispatch-R itself can
  be set to start when the computer does.
- **One server runs one layout.** A second layout on the same computer is a
  second copy of the program with its own two folders. The railroads one
  layout models share its server. This keeps sign-ins, entry points and
  hardware connections unambiguous, and nothing in the ID scheme prevents
  lifting the limit later.

## 15. What the first pieces of work need from this

- **The read-only inventory screen** comes first. It must already respect the
  crate layout: the JMRI file reader in a stand-alone crate; equipment and
  places as a shared-model module; inventory as a feature module that lists
  it; the web page fetching its data the way the public interface later will.
  It accepts no requests at all, so it leaves out the permission check, the
  extras and IDs. It reads a folder that JMRI is still writing, so it must
  already treat a file caught mid-save as section 12 says: try again, keep the
  last good copy, never show an empty layout. Where it runs against a folder
  someone uses, that folder is given to it read-only by whatever serves the
  folder to the program (a read-only mount, file permissions or the file
  share), so "cannot change anything" does not rest on our code being right.
  It runs without sign-in, on the plain-http entry point only, and it already
  makes that entry point's three refusals: anything carrying a proxy's
  forwarding marks, anything from an address that is not local, and anything
  sent to a name or address that is not this server's own, or sent by another
  site's page. Which names and addresses count as this server's own is a
  setting that the person installing it fills in; nothing is taken from the
  request. It ships with an install guide that tells whoever runs it not to
  forward that port, and not to put a proxy or a tunnel in front of it, on
  that computer or any other. The exception ends when sign-in is built. Until
  then, anyone on that network, guests included, can see where every item is
  kept. Nothing outside may build on what it serves: things are addressed by
  JMRI's identifiers there, and that changes when permanent IDs arrive. Its
  words are already in translation files.
- **The first version that writes to a layout** builds the permission check,
  the event stream, the layout and install kinds of state, the entry points
  and sign-in for real.
- **The first version that runs a train** adds the first hardware connection,
  live state and leases, and opens the public interface to other programs,
  with API tokens. The module-contract record is written straight after it.

## What this record leaves to later records

Each of these gets a decision record of its own, written before the work that
depends on it.

| Decision | Needed before |
|---|---|
| **The inventory record.** The detailed inventory model, drawn from real JMRI folders, including what Dispatch-R writes so that JMRI reads it best, and whether a locomotive known only from the roster is also entered in JMRI's Operations list | The read-only inventory screen |
| **The storage record.** Handing the folder to JMRI and taking it back; where JMRI's user-files and roster locations lie, and what is done when a profile keeps them outside its folder; file handling, the extras layout, the write guard, catching up after JMRI, backups, passwords JMRI keeps in its own connection settings, check-out and check-in, taking a check-out back when the laptop is lost, telling a copy from the original and giving a kept copy new IDs, recovering from a save that stopped partway, profiles, connection settings and JMRI's startup list | Any code that writes to a layout's folder, apart from the early experiment that checks JMRI accepts what Dispatch-R writes. That experiment works on a copy and comes first, because its result shapes this record. |
| **The sign-in record.** Sign-in, sessions, pairing, invites, the setup code; roles, and who may see or change the layout's data; what counts as a local address, IPv6 included; what protects sign-in from outside when a password may have been typed, and overheard, on a local network | Any code that writes to a layout's folder, apart from the early experiment that checks JMRI accepts what Dispatch-R writes; and reviewed for security before Dispatch-R is opened to the internet |
| **The token record.** API tokens, and the permissions given to automations and scripts; tokens that make tokens are part of the security review before Dispatch-R is opened to the internet | The first release that runs a train, which is the first to offer the interface to other programs |
| **The hardware record.** Hardware abilities, in detail, including how each command station is told to set every train to zero without changing track power, and what is done where one cannot; which clock leads when a command station also broadcasts one; what runs on a helper machine (HW-17) and how it connects to the server. How LocoNet is written, licensed and credited is set out in [0003](0003-label-codes-layouts-and-licenses.md) | The first hardware connection |
| **The interface record.** The public interface as other programs see it: how requests, answers and conflicts are carried (including changes sent together as a group), how a request that arrives late is recognized, the event stream and catching up after a gap, and the machine-readable description that programs written in other languages work from | The first version that writes to a layout, the phone's offline queue, or the first release that offers the interface to other programs, whichever comes first |
| **The safety record.** The interlocking rules in full (HW-18) and how route locks are written down so that a restart does not release them; when a program's own route on track with no detection ends, since no dispatcher or crew reports its train clear; whether an approved flow may carry a request a person made from farther away; permissions and safety rules for trains and track power, including who may stop a train besides those whose permissions open a screen that can move a train, who hold a throttle or who may switch track power on, what holds each lease, an assistant's included, how an emergency stop is cleared and who may clear it, whether a train may be started while a connection is down, what a train running to its timetable does when the clock module is switched off, what a stop made by someone else does to the lease of whoever was driving, and how an emergency stop ending a lease applies to commands that arrive with no sender named, as over MQTT, and the order of track power and switches in changes sent together as a group | The first code that moves a train |
| **The track record.** The track model (layer 3). Signals, dispatching and automation all stand on it, so it deserves the most careful design of any record here. | The first code that moves a train |
| **The module-contract record.** The module contract, including how a module declares itself to the two shells and how its requests are described | Any module beyond inventory, the people module that sign-in needs, and what it takes to run the first train (the roster, a throttle with track power, the simulator, the first connection to real hardware); it is drawn from inventory and that connection |
| **The dispatching record.** Route reservation (within the safety record's interlocking rules, which govern route locks), signal logic, dispatching, the automation model, and the format of signal definitions and their conversion from JMRI's | Any work on signals or dispatching |
| **The operations record.** Routes, trains, building a train and its paperwork, written from a description of what JMRI does | Any work on building trains |
| **The decoder record.** Reading and writing decoders, and the format of decoder definitions and their conversion from JMRI's | Any work on decoder programming |
| **The plugin record.** How plugins load, and how much of the contract a sandbox offers | Any work on plugins |
| **The scripting record.** The script engine, how a script is allowed to run, whether the setting that lets every script run counts as the approval HW-18's allowance for a program's own route asks for, how what runs is kept to what was approved, and whether the scripting interface may use the same names and calls as JMRI's | Any work on scripting |
| **The AT Protocol record.** Record types and audiences | Any record is published |
| **The Home Assistant record.** Which kinds of thing appear there, each with a switch of its own; how an entity is identified, including a visiting thing whose home layout feeds the same Home Assistant; taking over entities that already exist | Any work on Home Assistant |
| **The show record.** Equipment that belongs to someone else: checking it in for the day, how it is addressed and shown while it visits, and how a bad-order slip gets back to its owner | The first build meant for a show |
