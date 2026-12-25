# 0009. The track model

**Status:** Accepted

## The decision

1. **Track is made of pieces joined end to end.** A piece is a length of plain
   track, a switch, a crossing, or the bridge of a turntable. Each piece lists
   the ways a train can go through it. For each way, the piece also lists
   the switch positions that the way needs.
2. **A block is a group of pieces that is watched as one.** Layouts have one
   type of block, whatever the home program has.
3. **A block is occupied, clear, or not known, or it has no detection.** A block
   that has lost its reading is never treated as a block with no detection.
4. **Detectors decide whether a block is occupied. Dispatch-R works out which
   train is there.** A guess about a train never makes a block clear.
5. **A detector that reads clear is trusted.** A layout can record that its
   detectors miss some cars, and a train then keeps the track under those cars.
6. **A block is free only if its detectors show it clear and no train is on
   it.** One answer covers both, with every reason, and everything that sends or
   routes a train uses that answer.
7. **Recording track is optional, and is done a step at a time.** Someone can
   drive a train with no track recorded at all.

This record answers the track part of these requirements: HW-15, HW-18, HW-22 to
HW-24, INV-42, UI-28, UI-30, UI-36, and UI-43. This record covers the track, the
blocks, and the trains on them. See [0008](0008-hardware-connections.md) for
what a command station or a sensor can do. See [0010](0010-train-safety.md) for
when a switch may move and when a lock ends. See
[0013](0013-track-diagrams-and-signals.md) for track diagrams and signals. See
[0014](0014-dispatching.md) for choosing routes and for dispatching.

## 1. Starting small

Each step works without the steps below it:

| Recorded so far | Added by that step |
|---|---|
| Nothing | Drive trains |
| Sensors | Show each sensor, and use it in an automation |
| Blocks, with the sensors that watch them | Show which blocks are occupied, also in [Home Assistant](https://www.home-assistant.io/) |
| Pieces and joins | Draw a track diagram, line a route from one end to the other, and follow trains |

A loop with one train needs no track recorded. The largest layouts need every
step, and can take each step one area at a time.

## 2. Pieces

- **A piece has ends, and each end joins one other end at most.** An end that
  joins nothing is either the end of the track or a place where the recorded
  track stops. The record of the end shows which of the two it is.
- **A piece lists the ways through it.** A way goes from one end of the piece to
  another. If the way needs a switch set to a position, it names the switch and
  the position. This one form covers a plain switch, a three-way switch, a slip
  switch, and a crossing.
- **The bridge of a turntable or a transfer table is a piece whose ends join one
  track at a time.** The device's position shows which track that is. The bridge
  can move while it carries a train. The whole train must be on the bridge.
- **A piece with more than one way through it holds one train at a time,** such
  as a crossing or a switch. A bridge over another track is a separate piece
  that never joins the track below.
- **The switch itself is one of the layout's devices** (0001, section 5), with
  its address, motor, and feedback. A piece names the device. One device can
  move two pieces, as at a crossover. A switch thrown by hand has a device with
  no motor, and its position is not known until a sensor or a person reports it.
- **Track is divided wherever something about it changes:** at the edge of a
  block, at a sensor that watches one spot, or where the gauge changes.
- **A piece records its gauge.** Dual-gauge track records both, and each way
  through a dual-gauge switch names the gauges that can use it (INV-42). If the
  layout models overhead wire or a third rail, a piece also records which it has
  (HW-24).
- **A piece can name the power section that feeds it.** A power section is the
  track fed by one output of one command station. Power sections show which
  trains lose power together (HW-15). They also show which command station
  reaches a locomotive standing there (0004, section 10). If Dispatch-R is not
  certain where a train is, the train counts as being on the section that lost
  power.
- **A piece can record a top speed.** Each way through the piece can record a
  lower speed of its own. For example, the diverging way through a switch can
  record a lower speed than the straight way. Nobody has to record a speed. The
  recorded speeds decide what a signal shows and how fast Dispatch-R drives a
  train ([0013](0013-track-diagrams-and-signals.md), section 4).
- **No piece is marked east or west.** A reverse loop would make any such mark
  wrong half the time. A train's direction is the end of the piece it is heading
  for.

The track is separate from any drawing of it. A track diagram is a drawing that
points at pieces, blocks, and devices by their IDs, so one stretch of track can
appear on the whole diagram and on a local panel as well. Drawing track in
layout setup makes the pieces and joins them, and nobody has to type in a list
of pieces. See [0013](0013-track-diagrams-and-signals.md), section 2, for what a
drawing holds.

## 3. Named tracks

People send a train to "Barstow 3" or "the Hatch siding", and that is rarely the
same as one block. A **named track** is a run of joined pieces with a name.

- **A named track can record the room for a train.** The room is shorter than
  the rails, because a train standing too close to a switch blocks the next
  track. HW-22 checks a train against this length.
- **A place can point at named tracks, in order of preference** (HW-23). A yard
  points at its tracks. An industry's spot points at the track beside the
  industry. Several spots can point at the same track. A place does not have to
  point at a track. [JMRI](https://www.jmri.org/) has no such link, so
  Dispatch-R never asks for one.
- **The link belongs to operations.** The track module works with no places, and
  places work with no track.

## 4. Blocks and detection

- A piece belongs to at most one block. A piece with several ways through it,
  such as a crossing, is the exception. Each way through that piece can name its
  own block. That piece is free only if all those blocks are free. A block can
  exist before its pieces are recorded. A block can record its length, which is
  the length of its rails.
- **Dispatch-R recommends a block of its own for each switch,** or for each
  group of switches that one train covers at once. A switch that shares a block
  with a siding cannot move while a train stands in the siding. Setup explains
  this and accepts either.

The devices that watch track are sensors and readers from the list of the
layout's devices:

| Type | Examples | What its report proves |
|---|---|---|
| Detector | A current detector, or an axle counter that reports occupied and clear | Something is in its block, or nothing there can be detected. |
| Spot sensor | A photocell, a reed switch | Something is at that spot now. Its silence proves nothing about the track on either side. |
| Reader | [RailCom](https://dccwiki.com/RailCom), transponding, an RFID reader | A certain locomotive or car is there. A reader never proves that track is clear. |

A detector or a reader watches one block. A spot sensor sits where two pieces
join.

A block shows one of four states:

- **Occupied.** A detector in the block reports something, or a spot sensor
  inside the block or at its edge is active.
- **Clear.** The block has at least one detector, every detector in the block
  reports clear, and no spot sensor there is active.
- **Not known.** Nothing reports the block occupied, and at least one of its
  detectors has no reading to rely on. A block starts this way. It goes back to
  "not known" when a connection is lost, or when a detector cannot measure. Some
  detectors cannot measure while track power is off. HW-18 treats the block as
  occupied.
- **No detection.** Nobody has recorded a detector for the block. If a block has
  no detection, Dispatch-R takes a person's word that the track is clear
  (HW-18). If a detector fails, its block must never change to "no detection".
  If the block did change, Dispatch-R would accept a person's word that the
  track is clear. Dispatch-R could then send a train onto occupied track. A
  block with only spot sensors or readers has no detection, but an active spot
  sensor still shows it occupied.

A block turns occupied the moment a report arrives. It turns clear only after
the reports have stayed clear for a short time, because dirty wheels make a
detector flicker. Each sensor's record holds that time.

A reader never changes the state of a block. If a reader in a block sends a
report, Dispatch-R records that a train is in that block (section 5).

## 5. Which train is where

### What is followed

Dispatch-R follows trains, and a train here is whatever moves together: a train
from operations, a locomotive on someone's throttle, or something that nobody
has named yet. The track module holds its ID and treats every type the same. For
each train it keeps the track that the train covers, the direction, and one of
these marks:

- **Confirmed:** a reader or a person identified the train there.
- **Followed:** Dispatch-R worked out the place from the last confirmed one.
- **Last known:** the place was saved before Dispatch-R restarted, or comes from
  JMRI (section 7).

Screens show the last two as less certain, and a person can correct a name with
one tap.

### How a train is followed

- **When a block turns occupied, the train came from track that leads to it.**
  Dispatch-R looks along the joined pieces for trains that could have entered.
  The search goes through track with no detection until it reaches a block with
  detection.
- **A train that is known to be standing never fits.** Something else has turned
  the block occupied, such as a locomotive put there by hand.
- **If only one train fits, it is that train.** If several fit, the switch
  positions and the direction each train is heading narrow them down.
- **If several still fit, Dispatch-R does not choose.** The block shows every
  train that it might be. Until a reader or a person settles the matter,
  Dispatch-R follows it as a train with no name. A wrong name would send a
  throttle's commands or a dispatcher's words to the wrong train.
- **If none fits, the block shows a train with no name.**
- **A switch set the wrong way does not hide a train.** If the only train that
  fits came through a switch set against it, Dispatch-R follows it and reports
  that it ran through the switch.
- **An address can belong to several locomotives,** since running two on one
  address is allowed (INV-44). A reader's report narrows the choice to those
  locomotives and no further.
- **Which way a locomotive faces is learned.** A throttle's "forward" gives a
  direction only once Dispatch-R has seen which way the train moved. After a
  reverse loop the train enters a piece at its other end, so its direction stays
  right with no special case.

### Which track a train keeps

**A clear reading is trusted.** As a train moves on, it gives up each block that
reads clear. Many detectors sense current, and detect a plain car only if its
wheels have resistors. No screen warns that a detector might miss a car.

**A train that is lifted off the track is gone from it.** If the last block of a
train reads clear and the train has turned up nowhere else, the train gives up
that block as well. The block is free, and no screen warns about it. A route
that was locked for the train ends when someone reports the train clear (0010,
section 5). If the train was heading onto track with no detection, Dispatch-R
follows it there.

**A layout can record that its detectors miss some cars.** It records whether
they detect the two ends of each train or only the locomotives, and a train can
have its own answer. Nobody is asked to record this. Once it is recorded, a
train also keeps a block that reads clear in these cases, even after its
locomotive is lifted off:

- The detectors detect both ends of the train, such as a locomotive at the front
  and a helper at the rear, and the block is between those ends.
- The detectors detect only locomotives, and the recorded lengths of the train
  and the blocks show that its cars reach the block. If a length is missing, the
  clear reading is trusted.
- The block holds cars that were reported as set out. Those cars are a train of
  their own, with no locomotive to detect.

Someone can still report the block clear (0010, section 5). If a tap or a route
needs a block that reads clear but is kept for a train, the person sees which
train it is and can report the block clear beside that reason (UI-30).

**Track with no detection stays with the train until someone reports it clear.**
A tap or a route counts as that report from anyone who may give it (0010,
section 5). If a train runs itself, a route for that train does not count as the
report that another train is clear. The train waits until the track is reported
clear ([0014](0014-dispatching.md), section 6). The track diagram shows the
train there (UI-28).

### After a restart

The detectors report again which blocks are occupied. Most detectors cannot tell
which train is there, so Dispatch-R regularly saves the track that each train
covers. It saves at once when someone reports that cars were set out. The list
is in the install's data folder (0001, section 4). After a restart those trains
are marked "last known". They keep the track they covered, and give it up by the
rule above. The saved list never decides that track is clear.

## 6. When track is free

The track module has one test of whether a block is free. Everything that lines
a route, clears a signal, issues a warrant, or picks a track uses that test.

- A block is free if it reads clear and no train covers it.
- Otherwise the answer gives every reason, such as the train that is there, a
  train whose cars reach into the block, or a lost reading. UI-30 shows the
  reasons to the dispatcher.
- For a block with no detection, the answer is that nobody can tell. The answer
  also names any train last followed there. HW-18 sets who may then report the
  block clear. A piece that belongs to no block gets this answer too. On track
  with no detection, a signal that works by itself follows the switches. If
  trains share that track by a track warrant, the signal stays at stop
  ([0013](0013-track-diagrams-and-signals.md), section 3).
- **A train never blocks itself.** The track under its cars is no reason to hold
  it. The exception is a route that leads back onto that track, such as a short
  reverse loop. A switch never moves on track that a train covers, even if the
  route is for the same train.
- Other modules add their own reasons. Operations adds cars recorded on a track
  (HW-23). 0010 adds route locks and track warrants.

**A route is a chain of ways through joined pieces.** It covers those pieces,
their blocks, and every switch that a way names, each with its position. Routes
for different trains conflict if they share a piece or a block. A route also
conflicts with another train's warrant that shares a piece or a block with it.
If two trains share track by a warrant, the warrant of one train does not
conflict with a route of the other train there ([0014](0014-dispatching.md),
section 3).

A change to the track in layout setup is refused while a locked route or a track
warrant uses the pieces, blocks, or devices it touches. If the change is to a
block's detectors or to the track in the block, the block starts as not known
again.

Following a train never changes the recorded place of a car or a locomotive.
Only a person, operations, or a tag reader does (INV-34, INV-46).

## 7. JMRI

JMRI has two types of block. Its Layout Editor panels use the [block
table](https://www.jmri.org/help/en/package/jmri/jmrit/beantable/BlockTable.shtml).
Its warrants use [occupancy
blocks](https://www.jmri.org/help/en/package/jmri/jmrit/logix/OBlockTable.shtml).
The storage module for JMRI reads both into one list:

- **An occupancy block with the same user name as a block is the same block,**
  and any other is a block of its own. Dispatch-R shows the person each pair
  that has one name and two sensors, or one sensor and two names. The person
  decides which blocks are the same. Until then, each sensor is a detector of
  its block.
- **The pieces and joins come from the Layout Editor's panels,** because only a
  panel shows the separate pieces inside a block. Panels linked by their edge
  connectors make one track. With no such panel, each occupancy block becomes
  one piece. JMRI's portals give its joins, and JMRI's paths give the ways
  through it with their switch positions. Any other block loads with no pieces.
- **A block that JMRI marks as a ghost has no detection.** JMRI's dispatcher
  works out the state of such a block itself.
- **A block can name one of JMRI's internal sensors,** which a JMRI rule may set
  from several real ones. Those rules do not run in Dispatch-R, so the block
  reads "not known" until a person names the real sensors. Those go in the
  extras, and JMRI's block keeps its internal sensor.
- **Blocks are saved in JMRI's tables,** with the name, sensor, and length.
  JMRI's panels find a block by its name. If a panel uses the block, a new name
  given in Dispatch-R is kept in the extras, and the name in JMRI stays as it
  was. JMRI's block holds one sensor. If a block has several detectors, the
  extras hold the full list, and the person is told which one JMRI uses. JMRI's
  other settings for a block are left as they are.
- **Joins between occupancy blocks are saved in JMRI's portals and paths,** with
  the switch positions of each path.
- **JMRI has a place for the pieces inside a block only in a panel,** and
  Dispatch-R does not write panels (section 17 of the
  [requirements](../REQUIREMENTS.md)). Pieces recorded or changed in Dispatch-R
  are kept in the extras. JMRI's panels keep showing the track as they were
  drawn.
- **If someone later changes a panel, portal, or path in JMRI, Dispatch-R uses
  JMRI's version of that track.** Dispatch-R shows the person what is different.
  The change waits while a locked route or a track warrant uses that track. The
  rest of the track stays as Dispatch-R has it.
- **JMRI saves the text in each block when it closes.** Dispatch-R saves the
  names of trains there as well, when it closes or hands the layout over. If
  JMRI has changed that text since, and the text names one train or locomotive,
  Dispatch-R reads it as a "last known" train. If Dispatch-R had that train
  somewhere else, the old track is given up only by the rule in section 5.
- JMRI's sections and transits describe how trains are sent. See
  [0014](0014-dispatching.md), section 8, for what Dispatch-R does with them.

TODO: describe JMRI's blocks, occupancy blocks, and panels, including the text
that JMRI saves in blocks and a block that is occupied while its sensor is
inactive, in [docs/reference](../reference/README.md). The code that reads them
is written from that description.

## 8. Size and crates

- **The work does not grow with the layout.** A change in one block looks only
  at the track that leads to it, as far as the next blocks with detection. The
  search is longest where few blocks have detection. On a layout with 1,321
  trains (ARCH-8), a move is no harder to work out than on a small one with the
  same detection. The tests load a track of that size with its trains running.
- **The track module handles one request or report at a time,** in the order in
  which they arrive (0001, section 3). Every request and report comes with the
  current time. The same reports in the same order always give the same answer,
  so a recording of a real session can be a test.
- `dispatchrr-track` holds the pieces, blocks, named tracks, and the rules in
  sections 4 to 6. It depends on the module for the layout's devices, and on
  nothing about equipment, the roster, or operations. `dispatchrr-track-server`
  carries out its requests.

Real railways describe track in a similar way, in
[RailTopoModel](https://wiki.railtopomodel.org/). RailTopoModel also covers maps
and several levels of detail. Dispatch-R has a smaller form of its own. That
form has two levels of detail. The first level is the pieces. The second level
is a simplified map that Dispatch-R works out from the pieces
([0014](0014-dispatching.md), section 7). Nobody enters the simplified map by
hand.
