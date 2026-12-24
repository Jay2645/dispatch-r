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
   no track warrant covers it. Every request goes through the same check.
5. **Route locks are on disk before a train gets its route.** A restart keeps
   them.

The requirements this answers are HW-10, HW-14, HW-15, HW-17 to HW-19, UI-20,
UI-26, UI-27, UI-31, ACC-6, ACC-10, AUTO-8, and the safety part of section 17.
It fills in section 11 of [0004](0004-architecture-outline-continued.md).

## 1. Permissions

| Permission | Actions |
|---|---|
| Move trains | Take a locomotive, drive it, and take over one that another person holds. Start a train that runs itself. Switch track power. Start or change the fast clock, or switch its module on, while trains run by it |
| Dispatch | Hold an area, and set the switches, signals, routes, and track warrants in it |
| Work every area | The same in an area that someone else holds |
| Manage areas | Set up and change the areas |
| Stop the clock | Stop the fast clock |
| Clear a stop | Clear an emergency stop |
| Give a train back | Let programs take a train again after a person stopped it (section 3) |
| Release a lock | Free track that a false reading holds (section 5). Confirm the layout when the locks cannot be read (section 6) |
| Program decoders | Write to a decoder |
| Confirm decoder writes | Confirm a write that the hardware cannot |
| Manage connections | Connect and disconnect command stations and helper machines |

- The install's owner has them all, and can give each one to a person, a role,
  or a token.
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
- **A lease lasts as long as its holder can be reached:**

| Holder | The lease lasts while |
|---|---|
| A throttle page | the page keeps its connection to the server open, and its game controller, if it uses one, stays connected |
| A throttle app | the app keeps its connection open. If the app has turned its heartbeat on, the heartbeat also has to keep coming |
| A program with a token of its own | it holds the event stream open, or renews the lease every few seconds |
| A flow or a script | its token is good, and the link it works through is up |
| An assistant | the assistant interface is running, and its token is good |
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

- A person or a program with the permission clears a stop by sending a request
  that names it. If another stop has been made since, nothing is cleared.
- The answer lists every connection that has not confirmed the stop. Such a
  connection still gets its stop when it comes back.
- Clearing starts nothing. It lets programs ask for locomotives again.

### A stop for one train

- Any valid source can stop a train. Every speed command for that train that was
  given before the stop is refused.
- Whoever holds the train can stop it and start it again on the same lease.
- **If someone else stops a train that a person holds,** the person keeps the
  lease at speed zero, and is told who stopped the train.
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
- no track warrant in force covers it, or the crew that holds the warrant is
  asking;
- the requester holds its area or may work in it (UI-27).

A switch that is on no track diagram has no block, so it counts as track with no
detection.

### When a turntable may move

The bridge of a turntable or a transfer table follows the rules for a switch. It
may also move with a train on it, if the whole train is on the bridge and is
standing still ([0009](0009-track-model.md), section 2). If the bridge is
occupied and Dispatch-R cannot tell whether the whole train is on it, someone on
the local network has to confirm that first.

### Track with no detection

| Who asks | What happens |
|---|---|
| A person on the local network | The request counts as their word that the track is clear |
| A person farther away | It waits until someone on the local network confirms |
| A flow or a script that is approved | It goes ahead |
| Another program | It goes ahead if the layout's setup lets that program act there |

An approved flow may also act on a request that a person made from farther away.
Whoever approved the flow accepted what it does.

### Routes and signals

1. A route is given only if every block in it is free, every switch in it may
   move, and no conflicting or opposing route or track warrant is in force.
2. The lock is written to disk.
3. The switches move, and each one is confirmed.
4. The signal clears.

- **If a step fails, the signal stays at stop.** The switches stay where they
  are, and the requester is told which step failed.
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
  the crew, or the program that made the route, and has to be sent from the
  local network. If the program loses its lease first, only the dispatcher or
  the crew can report the train clear.
- **A train that is lifted off a route on track with detection leaves the route
  locked,** because a stalled locomotive looks the same. Once the route's blocks
  read clear, the dispatcher or the crew can report the train clear from the
  local network, and the route ends. The same report frees a block that reads
  clear but is kept for a train ([0009](0009-track-model.md), section 5).
- **Someone with the permission to release a lock can free track that a false
  reading holds.** The request has to come from the local network. The track is
  free for one change or two minutes, whichever ends first. The history keeps
  the name of the person.

### What a module may do by itself

A module may change signals and lock or release routes by itself. It moves a
switch only as part of a route that someone asked for. Anything that moves a
switch on its own account runs as an automation, with someone's permissions
behind it.

## 6. Locks and warrants after a restart

- Locks are kept in the install's data folder. A lock holds the IDs of its
  route, its train, its requester, and the blocks and switches that are still
  locked.
- They are read before any connection accepts a request. A block that came free
  while Dispatch-R was off is not released by that alone. The lock stays until
  the dispatcher or the crew reports the train clear from the local network, or
  the train is seen to move on.
- If a lock cannot be written, the route is not given. If the locks cannot be
  read, every switch stays locked until someone with the permission to release a
  lock confirms, from the local network, that the layout is as the diagram shows
  it.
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

- **A circle of track with one person:** the install's owner holds every
  permission. With no track diagram, a tap on a switch moves it.
- **The largest layouts** (ARCH-8): a stop goes to every command station at
  once. Routes are checked one at a time, in memory, and only the lock waits for
  a disk. Areas split the work among as many dispatchers as the layout needs.
