# 0010. Train safety and permissions

**Status:** Accepted

## The decision

1. **Moving a train needs a permission.** Stopping a train needs no permission.
   The permission to move trains can carry limits, such as a list of locomotives
   or a top speed.
2. **Whoever drives a locomotive holds a lease on it.** Every speed command
   names its lease, and a command on a lease that has ended is refused.
3. **An emergency stop stands until someone clears it.** People can go on
   driving. Programs cannot, and have to ask for each locomotive again.
4. **A switch moves only when the track there is free,** no route holds it, and
   no track warrant covers it. The same rule covers the bridge of a turntable.
   The bridge may also move while it carries a train. The whole train must be on
   the bridge and standing still (section 5). Every request goes through the
   same check.
5. **Route locks are on disk before a train gets its route.** A restart keeps
   them.
6. **If a program loses a train that it was driving, Dispatch-R stops that train
   and every train that could reach it.** The other trains keep running.

The requirements this answers are HW-10, HW-14, HW-15, HW-17 to HW-19, HW-23,
UI-20, UI-26, UI-27, UI-31, ACC-6, ACC-10, AUTO-8, and the safety part of
section 17. It fills in section 11 of
[0004](0004-architecture-outline-continued.md).

## 1. Permissions

| Permission | Actions |
|---|---|
| Move trains | Take a locomotive, drive it, and take over one that another person holds. Start a train that runs itself. Switch track power. Start or change the fast clock, or switch its module on, while trains run by it |
| Dispatch | Hold an area, and set the switches, signals, routes, and track warrants in it |
| Work every area | The same in an area that someone else holds |
| Manage areas | Set up and change the areas |
| Stop the clock | Stop the fast clock |
| Clear a stop | Clear an emergency stop. Close the message about trains that got no stop after a crash (0001, section 4). Clear the stop that Dispatch-R makes when a program loses its train (section 3) |
| Give a train back | Let programs take a train again after a person stopped it (section 3) |
| Release a lock | Free track that a false reading holds (section 5). Confirm the layout when the locks cannot be read (section 6) |
| Program decoders | Write to a decoder |
| Confirm decoder writes | Confirm a write that the hardware cannot |
| Manage connections | Connect and disconnect command stations and helper machines |

- A person who holds every permission has them all. Whoever holds one can give
  it to a sign-in, a role, or a token (0011, section 4).
- **The permission to move trains can carry limits:** which locomotives, a top
  speed, and an end time. Whoever gives a limited permission chooses whether it
  includes track power and the clock. If someone turns on track power or starts
  the clock, any train on the layout could start to move. At first, a new
  limited permission does not include track power or the clock. A guest's
  permission always lists the locomotives (ACC-10).
- **The permission to give a train back comes with a person's permission to move
  trains.** It has the same list of locomotives and the same end time. A
  program has it only if someone gives it to that program separately.
- **A speed above the limit is carried out at the limit.** The throttle shows
  the speed that was sent.
- When a guest's time runs out, the guest's trains stop. The guest can still
  send a stop from that throttle.
- The check runs on every command, not only when a locomotive is taken.
- **When someone loses the permission to drive, the lease ends and the train
  stops,** even if no further command comes. See 0004, section 11, for which
  trains stop with it.

## 2. Leases

- **A locomotive has at most one lease.** A consist is taken as a whole, so one
  lease covers all its locomotives.
- A lease on a locomotive that a handheld throttle takes over ends quietly
  (0001, section 4).
- **If someone changes the DCC address of a locomotive that has a lease, the
  throttle stays on the old address.** Until the lease ends, every command goes
  to the old address. Every stop goes there until the train has been seen at
  zero, even if the lease has already ended. Until then, a decoder write that
  reaches the old address counts as a write to this locomotive (section 7). If
  another throttle takes the locomotive over, that throttle uses the old address
  too. The throttle offers to take the locomotive at its new address. If the
  driver accepts, Dispatch-R first sends a stop to the old address.
- **If someone deletes a locomotive that has a lease, the lease goes on.** The
  throttle can still drive the locomotive until the lease ends. Every stop still
  goes to the address that the locomotive had.
- **A locomotive that has a lease holds the address that its throttle uses.**
  Every other locomotive with that address shows the same holder (UI-26). If the
  lease ends while the train is moving, the locomotive holds the address until
  the train has been seen at zero. To drive at that address, a driver first has
  to take over the locomotive that holds the address (0004, section 11).
- **A lease lasts as long as its holder can be reached:**

| Holder | The lease lasts while |
|---|---|
| A throttle page | the page keeps its connection to the server open, and its game controller, if it uses one, stays connected |
| A throttle app | the app keeps its connection open. If the app has turned its heartbeat on, the heartbeat also has to keep coming |
| A program with a token of its own | it holds the event stream open, or renews the lease every few seconds |
| A flow or a script | its token is good, and the link it works through is up. A script that Dispatch-R runs also loses its lease when it fails |
| An assistant | the assistant interface is running, and its token is good |
| A train that Dispatch-R runs by itself | the run has not ended, and whoever started the run may still move the train ([0014](0014-dispatching.md), section 6) |
| Anything that sends through [MQTT](https://mqtt.org/) or [Home Assistant](https://www.home-assistant.io/) | that link is up |

- **A holder that is silent for ten seconds has dropped off.** An app that has
  not turned its heartbeat on may stay silent for longer, because the driver may
  leave the speed alone. Dispatch-R checks by itself that the phone is still on
  the network, and ten seconds without an answer to that check also counts as
  dropped off. See 0004, section 11, for which trains stop when a holder drops
  off.
- **A command that comes over a shared link names no sender.** The link itself
  is the requester, with the permissions of its token, and counts as a program.
  Its first speed command for a free locomotive also takes the locomotive.
- **If a script that Dispatch-R runs fails, its lease ends.** The lease also
  ends if the script engine crashes. If a script finishes without an error, it
  keeps its lease, and a train that it sent off keeps running (0004, section
  11). If a script hangs, it keeps its lease.

TODO: try the ten seconds with real phones. A phone that locks its screen or
changes from one Wi-Fi point to another must not stop a train by mistake, and a
train must not run for long with nobody holding it.

## 3. Stopping

### The emergency stop

The server shell does these things in order. None of them waits for the layout's
task or for a disk.

1. It checks that the stop comes from a valid source (0001, section 1).
2. In one step, it raises the stop count and ends every lease that a program
   holds. Every movement command that was checked before the stop is now
   refused.
3. It sends the stop to every connection at once. See
   [0008](0008-hardware-connections.md), section 3, for what each one sends.
4. It announces the stop to every screen, automation, and integration.
5. It writes down that a stop is standing.

- **A person keeps their lease, at speed zero.** A command that the person gave
  before they could see the stop is refused too. A throttle page sends the count
  of the last stop it has shown, and an adapter does the same for a throttle
  app. Moving the throttle after that moves the train.
- **The mark that a stop is standing is kept with the list of trains being
  driven** (0001, section 4). A restart does not clear the stop.
- **Until the stop is cleared, a program cannot switch track power on.** A
  person can.
- After an emergency stop, a link that names no sender has to ask for each
  locomotive before it can send a speed. A speed command alone no longer takes
  one. The rule is the same for a locomotive that someone else stopped while the
  link held it.

### Clearing a stop

- A person or a program with the permission clears an emergency stop by sending
  a request that names it. If another emergency stop has been made since,
  nothing is cleared.
- The answer lists every connection that has not confirmed the stop. Such a
  connection still gets its stop when it comes back. The stop that Dispatch-R
  makes after a crash has a time limit (0001, section 4).
- Clearing starts nothing. It lets programs ask for locomotives again. After a
  crash, programs may have to wait for more than that (0001, section 4).

### A stop for one train

- Any valid source can stop a train. Every speed command for that train that was
  given before the stop is refused.
- Whoever holds the train can stop it and start it again on the same lease.
- **If someone else stops a train that a person holds,** the person keeps the
  lease at speed zero, and is told who stopped the train. A command that the
  person gave before they could see the stop is refused too. A throttle page
  shows each stop of its train. When the page sends a speed, it also sends the
  ID of the newest stop that it has shown. An adapter does the same for a
  throttle app. If Dispatch-R stops the train by itself, a speed that the person
  gave before they could see that stop is refused as well.
- **If someone else stops a train that a program holds,** every later speed
  command from the program is refused. The program's lease ends once the train
  has stopped. No other train stops, because this one is already standing.
- **If a person stops a train that a program holds or was the last to drive,
  programs wait until someone with the permission gives the train back.** Until
  then, every program that asks for the train or sends it a speed is refused.
  The wait goes on through a restart, and after an emergency stop is cleared.
  Dispatch-R keeps the wait with the list of trains being driven (0001, section
  4).
- A stop through an assistant, or over a link that names no sender, counts as a
  person's. A person may have asked the assistant for the stop, or pressed a
  button at the other end of the link. If the assistant or the link holds the
  train, Dispatch-R cannot tell who asked for the stop. The stop then counts as
  the holder's, and programs do not wait.
- If another program stops the train, the first program can ask for the
  locomotive again right away.

TODO: decide how an adapter finds out what a throttle app has shown. If the app
does not report it, a speed that was already on its way could start the train
again after a stop.

### When a program loses its train

A program can lose its hold on a train that it is driving (0004, section 11).
The program's train may then stop where nobody can see it. Dispatch-R stops the
program's train. Dispatch-R also stops every other train that could reach the
program's train. If Dispatch-R runs a train by itself and the train passes the
end of its route, the train counts as lost too ([0014](0014-dispatching.md),
section 6).

- **A piece of track is connected to another piece if a train could get from one
  to the other.** The way the switches are set makes no difference. If two lines
  cross at grade, Dispatch-R treats the two lines as connected. Trains on those
  lines can hit each other at the crossing. A turntable connects every track
  that its bridge can reach. See [0009](0009-track-model.md), section 2, for how
  pieces of track join. Dispatch-R starts at the program's train and follows the
  track in every direction. The rest of this section calls that track "the
  connected track".
- **Dispatch-R stops every train on the connected track.** If Dispatch-R can
  tell that a train is somewhere else on the layout, that train keeps running.
  Dispatch-R marks a train "confirmed" or "followed" when Dispatch-R can tell
  where the train is. See [0009](0009-track-model.md), section 5, for what those
  two words mean. If Dispatch-R cannot tell where a train is, Dispatch-R stops
  that train too.
- **Dispatch-R makes the emergency stop in each of these cases:**
  - Dispatch-R cannot tell where the program's train is.
  - Someone has recorded only part of the connected track
    ([0009](0009-track-model.md), section 2). Nobody can tell what lies beyond
    the recorded part.
  - A block on the connected track has no detector.
  - A detector on the connected track has stopped reporting.
  - Part of the connected track does not belong to any block.
  - Dispatch-R cannot tell what is in an occupied block on the connected track.
    Dispatch-R needs an address to stop a train. If a block holds only cars that
    someone reported as set out, Dispatch-R can tell what is in that block
    ([0009](0009-track-model.md), section 5).
- **Dispatch-R sends a separate stop to each train on the connected track.** See
  "A stop for one train" above for how that stop works. If a person was driving
  the train, the person keeps the lease and the speed goes to zero. The throttle
  shows why the train stopped. If a program holds the train, the program loses
  its lease. Track power stays as it was.
- **This stop stays in force until someone clears it.** A person or a program
  clears this stop by sending a request that names the stop. Anyone who may
  clear an emergency stop may clear this stop too. If several of these stops are
  in force, someone has to clear each one. Clearing one stop leaves the others
  in force. Until someone clears the stop, Dispatch-R refuses a program that
  asks for a locomotive on the connected track. If a program asks for a
  locomotive and Dispatch-R cannot tell where that locomotive is, Dispatch-R
  refuses the program too.
- **The server shell keeps a mark for this stop beside the list of trains being
  driven** (0001, section 4). The mark stays there until someone clears the
  stop. A restart does not clear the stop.
- **The stop is announced to every screen, automation, and integration.** The
  announcement names the program's train and every other train that was stopped.
- **The server shell sends this stop without waiting for the layout's task or
  for a disk.** To choose which trains to stop, the server shell needs two facts
  about each train:
  - which other trains could reach that train;
  - whether Dispatch-R has to make the emergency stop if a program loses that
    train.

  The track module sends both facts to the server shell ahead of time. The track
  module sends a fact again whenever the fact changes. When a program loses its
  train, the server shell already has both facts. If the server shell does not
  yet have both facts for a train, the server shell acts as if Dispatch-R cannot
  tell where that train is.

### What happens when a program stops working

A program can crash, restart, or lose its network. This table shows what happens
to a train that the program was driving:

| What was driving the train | What Dispatch-R does |
|---|---|
| Home Assistant itself, connected straight to Dispatch-R | Dispatch-R stops that train and every train that could reach it |
| A program with a token of its own | Once the program has been silent for ten seconds, Dispatch-R stops that train and every train that could reach it |
| A flow, a script, or Home Assistant, through an MQTT broker that also went down | Dispatch-R stops that train and every train that could reach it |
| A flow, a script, or Home Assistant, through an MQTT broker that is still up | Dispatch-R cannot tell that the program stopped. The train keeps its last speed. If someone has set a time limit for the MQTT connection, Dispatch-R stops that train and every train that could reach it when the time runs out |
| One automation in Home Assistant, while Home Assistant stays connected straight to Dispatch-R | Dispatch-R cannot tell that the automation stopped. The train keeps its last speed. If someone has set a time limit for the Home Assistant connection, Dispatch-R stops that train and every train that could reach it when the time runs out |
| A script that Dispatch-R runs, if the script failed or the script engine crashed | Dispatch-R stops that train and every train that could reach it |
| A script that Dispatch-R runs, if the script hangs | Dispatch-R cannot tell that the script hangs. The train keeps its last speed |
| An assistant whose conversation has ended | The train keeps its last speed (0004, section 11). If someone has set a time limit for the assistant interface, Dispatch-R stops that train and every train that could reach it when the time runs out |
| Dispatch-R, which was sending the train to a place that a program chose | The train goes on to the place it was sent to ([0014](0014-dispatching.md), section 6) |

A program may stop working because a connection was lost. If trains depend on
that connection, Dispatch-R makes the emergency stop too (0008, section 4).

TODO: notice when Home Assistant stops but the broker keeps running. Home
Assistant can have the broker send out the word `offline` when Home Assistant
stops. If an adapter watches for this word, it can stop the train even if nobody
has set a time limit. Without that, the train runs on with nobody at the
controls.

## 4. Starting trains and switching power

- **A person may drive while a connection is lost,** through the connections
  that are up. The lost connection stays on every screen. A train that runs
  itself does not enter track that reports through the lost connection, because
  that track counts as occupied.
- **A train that is running to its timetable when the fast clock is switched off
  goes on to its next stop and waits there.** Someone then sends it on.
- **When changes are sent together, track power comes on first,** because many
  switch machines get their power from the track. Every locomotive is set to
  zero before that (0008, section 3). The switches move next, then the signals
  change, and trains start last. If a step fails, the steps after it are not
  sent.
- **A staged change that is more than five minutes old is shown again** before
  it is sent, and the person confirms it. The layout may have changed since
  then.

## 5. Interlocking

These rules hold for every switch, turntable, and signal that Dispatch-R
controls. A block is free, or not free with a reason. A block that has lost its
reading is not free. A block with no detection is a case of its own. See
[0009](0009-track-model.md) for what a block and a route are.

### When a switch may move

A switch moves only if:

- the blocks over it are free;
- no route holds it, or the route is being set for the same request;
- no track warrant in force covers it, or the request comes from the crew that
  holds the warrant or from a crew that shares that track
  ([0014](0014-dispatching.md), section 4);
- the requester holds its area or may work in it (UI-27).

A switch that is on no track diagram has no block, so it counts as track with no
detection.

### When a turntable may move

The bridge of a turntable or a transfer table follows the rules for a switch.
The bridge may also move while it carries a train. The whole train must be on
the bridge and standing still ([0009](0009-track-model.md), section 2). If the
bridge is occupied and Dispatch-R cannot tell whether the whole train is on it,
someone allowed to dispatch has to confirm that first.

A decoder with momentum keeps a locomotive rolling after the command station
reports a speed of zero. A train on the bridge counts as standing still only if:

- its measured speed is zero; or
- its decoder has had time to stop it since the reported speed reached zero.
  Dispatch-R works out that time from the momentum settings on record, starting
  at full speed.

If a speed above zero is reported or measured, the bridge does not move. If
Dispatch-R cannot tell from either speed that the train is standing still,
someone allowed to dispatch has to confirm it. The person who asks for the move
may be the one who confirms it.

### Track with no detection

| Who asks | What happens |
|---|---|
| A person | The request counts as their word that the track is clear |
| A flow or a script that is approved | It goes ahead |
| Another program | It goes ahead if the layout's setup lets that program act there |

A person or a program can send a train to a yard without naming a track.
Dispatch-R then picks the track (HW-23). If that track has no detection, the
train waits until someone allowed to dispatch confirms that the track is clear.

If a camera shows the track, the live picture appears beside the Confirm button.
If the pictures stop arriving, the screen shows when the last picture arrived.

On track with no detection, a signal that works by itself follows the switches.
If trains share that track by a track warrant, the signal stays at stop
([0013](0013-track-diagrams-and-signals.md), section 3).

### Routes and signals

1. A route is given only if every block in it is free, every switch in it may
   move, and no conflicting or opposing route or track warrant is in force.
2. The lock is written to disk.
3. The switches move, and each one is confirmed.
4. The signal clears.

See [0014](0014-dispatching.md), section 3, for how Dispatch-R finds a route.
That section also covers conflicting and opposing routes.

- **If a step fails, the signal stays at stop.** The switches stay where they
  are, and the requester is told which step failed. The route then counts as
  canceled.
- **Setting a signal to stop is always allowed.** Dispatch-R also sets a signal
  to stop by itself when something changes in the route it protects.
- **Each block and its switches are released once the train is clear of them.**
  The block must have been occupied, the next block must be occupied, and the
  train must have left the block. A block that only flickers releases nothing.
- **A route that no train has entered can be canceled.** The signal goes to stop
  first. If no train has entered 30 seconds later, the lock is released. If a
  train has entered, the route stays locked and is released as the train clears
  it. The layout's setup can make the 30 seconds longer or shorter.
- **On track with no detection, a route ends when someone reports the train
  clear,** even a route that was canceled. The report comes from the dispatcher,
  the crew, or the program that made the route. If the program loses its lease
  first, only the dispatcher or the crew can report the train clear.
- **A train that is lifted off a route on track with detection leaves the route
  locked,** because a stalled locomotive looks the same. Once the route's blocks
  read clear, the dispatcher or the crew can report the train clear. That report
  ends the route. The same report frees a block that reads clear but is kept for
  a train ([0009](0009-track-model.md), section 5).
- **Someone with the permission to release a lock can free track that a false
  reading holds.** The track is free for one change or two minutes, whichever
  ends first. The history keeps the name of the person.

### What a module may do by itself

A module may change signals and lock or release routes by itself. It moves a
switch or the bridge of a turntable only as part of a route that someone asked
for. Anything that moves a switch on its own account runs as an automation, with
someone's permissions behind it.

## 6. Locks and warrants after a restart

- Locks are kept in the install's data folder. A lock holds the IDs of its
  route, its train, its requester, and the blocks and switches that are still
  locked.
- They are read before any connection accepts a request. A block that came free
  while Dispatch-R was off is not released by that alone. The lock ends when the
  dispatcher or the crew reports the train clear. If detection shows that the
  train has moved on, the lock ends too.
- If a lock cannot be written, the route is not given. If the locks cannot be
  read, every switch stays locked until someone with the permission to release a
  lock confirms that the layout is as the diagram shows it.
- A track warrant is part of the layout and is saved with it. It holds its track
  from the moment it is issued, through any restart.

## 7. Decoder writes on the main

A write on the main reaches every decoder on that address (HW-19).

- **If another person or program holds a locomotive on that address, every write
  is refused.**
- **While the locomotive is moving, these writes are refused as well,** because
  each could take it out of the reach of its throttle:

| CV | Purpose |
|---|---|
| 1, 17, and 18 | the address |
| 19 and 20 | the consist address |
| 29 | the direction, the speed steps, and which address is used |
| 8 | many makers use a write here to reset the decoder |
| any other CV that the decoder's definition marks | a reset or an address |

- After a write that changes the address, the throttle offers to take the
  locomotive at its new address.

## 8. At both ends of the size range

- **A circle of track with one person:** that person holds every permission.
  With no track diagram, a tap on a switch moves it.
- **The largest layouts** (ARCH-8): a stop goes to every command station at
  once. Routes are checked one at a time, in memory, and only the lock waits for
  a disk. Areas split the work among as many dispatchers as the layout needs.
