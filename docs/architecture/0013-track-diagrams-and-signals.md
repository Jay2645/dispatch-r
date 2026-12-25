# 0013. Track diagrams and signals

**Status:** Accepted

## The decision

1. **A track diagram is a drawing on a grid.** The diagram records only where
   each piece of track goes on the grid.
2. **A signal stands at one end of a piece of track and faces one way.** The
   signal applies to each train that enters the piece through that end.
3. **A signal either works by itself or is worked by a dispatcher.** A new
   signal works by itself.
4. **A signal lets a train pass only over track that is lined and free.** If a
   fact that the signal needs is missing, the signal shows stop. On track with
   no detection, a signal that works by itself follows the switches. If trains
   share that track by a track warrant, the signal stays at stop.
5. **Dispatch-R works out what a crew has to learn at a signal, and then picks
   the aspect with that meaning.** A crew learns how fast the train may pass the
   signal. A crew also learns what to expect at the next signal.
6. **A signal definition is a set of files in a format of its own.** A
   stand-alone crate reads the files. Dispatch-R ships definitions that are
   converted from [JMRI](https://www.jmri.org/)'s, with credit.

The requirements this answers are HW-18, HW-25, UI-28, UI-36, UI-43, and JMRI-6.
See [0009](0009-track-model.md) for pieces, blocks, and the test of whether a
block is free. See [0010](0010-train-safety.md) for route locks. See
[0014](0014-dispatching.md) for routes, areas, and trains that run themselves.

## 1. Starting small

Each step works without the steps below it:

| Recorded so far | Added by that step |
|---|---|
| A signal with its address | A person or an automation sets the signal by hand |
| The place of the signal on the track | The signal follows the switches and the routes |
| Detection on that track | The signal follows the trains |
| A signal definition for the railroad | The signal shows that railroad's aspects |

A layout needs no signals. A layout with signals needs no dispatcher.

## 2. Track diagrams

- **A layout has any number of diagrams.** A dispatcher's diagram of an area, a
  local panel for one place, and the plan in layout setup are all diagrams. One
  piece of track can appear on several of them.
- **A diagram is schematic.** The track is straightened out, like the track on
  the diagram above a dispatcher's desk. A diagram is not drawn to scale.
- **Each end of a piece gets a point on the grid.** Each way through the piece
  is drawn as a line from one end of the piece to another. The line can bend at
  other points of the grid. Points and lines are enough to draw plain track, a
  switch, a crossing, and the bridge of a turntable.
- **A diagram can also place a name or a device.** A name belongs to a named
  track, a place, or a block. A device is one of the layout's devices that is
  not track, such as a light or a camera. Each name and each device has a point
  on the grid.
- **Nobody places a switch or a signal on a diagram.** A switch is drawn where
  its piece is. A signal is drawn beside the end where the signal stands.
- **Dispatch-R works out everything else that a diagram shows:** the trains, the
  state of each block, and the keys for the tracks of a yard (UI-43). If track
  continues on another diagram, Dispatch-R shows the name of the place that the
  track leads to (UI-28).
- **A change to a diagram never changes the track.** If someone removes a piece
  from a diagram, the track stays as it was. Deleting the piece itself is a
  separate step in layout setup.
- **A diagram is never the only way to reach something.** Every screen that
  shows a diagram also lets a person move along the track from one piece to the
  next with a keyboard or a screen reader. The person meets each switch, signal,
  and train in the order of the track.

A grid was chosen for three reasons. Every point can be reached with the arrow
keys, so nobody has to drag anything. If two lines end at the same point, the
two lines are joined. On a phone, each cell of the grid can be drawn large
enough to tap with a finger.

Diagrams are kept in the extras ([0006](0006-reading-and-saving-a-layout.md),
section 3), beside the pieces.

### A plan that comes from another program

- **A plan drawn to scale is fitted to the grid.** Dispatch-R keeps the shape of
  the plan and moves each end to the nearest point of the grid. The grid is made
  fine enough that no two ends land on one point. A curve becomes a line with
  bends. The person can then straighten the diagram.
- [AnyRail](https://www.anyrail.com/) plans arrive this way through the
  [Open Model Railroad Interchange Format](https://www.omrif.com/) (HW-25).
- The panels of JMRI's Layout Editor arrive this way too (section 6).

## 3. Signals on the track

A signal is one of the layout's devices ([0001](0001-architecture-outline.md),
section 5). The record of a signal (UI-36) holds:

- the addresses that work the signal's hardware, if the signal has hardware;
- the type of the signal, from a signal definition (section 5);
- the end of the piece where the signal stands;
- whether the signal works by itself or is worked by a dispatcher.

**A signal does not need hardware.** If a signal has no address, the signal
still shows on the diagrams. A train that runs itself still follows that signal.

**A signal does not need a place on the track.** If a signal has no place, a
person or an automation sets the aspect of the signal.

### The track that a signal protects

The track that a signal protects starts at the signal. The protected track
follows the way that the switches are set for. The protected track ends at the
next signal that applies to a train coming from the first signal.

- If the rails end before another signal, the end of the rails counts as a
  signal at stop.
- If the recorded track stops before another signal
  ([0009](0009-track-model.md), section 2), nobody can tell what lies beyond.
  The signal shows stop.
- If the track comes back to the signal itself, the signal ahead counts as
  showing stop.

### When a signal lets a train pass

A signal lets a train pass only if every statement in this list is true:

- The switches are lined from the signal to the end of the protected track. Each
  of those switches has been confirmed in position, or counts as lined under
  HW-18.
- Every block on the protected track is free ([0009](0009-track-model.md),
  section 6).
- No locked route holds any of the protected track. A locked route that passes
  the signal itself does not keep the signal at stop.
- No track warrant holds any of the protected track. The warrant of the train at
  the signal does not keep the signal at stop. If other trains share that track
  with the train at the signal, the warrants of those trains do not count as
  holding that track ([0014](0014-dispatching.md), section 4).
- If the train at the signal shares a protected block with another train, that
  block has detection.
- No other train is coming the other way on track where two trains cannot pass.
  A train that holds a route or a track warrant in the other direction counts as
  coming the other way ([0014](0014-dispatching.md), section 3). This statement
  applies to trains that share track too. If a train that shares track holds no
  warrant of its own there, that train counts as holding a warrant in both
  directions ([0014](0014-dispatching.md), section 4).
- Nobody is holding the signal at stop.
- If a dispatcher works the signal, a locked route passes the signal.

If any statement in the list stops being true, the signal goes to stop at once.
A train that passes the signal occupies the first block, so the signal goes to
stop behind the train.

### Track with no detection

Many layouts have signals and no detection.

- **On a block with no detection, a signal that works by itself follows the
  switches.** That block counts as free for the signal. Every block with
  detection on the same track still has to be free. If trains share that block
  by a track warrant, the signal stays at stop ([0014](0014-dispatching.md),
  section 4).
- **Nothing reports a train on track with no detection.** A signal that works by
  itself stays clear there while a train passes.
- **A piece that belongs to no block counts as a block with no detection.**
- **A block that has lost its reading is not free.** A signal over that block
  shows stop ([0009](0009-track-model.md), section 4).
- **If a dispatcher works a signal over track with no detection, the signal
  clears once a route is locked past the signal.** The route counts as the
  requester's word that the track is clear ([0010](0010-train-safety.md),
  section 5). If trains share that track by a track warrant, the signal stays at
  stop ([0014](0014-dispatching.md), section 4).

### Who works a signal

| | Works by itself | Worked by a dispatcher |
|---|---|---|
| Clears | whenever the list above allows | when a route is locked past the signal, and the list above allows |
| After a train has passed | clears again once the track is free | stays at stop until the next route |
| Locks | nothing | the route, by the rules in [0010](0010-train-safety.md), section 5 |

- **A new signal works by itself.**
- **While nobody holds an area, every signal in the area works by itself.** A
  person can set up a signal for a dispatcher to work. Until someone takes the
  area, that signal works by itself ([0014](0014-dispatching.md), section 2).
- **Anyone who may work the area can let a signal work by itself.** Later,
  anyone who may work the area can take the signal back. Trains can keep running
  during the change. A dispatcher who expects train after train on one route
  lets the signals on the route work by themselves. A real dispatcher does the
  same by fleeting a signal.
- **Anyone who may work the area can hold a signal at stop.** A held signal
  stays at stop until someone who may work the area lets the signal go
  ([0010](0010-train-safety.md), section 5). If Dispatch-R restarts, the signal
  still shows stop. Dispatch-R saves a list of the held signals in the install's
  data folder ([0001](0001-architecture-outline.md), section 4).
- **A signal that works by itself locks nothing.** A train may already have
  passed the signal. If the track at a switch ahead of that train is free,
  someone can still move the switch. A locked route keeps that switch in place.
- **Signals that work by themselves keep a train out of a block that another
  train occupies.** Trains can still enter a stretch of single track from both
  ends at about the same time. If the stretch has a signal between its two ends,
  each train then stops at a signal and faces the other train. If the stretch is
  one block, the two trains meet inside that block. The crews have to stop the
  trains. If the two trains run on routes, Dispatch-R refuses the second route
  ([0014](0014-dispatching.md), section 3).

The signals module changes a signal without a request from anyone. See
[0001](0001-architecture-outline.md), section 1, for the rules on what a module
does by itself.

## 4. Aspects

An aspect is what a signal shows. Railroads differ in what their aspects look
like. Railroads agree closely on what a crew has to learn from an aspect.
Dispatch-R works out what the crew has to learn, and then picks an aspect with
that meaning.

For each signal, Dispatch-R works out three facts:

| Fact | Source |
|---|---|
| Whether a train may pass | The list in section 3 |
| The top speed on the track that the signal protects | The lowest speed recorded for a piece on that track, or for a way through a piece ([0009](0009-track-model.md), section 2) |
| What the next signal shows | The aspect of the signal at the end of that track |

- **Dispatch-R picks the least restrictive aspect that fits the three facts.**
  Dispatch-R looks only at the aspects that the type of signal can show. A
  definition lists its aspects in order, from the most restrictive to the least.
  The same facts always give the same aspect.
- **Dispatch-R skips each aspect that does not fit the facts:**
  - If a statement in the list in section 3 is false, Dispatch-R skips every
    aspect that lets a train pass.
  - Dispatch-R skips an aspect that lets a train go faster than the top speed on
    the protected track. If every aspect that lets a train pass is too fast for
    that track, Dispatch-R finds the lowest speed that those aspects allow.
    Dispatch-R then skips only the aspects that are faster than that speed.
  - The definition gives each aspect a limit. The limit is the most restrictive
    aspect that the next signal may show. The definition that ships with
    Dispatch-R has three aspects: stop, approach, and clear. If the next signal
    shows approach or clear, this signal may show clear. If the next signal
    shows stop, Dispatch-R skips clear.
- **Some railroads signal by route.** Their aspects tell a crew whether the
  route is the straight one or a diverging one. On such a railroad, an aspect
  fits only if the route matches. A route is diverging if a switch on it is set
  away from its normal position (UI-36).
- **If Dispatch-R cannot work out whether a train may pass, the signal shows its
  most restrictive aspect.** If Dispatch-R cannot work out what the next signal
  shows, this signal shows its most restrictive aspect too.
- **No speed has to be recorded.** Track with no recorded speed counts as full
  speed. A diverging route with no recorded speed counts as the speed that the
  definition gives for a diverging route.
- **A change reaches only a few signals.** If a block changes, Dispatch-R
  updates each signal that protects the block. If one of those signals changes
  its aspect, Dispatch-R updates the signals that a train passes just before
  that signal. Dispatch-R stops at a signal whose aspect stays the same.

Every aspect has a name, and a screen always gives the name as well as the
colors.

Some railroads have a call-on, which is an aspect that lets a train onto
occupied track. Dispatch-R has no call-on. To let a train onto occupied track,
the dispatcher gives the crew permission to pass the signal at stop. A real
dispatcher does the same. If a track warrant lets the crew share that track with
the train that is already there, the warrant gives the crew the same permission
([0014](0014-dispatching.md), section 4). A train that runs itself never enters
occupied track. Dispatch-R cannot see what stands there
([0014](0014-dispatching.md), section 6).

TODO: let a dispatcher give a train a route onto track that is occupied, or onto
track whose reading is lost. The signal for that route shows no more than
restricted speed. Real railroads allow that move for a helper, for switching,
and past a failed detector. Today the signal stays at stop. Dispatch-R does not
lock the switches ahead of the train.

## 5. Signal definitions

A signal definition holds the rules of one railroad at one time, such as the
1946 rules of the Association of American Railroads.

| Part | Contents |
|---|---|
| The speeds | The named speeds in the rules, in order from the lowest to the highest. Each name has a speed limit. The speed to use for a diverging route if nobody recorded a speed |
| The aspects | A key for each aspect, in order from the most restrictive to the least. For each aspect: whether a train may pass, how fast the train may pass the signal, and the most restrictive aspect that the next signal may show. If the railroad signals by route, each aspect also names its route |
| The types of signal | For each type: its heads, the aspects that the type can show, and what each head shows for each of those aspects, such as the lamps that are lit and the lamps that flash |

- **A definition is a folder of [TOML](https://toml.io/) files.** People write
  and correct definitions by hand, and a TOML file can carry comments
  ([0004](0004-architecture-outline-continued.md), section 14).
- **The names that people read are in translation files beside the definition**
  ([0002](0002-translation.md)). The TOML files hold keys.
- **A recorded speed is rounded down to a named speed.** If a recorded speed
  falls between two named speeds, Dispatch-R uses the lower of the two named
  speeds.
- **Dispatch-R draws a signal from the lamps that the definition lists.** In the
  Realistic look, a region's presentation draws the signal as that railroad
  built it ([0001](0001-architecture-outline.md), section 8). Dispatch-R brings
  in none of JMRI's pictures.
- **Dispatch-R ships a definition with three aspects:** stop, approach, and
  clear. That definition has one named speed. A signal that uses that definition
  shows the same aspects on slow track and on fast track. A signal uses that
  definition until someone picks another definition.
- **A layout can carry definitions of its own** in its folder. If a definition
  in the layout's folder has the same key as a shipped definition, Dispatch-R
  uses the definition in the layout's folder.

### The crate

The crate `signal-aspects` reads a definition and picks an aspect from the three
facts in section 4. Any model railroad program can use the crate. The crate
opens no files and depends on nothing in Dispatch-R
([0001](0001-architecture-outline.md), section 6).

### Definitions from JMRI

JMRI's maintainers allow its signal definitions to be converted and shipped
under this project's license, with credit (JMRI-6).

- A script converts each of JMRI's signal systems into one definition. Every
  converted file starts with a comment that the original content comes from JMRI
  (jmri.org).
- A converted definition keeps JMRI's names for the system and for each type of
  signal mast as keys. A signal in a JMRI layout then finds its definition by
  those names.
- Dispatch-R ships the converted set. JMRI-6 sets out how a newer set is fetched
  or imported.
- If JMRI's files leave out a fact that a definition needs, a person adds the
  fact to the converted file before the file ships. The script reports each such
  gap.

TODO: describe JMRI's signal systems in
[docs/reference](../reference/README.md): the files of a system, the facts of
each aspect, and the folder of a signal system that belongs to one layout. The
converter is written from that description. A person can also fetch or import a
newer set of JMRI's signal files (JMRI-6). Decide what Dispatch-R does if a file
in that set leaves out a fact that a definition needs.

## 6. JMRI

- **A JMRI signal mast is a signal.** A JMRI signal head that belongs to no mast
  is a signal with one head. The storage module for JMRI reads both.
- **JMRI records the place of a signal on a panel of the Layout Editor.**
  Dispatch-R reads the place from the panel. A place that is set or changed in
  Dispatch-R is kept in the extras, because Dispatch-R does not write panels
  ([0009](0009-track-model.md), section 7).
- **Dispatch-R makes a diagram from each panel of the Layout Editor.** The
  diagram is kept in the extras. Later changes to the diagram stay in
  Dispatch-R, and the panel in JMRI stays as it was drawn (section 17 of the
  [requirements](../REQUIREMENTS.md)).
- **JMRI's signal logic does not run in Dispatch-R.** For each pair of signal
  masts, JMRI records the blocks and the switches between the two masts.
  Dispatch-R works out the same facts from the track. Nobody has to enter those
  facts. JMRI's logic stays in the folder, and JMRI still uses that logic when
  JMRI runs the layout.
- **A signal that came from JMRI stays in JMRI's tables.** If someone picks
  another definition for that signal, Dispatch-R keeps that choice in the
  extras.
- **If someone adds a signal in Dispatch-R, the definition decides where
  Dispatch-R saves the signal.** If the definition was converted from JMRI,
  Dispatch-R saves the signal in JMRI's tables (section 5). A signal with any
  other definition is kept in the extras. JMRI does not show that signal. If
  someone adds or changes a signal that JMRI does not show, Dispatch-R shows a
  warning that the signal will be missing in JMRI.
- **A signal that Dispatch-R adds to JMRI's tables has no logic in JMRI.** JMRI
  shows the signal in its table. The signal follows the trains in JMRI only
  after someone sets up its logic there.
- **Whether a signal works by itself is kept in the extras,** because JMRI has
  no place for that fact.

TODO: describe JMRI's signal heads, signal masts, signal mast logic, and the
places of signals on a panel in [docs/reference](../reference/README.md). The
code that reads and saves them is written from that description.

## 7. Size and crates

- **A loop with one signal** needs only the address of the signal. If someone
  also records the place of the signal and one detector, the signal follows the
  train.
- **The largest layouts** (ARCH-8) have about 1,400 signals. A change in one
  block reaches the signals that protect the block and a few signals behind them
  (section 4). The work for one change is the same on a large layout as on a
  small one.
- The drawing of a diagram is part of `dispatchrr-track`, beside the pieces.
- `dispatchrr-signals` holds the record of a signal and the rules in sections 3
  and 4. The crate depends on `dispatchrr-track` and `signal-aspects`.
  `dispatchrr-signals-server` carries out its requests.
