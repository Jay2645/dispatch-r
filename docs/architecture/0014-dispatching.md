# 0014. Dispatching and trains that run themselves

**Status:** Accepted

## The decision

1. **A layout is divided into areas, and a new layout is one area.** Every piece
   of track is in one area. If nobody holds an area, the signals there work by
   themselves, and Dispatch-R lines the routes for trains that run themselves.
2. **Dispatch-R finds a route when someone asks for it.** The request gives the
   start and the end. Nobody enters routes ahead of time.
3. **A route is refused if it would send two trains toward each other on track
   where they cannot pass.**
4. **A track warrant keeps every other train off the track that the warrant
   covers.** Dispatch-R gives no other train a route or a clear signal onto that
   track. If the dispatcher wants trains to share track, the dispatcher issues a
   warrant for one train and names the other trains in that warrant.
5. **Dispatch-R can drive a train by itself.** Such a train moves only over a
   route that is locked for it, and stops before the end of that route.
6. **A train that runs itself asks for its routes the way a crew does.** If
   nobody holds the area, Dispatch-R lines the route. If a dispatcher holds the
   area, the train asks the dispatcher.
7. **[JMRI](https://www.jmri.org/) has four tools for dispatching, and
   Dispatch-R has one way to dispatch.** The data of those four tools stays in
   the layout's folder as JMRI wrote it.
8. **Dispatch-R works out a simplified map of the layout from the recorded
   track.** Nobody draws or enters that map.

The requirements this answers are HW-13, HW-22 to HW-24, UI-27, UI-28, UI-30,
UI-31, UI-33, UI-35, AUTO-1, AUTO-6, AUTO-9, AUTO-10, and AI-1. See
[0009](0009-track-model.md) for the track and for the test of whether a block is
free. See [0010](0010-train-safety.md) for permissions, leases, stopping, and
the interlocking. See [0013](0013-track-diagrams-and-signals.md) for track
diagrams and signals.

The word "route" has two meanings in the requirements. In this record, a route
is a way through the track that is locked for one train
([0009](0009-track-model.md), section 6). The named routes of UI-35 are lists of
stops, and they belong to operations.

## 1. Starting small

Each step works without the steps below it:

| Recorded so far | Added by that step |
|---|---|
| Track with its switches ([0009](0009-track-model.md)) | A person asks for a route from one place to another. Dispatch-R sets the switches and locks them |
| Detection on that track | Dispatch-R unlocks the route behind the train |
| A locomotive whose speed has been measured, or a sensor where a train stops | Dispatch-R can drive a train by itself (section 6) |
| Signals ([0013](0013-track-diagrams-and-signals.md)) | The signals show each route |
| More than one area | Several dispatchers share the layout |

A person can drive a train by hand before taking any of these steps.

## 2. Areas

- **An area is a set of pieces of track.** The switches and the signals on those
  pieces belong to the area (UI-27). A new layout has one area, and that area
  holds every piece.
- **An area can be any size:** a whole railroad, a subdivision, a yard, or one
  junction. Someone with the permission to manage areas divides the layout and
  sets each area up.
- **A local panel is the diagram of a small area**
  ([0013](0013-track-diagrams-and-signals.md), section 2). To give someone a
  local panel, the holder hands that area to the person.
- **Anyone allowed to dispatch can take an area that nobody holds.** One person
  can hold any number of areas.
- **The holder can give an area up, or hand the area to another person who is
  allowed to dispatch.** The other person has to accept. Until then, the first
  person holds the area.
- **Someone with the permission to work every area can take an area from its
  holder.** For example, the holder may have walked away.
- **The holder of an area can let others set switches and signals there**
  (UI-27). The holder makes a list of who may do this. The setup of the area has
  a list too. Both lists can name people, roles, and approved automations. In a
  new area, a crew may set the switches on the track that the crew's track
  warrant covers. A crew that shares track by a warrant may set the switches on
  the shared track too (section 4).
- **Each area has a train sheet** (UI-30), and can have a radio channel of its
  own (HW-13).

These rules apply while nobody holds an area:

- Every signal in the area works by itself. A person can set up a signal for a
  dispatcher to work. Until someone takes the area, that signal works by itself
  ([0013](0013-track-diagrams-and-signals.md), section 3).
- Dispatch-R lines the routes for trains that run themselves (section 6).
- Someone who is allowed to dispatch has to take the area before setting a
  switch or asking for a route there. Someone with the permission to work every
  area can do both without taking the area (UI-27). Anyone on the list in the
  area's setup can still set switches there.

TODO: let someone mark track as yard limits. Inside yard limits, crews switch on
sight and need no track warrant. A warrant for a through train holds no track
there. Real railroads work their yards that way. Today such a warrant keeps the
yard crews from setting the switches on the main track. A stretch of track can
be run by signals, by track warrants, or as yard limits. First decide where the
layout stores that choice.

The areas and their setup are kept in the extras
([0006](0006-reading-and-saving-a-layout.md), section 3). The name of the person
who holds each area is kept in the install's data folder
([0001](0001-architecture-outline.md), section 4), and a restart keeps that
name.

## 3. Routes

See [0010](0010-train-safety.md), section 5, for when a route is given and when
its lock ends. This section covers how Dispatch-R finds a route. This section
also explains the words "conflicting" and "opposing" that record 0010 uses.

### Asking for a route

- **A request names a start and an end.** The start is a signal, a named track,
  an end of a piece, or the place where a train stands. The end is a signal, a
  named track, or an end of a piece. A request can also name places that the
  route has to pass.
- **A request can name its train.** If a request names no train, the route
  belongs to the first train that enters the route.
- **Dispatch-R finds the way.** Dispatch-R looks at every way from the start to
  the end that can be locked at that moment. Dispatch-R picks the most direct of
  those ways (UI-43). If the length of every block on those ways is recorded,
  the most direct way is the shortest way. If a length is missing, or if two
  ways are equally long, Dispatch-R picks the way with the fewest switches set
  away from their normal position. If two ways still tie, Dispatch-R picks the
  way with fewer pieces. If the two ways still tie, Dispatch-R compares the two
  ways piece by piece from the start. At the first piece that differs,
  Dispatch-R picks the way whose piece has the lower ID. The same request on the
  same layout in the same state always gives the same route.
- **If no way can be locked, the request is refused.** Dispatch-R then uses the
  rules above to pick one of the ways that cannot be locked. The answer gives
  every reason why that way cannot be locked.
- **A route can pass any number of signals.** Each signal that the train meets
  on the route clears by the rules in
  [0013](0013-track-diagrams-and-signals.md), section 3.
- **A route lies in one area.** If the way crosses into another area, Dispatch-R
  makes one route for each area, in order. Each of those routes follows the
  rules of its own area. Dispatch-R gives all those routes or none of them
  (UI-43). If one of those routes is refused, every switch stays where it is.
- **A request from a person is carried out or refused when the request
  arrives.** Dispatch-R does not keep a person's request for later.

### Conflicting and opposing routes

- **Routes for different trains conflict if the routes share a piece or a
  block** ([0009](0009-track-model.md), section 6). A route also conflicts with
  a track warrant of another train that shares a piece or a block with the
  route. If the dispatcher has let two trains share track (section 4), the
  warrant of one train does not conflict with a route of the other train on the
  shared track.
- **Trains that meet on track with no switch between them cannot pass.** If
  every switch between two trains leads only to dead-end track, the two trains
  cannot pass either. Before Dispatch-R gives a route, Dispatch-R looks at the
  track past the end of the route. Dispatch-R follows that track from switch to
  switch. Dispatch-R looks for the first switch that leads to more than dead-end
  track. The search ends at that switch. Dispatch-R then checks the stretch of
  track between the end of the route and that switch. The bridge of a turntable
  counts as a switch for this test. If another train already has a route that
  comes the other way on that stretch of track, the two routes oppose each
  other. Dispatch-R refuses the request. If a train is already coming the other
  way on that stretch of track, Dispatch-R refuses the request too.
- **A track warrant can oppose a route too.** If another train holds a warrant
  on that stretch of track, Dispatch-R refuses the request. A warrant that lets
  the other train move only in the direction of the route does not oppose the
  route. This rule applies between trains that share track too (section 4).
- **A route in the same direction does not oppose.** One train can follow
  another once the blocks between the two trains are free.
- **Dispatch-R makes the same test for a signal that works by itself.** The test
  starts at the end of the track that the signal protects
  ([0013](0013-track-diagrams-and-signals.md), section 3).
- **Dispatch-R makes the same test before a dispatcher issues a track warrant**
  (UI-31). The train moves toward one end of the warrant's track. The test
  starts at that end. From that end, Dispatch-R follows the track to the first
  switch that leads to more than dead-end track. If another train has a route
  that comes the other way on that stretch of track, Dispatch-R refuses the
  warrant. If the warrant names that other train, Dispatch-R leaves that train's
  route out of this test (section 4). If the warrant gives both directions,
  Dispatch-R makes the test at each end.
- **If two warrants cover different track, the two trains may run toward each
  other.** Each train stops at the end of its own warrant. A dispatcher uses
  such warrants to set up a meet.

## 4. Track warrants

A track warrant is written permission for a train to occupy a stretch of track
(UI-31).

- **A warrant names its train, its track, and its direction.** The track lies
  between two places that the dispatcher picks. The direction is one way or both
  ways.
- **A warrant can also name other trains that share the track** (UI-31). See
  "Trains that share track" below.
- **Dispatch-R reads only those facts from the form.** Every other line of the
  form is text for the crew. A region's presentation gives the form of its
  railroads and era ([0001](0001-architecture-outline.md), section 8).
- **UI-31 lists the cases in which a warrant is refused.** On track with no
  detection, the dispatcher's request counts as the dispatcher's word that the
  track is clear ([0010](0010-train-safety.md), section 5).
- **The dispatcher has to be allowed to work every area that the warrant's track
  touches.**
- **A warrant holds its track from the moment the dispatcher issues the
  warrant.** The warrant holds that track until the dispatcher releases the
  warrant. A restart of Dispatch-R keeps the warrant in force
  ([0010](0010-train-safety.md), section 6). While the warrant holds the track,
  no other train gets a route there, and no signal lets another train onto that
  track. The trains that share that track do not count as other trains (see
  "Trains that share track" below).
- **A warrant's train can move on the track that the warrant covers.** The train
  can move only in the direction that the warrant gives. The warrant does not
  keep a signal at stop for that train
  ([0013](0013-track-diagrams-and-signals.md), section 3). A signal that a
  dispatcher works still clears only over a locked route. The crew sets the
  switches there. The crew can also ask for a route on that track.
- **When a dispatcher asks to issue or release a warrant, Dispatch-R carries out
  the request at once or refuses the request.** Dispatch-R never carries out
  such a request late (UI-31).

### Trains that share track

A helper couples onto a train. A local switches cars where another train is due.
One train follows another. In each of these jobs, several trains are on the same
track on purpose.

- **The dispatcher issues a warrant that names the other trains** (UI-31). The
  warrant's train and the named trains then share the track that the warrant
  covers. Those trains share that track until the dispatcher releases the
  warrant.
- **A named train is no reason to refuse the warrant.** When the dispatcher
  issues the warrant, Dispatch-R makes the checks in UI-31. In those checks, the
  warrants and the routes of the named trains do not count. A named train in a
  block is no reason to refuse the warrant either. Any other train in that block
  still is. Every other check in UI-31 still applies.
- **A new warrant has to name every train that already shares that track.** If a
  warrant in force lets another train share any of that track, the new warrant
  has to name that train too. Otherwise Dispatch-R refuses the new warrant. Each
  crew then hears of every train that shares the track, as a real dispatcher
  tells each crew who is already there.
- **If a block on that track holds a train with no name, Dispatch-R refuses the
  warrant** ([0009](0009-track-model.md), section 5). Dispatch-R cannot tell
  whether that train is one of the trains that the warrant names. A person first
  corrects the name of that train. On track with no detection, the warrant
  counts as the dispatcher's word that only the named trains are there
  ([0010](0010-train-safety.md), section 5).
- **Each crew is told which trains share the track.** Each train's card lists
  the other trains and the shared track. Each train's row on the train sheet
  lists them too. If the radio module is on, each crew also gets a ready-made
  message (HW-13).
- **Sharing goes both ways.** If two trains share track, neither train's warrant
  keeps the other train off the shared track. For example, a freight train holds
  a warrant, and a helper follows that train. The helper's warrant names the
  freight train. The freight train's warrant then does not keep a signal at stop
  for the helper. The helper can also get a route there (section 3). The other
  rules still apply ([0013](0013-track-diagrams-and-signals.md), section 3). A
  signal stays at stop over an occupied block. If the other train holds a route
  or a warrant in the other direction on track where the two trains cannot pass,
  the signal stays at stop too. Dispatch-R also refuses a route toward that
  train (section 3).
- **On any part of the shared track where a named train holds no warrant of its
  own, that train counts as holding a warrant in both directions.** The rules on
  a train that comes the other way then apply to that train (section 3, and
  [0013](0013-track-diagrams-and-signals.md), section 3). On track where two
  trains cannot pass, a signal toward that train stays at stop, and both crews
  move on sight.
- **If one train follows another, the crew of the second train obeys the
  signals.** If both trains hold warrants in the same direction, the signal
  behind the first train can clear once that train leaves a block. If the first
  train holds no warrant of its own there, the rule above applies.
- **A signal stays at stop over a shared block with no detection** (HW-18). This
  rule covers a signal that works by itself and a signal that a dispatcher works
  ([0013](0013-track-diagrams-and-signals.md), section 3). Without a detector,
  Dispatch-R cannot tell where the other train is.
- **If no signal lets a train pass, the crew moves on sight.** The crew runs
  slowly enough to stop short of another train. If a crew shares the track, the
  warrant gives that crew permission to pass a signal at stop there
  ([0013](0013-track-diagrams-and-signals.md), section 4). If someone holds a
  signal at stop, the crew still stops at that signal. On shared track that has
  no signals, every crew moves on sight.
- **A crew that shares the track can set the switches on the shared track**
  (HW-18). That crew needs the same permission in the area as the crew that
  holds the warrant (section 2, and [0010](0010-train-safety.md), section 5).
- **If a warrant is refused only because other trains are in the way, the answer
  offers to add those trains to the warrant** (section 5). The answer makes no
  such offer if one of those trains runs itself.
- **A train that runs itself never shares track.** If a train runs itself, the
  warrant for that train cannot name other trains. No other warrant can name a
  train that runs itself. On shared track, a crew has to watch for the other
  trains (section 6). If the dispatcher wants that train to share track, someone
  ends the run first. Dispatch-R does not start a run for a train that shares
  track.
- **Both looks let the dispatcher issue a warrant that names other trains**
  (UI-2). In the Realistic look, the dispatcher fills in the line of the form
  that names the other trains. In the Friendly look, the person picks the train
  and the track. If other trains are in the way, the screen shows one key for
  sharing the track. That key adds those trains to the warrant.

TODO: let a warrant wait for a named train to arrive at a named place. On track
with no signals, a real dispatcher uses such a warrant to set up a meet. Today
the dispatcher waits for the first train and then issues the second warrant.

TODO: let a crew release the track that the crew's train has already passed. A
real crew tells the dispatcher when the train has passed a named place. The
dispatcher can then give the track behind the train to the next train. Today a
warrant holds all its track until the dispatcher releases the warrant. If a
warrant covers a lot of track, the trains behind have to wait.

TODO: let each railroad on a layout follow the rules of its own rulebook and
era. Real rulebooks differ on whether trains may share track and on whether the
warrant names the other train. Today Dispatch-R has one set of rules for every
railroad.

Track warrants are part of the layout, and are kept in the extras
([0006](0006-reading-and-saving-a-layout.md), section 3).

## 5. The dispatcher's desk and the radio

Everything that a dispatcher does is a request. The dispatcher's desk, a local
panel, the train sheet, the radio, an automation, and the assistant all send the
same requests through the same permission check
([0001](0001-architecture-outline.md), section 1).

| Request | Who may send the request |
|---|---|
| Take an area, give an area up, hand an area over, or accept an area | Someone allowed to dispatch |
| Set a switch, hold a signal at stop, let a signal go, or choose who works a signal | The holder of the area, and anyone else who may work there |
| Ask for a route or cancel a route | The holder of the area, and anyone else who may work there |
| Report a train clear | The dispatcher, the crew, or the program that made the route ([0010](0010-train-safety.md), section 5) |
| Issue or release a track warrant | The holder of the area, and anyone with the permission to work every area |
| Divide the layout into areas, or change the setup of an area | Someone with the permission to manage areas |
| Start a run, send a run on, or end a run (section 6) | Someone with the permission to move trains |
| Send a run on after a person stopped its train (section 6) | Someone with the permission to move trains and the permission to give a train back |

- **Every refusal gives every reason.** A reason has a key in the translation
  files ([0002](0002-translation.md)). A reason also names the train, route,
  warrant, block, or switch that is in the way. If another request would remove
  what is in the way, the answer offers that request as the fix. For example,
  the answer can offer to cancel the route that is in the way.
- **The train sheet shows the fix beside each reason** (UI-30). A fix is a
  request like any other, and goes through the same checks (HW-18).
- **After someone sends a change, the screen marks the change as sent until the
  layout answers** (UI-33). The layout has answered once the switch reports its
  position. For a switch with no feedback, the layout has answered once the
  command station accepts the command (HW-18).
- **In the Realistic look, the dispatcher sets up several changes and sends them
  together.** See [0010](0010-train-safety.md), section 4, for the order in
  which Dispatch-R carries them out.

TODO: say who counts as the crew of a train. The permission check needs that
answer before a crew can report a train clear or set a switch.

### The radio

The radio is an optional module (HW-13). People can type anything on the radio.
A ready-made call includes a request that Dispatch-R can carry out.

- **A crew's call for clearance includes the request for the route that the crew
  wants.** To grant the call, the dispatcher sends that request. Dispatch-R then
  treats the dispatcher as the requester.
- **One ready-made call reports that the crew's train is in the clear.** If a
  crew makes that call, Dispatch-R records the report
  ([0010](0010-train-safety.md), section 5).
- **The crew hears the grant only after the route is lined.** If the route
  cannot be lined, the dispatcher and the crew both get the reasons. Nothing is
  granted.
- **A train that runs itself makes the same call** while the train waits for a
  dispatcher (section 6).
- **Typed text never changes the layout.** A message that Dispatch-R reads from
  the [AT Protocol](https://atproto.com/) never counts as a grant, a release, or
  a report that a train is clear.
- **Nothing depends on the radio.** If the radio module is off, the same
  requests show on the train sheet.

## 6. Trains that run themselves

A run is one trip that Dispatch-R drives. A run names one train and the place or
the named track where the train is to go. A run can also name stops on the way.

### Starting and ending a run

- **Anyone who may move trains can start a run** ([0010](0010-train-safety.md),
  section 1). A person starts a run from a train's card (UI-35). The timetable,
  a flow, a script, and the assistant can start a run too (AUTO-6, AUTO-8,
  AI-1).
- **A run can repeat, and a stop can have a waiting time.** A shuttle is a run
  that goes back and forth between two places. A loop is a run that comes back
  to its start. The ready-made recipes of the [vision](../VISION.md) are runs of
  this sort.
- **A run acts with the permissions of whoever started the run.** If that
  permission carries limits, the run keeps to the limits
  ([0010](0010-train-safety.md), section 1).
- **If the timetable starts a run, the run acts with the permissions of whoever
  last started the fast clock.** Starting the fast clock needs the permission to
  move trains ([0010](0010-train-safety.md), section 1). If that permission
  ends, every run that the timetable started loses its train. The people who
  wrote the timetable may be gone by the day of the run. Whoever starts the fast
  clock chose to run trains that day.
- **A run goes on after the person who started the run has left** (AI-1).
- **A run holds the lease on its locomotives** ([0010](0010-train-safety.md),
  section 2). Record 0010 has rules for a program that drives a train. A run
  follows the same rules.
- **A run ends after its last stop, or when someone ends the run.** A run that
  repeats goes on until someone ends the run. If someone ends a run while its
  train is moving, the run stops the train first.
- **Whoever starts a run needs permission to move the run's train.** If that
  permission ends, the run loses its train. A guest's time can run out. Someone
  can turn off the flow or the script that started the run. If the train is
  moving, Dispatch-R stops the train and every train that could reach it
  ([0010](0010-train-safety.md), section 3).
- **The list of runs is kept in the install's data folder**
  ([0001](0001-architecture-outline.md), section 4). A restart keeps the list.

### Routes for a run

- **A train that runs itself moves only over a route that is locked for that
  train.** The run stops the train before the end of the route.
- **If a signal is at stop, a run stops there. A run never enters occupied track
  or shared track** (section 4). If a real crew has permission, the crew can
  pass a signal at stop. The crew can also enter occupied track or shared track.
  The crew watches the track ahead and stops short of anything on that track.
  Dispatch-R cannot see the track. A run works from what the detectors and the
  switches report. A run also works from the lengths that someone recorded for
  the trains and the track. If a person takes the throttle, that person can
  drive the same train past the signal or onto that track.
- **A run asks for a route toward its next stop.** Dispatch-R finds the way
  (section 3). The route goes as far as the next signal on that way that faces
  the train. If the way has no signal, the route goes all the way to the stop.
- **A run asks for the next route early.** If the next route is given in time,
  the train does not slow down for the end of the route that the train is on.
- **If nobody holds the area, Dispatch-R lines the route for the run.**
- **If a dispatcher holds the area, the run asks the dispatcher,** as a crew
  would. Dispatch-R then moves no switch for the run until the dispatcher lines
  the route. The request shows in the train's row on the train sheet, and the
  dispatcher lines the route from that row (UI-30). If the radio module is on,
  the run also makes a ready-made call on the radio (HW-13).
- **The holder of an area has one setting that lets Dispatch-R line the routes
  for runs there.** The holder can turn that setting off again.
- **If Dispatch-R lines a route for a run, the run passes the check on who may
  work in that area** (UI-27, and [0010](0010-train-safety.md), section 5).
  Dispatch-R lines such a route only if nobody holds the area or the holder's
  setting is on. The person who started the run needs no permission in that
  area.
- **If Dispatch-R lines a route for a run over track with no detection,
  whoever started the run is the requester** (HW-18). If the timetable started
  the run, the requester is whoever last started the fast clock. A person's
  request counts as the person's word that the track is clear. An approved flow
  or script goes ahead. Any other program needs the layout's setup to let the
  program act there. See [0010](0010-train-safety.md), section 5, for those
  three rules.
- **If a dispatcher lines the route for a run, the dispatcher is the
  requester.**
- **A run's route never counts as the report that another train is clear.**
  Track with no detection stays with a train until someone reports that train
  clear ([0009](0009-track-model.md), section 5). If such track still belongs
  to another train, the run waits. The dispatcher or the crew of the other train
  makes the report.
- **If a route is refused, the run waits.** The train's row gives every reason
  (UI-30). Each reason names the train, route, warrant, block, or switch that is
  in the way (section 5). If one of those changes, the run asks again. If
  several runs wait for the same track, Dispatch-R serves them in the order in
  which they first asked.
- **Dispatch-R does not plan where trains meet.** The rule on opposing routes
  keeps trains from entering a stretch of single track from both ends. A
  dispatcher, the timetable, or an automation decides which train waits where.

TODO: try this rule for a train that runs itself. Before the train enters a
stretch of single track, a track at the far end has to be free for the train.
Without such a rule, a train can arrive at a passing siding whose tracks are all
taken by trains that wait to leave over the same line. A dispatcher then has to
back one train up.

### Checks before a train is sent

- **Dispatch-R checks that the whole train fits on the track where the train
  will stop** (HW-22). A real crew can leave the rear of a long train past the
  switch and warn other trains. A run has no crew to do that. If the train is
  too long, Dispatch-R does not send the train.
- **If a stop is a place with several tracks, Dispatch-R picks the track**
  (HW-23). If that track has no detection, the train waits until someone allowed
  to dispatch confirms that the track is clear ([0010](0010-train-safety.md),
  section 5).
- **Dispatch-R checks that the track has the overhead wire or the third rail
  that the locomotives need** (HW-24).
- **Dispatch-R has to be able to tell where the train is.** The train is marked
  "confirmed" or "followed" ([0009](0009-track-model.md), section 5).
- If a check fails, the train stays where it is. The train's card and its row on
  the train sheet give the reason.

### Speed and stopping

- **A run drives at the lowest of the speeds in this list:**
  - the speed that the signal's aspect allows
    ([0013](0013-track-diagrams-and-signals.md), section 4);
  - the top speed recorded for the track;
  - the speed that the person or the program gave when starting the run.
- **An option limits a train to the top speed of its slowest locomotive or car**
  (AUTO-9). If the option is on, the run never drives faster than that speed.
- **If the speed of a locomotive has been measured, the run drives the
  locomotive at a real speed, such as 30 scale miles per hour.** For any other
  locomotive, the run uses one throttle setting for each named speed of the
  signal definition.
- **To stop the train in the right place, the run uses the first method in this
  list that the run can use:**
  1. The run stops the train at a sensor that watches one spot near the end of
     the route.
  2. The run uses the measured speed of the locomotives and the recorded length
     of the track to work out where to start slowing down.
  3. When the train enters the last block of the route, the run slows the train
     to a stop.
- **If the run can use none of the three methods for a stop, Dispatch-R does not
  send the train there.** The train's card gives the reason.
- **If a route ends on track with no detection, the route stays locked until
  someone reports the train clear** ([0010](0010-train-safety.md), section 5).
  If every statement in this list is true, the run reports the train clear:
  - Dispatch-R lined the route for the run.
  - A sensor at the stopping place has reported the train.
  - Someone has recorded the length of the track where the train stops.
  - Someone has recorded the length of every locomotive and car in the train
    (HW-22).
- **In every other case, the dispatcher or the crew makes the report.**
- **After the report, Dispatch-R releases the route.** The train still stands
  on the last track of the route. Dispatch-R does not free that track yet. After
  the train leaves, someone reports that the track is clear. Dispatch-R then
  frees the track ([0009](0009-track-model.md), section 5).
- **A run can have a departure routine** (AUTO-10). The routine starts once the
  route is locked and the signal has cleared. The train leaves only if the route
  and the signal still allow the move at the end of the routine.

TODO: try the three methods of stopping on real layouts. Then decide the
throttle settings for locomotives with no measured speed. A train that is pushed
by its locomotive enters a block with a car first, and many detectors miss a
car.

### When something goes wrong

- **If a train that runs itself passes the end of its route, Dispatch-R stops
  that train and every train that could reach it**
  ([0010](0010-train-safety.md), section 3).
- **A run waits after each event in this list:**
  - someone makes an emergency stop;
  - a person stops the run's train;
  - Dispatch-R restarts.
- **If a program loses a train, Dispatch-R stops the lost train and every train
  that could reach the lost train** ([0010](0010-train-safety.md), section 3).
  If the run's train is one of the stopped trains, the run waits.
- **The run goes on only when someone who may move trains sends the train on.**
  If a person stopped the train, no program can move the train until someone
  gives the train back ([0010](0010-train-safety.md), section 3). To send that
  train on, a person or a program needs the permission to give a train back.
  When someone sends the train on, Dispatch-R gives the train back to the run.
- **If a connection is lost, a run does not enter track whose detectors report
  through that connection** ([0010](0010-train-safety.md), section 4).
- **If someone switches the fast clock off, a train that runs to the timetable
  still goes on to its next stop.** The train waits there until someone sends
  the train on ([0010](0010-train-safety.md), section 4).

A flow or a script can also drive a train with speed commands of its own
(AUTO-8). Such a train is not a run. The interlocking covers every switch and
route that the flow or the script asks for (HW-18).

## 7. The simplified map

A large layout has thousands of pieces of track. Some jobs need less detail than
that.

- **On the simplified map, all the track between one switch and the next is one
  line.** A line can cover many pieces and many blocks.
- **Switches that follow one another with no named track between them are one
  junction,** such as the switches at one end of a yard.
- **Dispatch-R works the map out from the pieces and the named tracks.** Nobody
  draws the map or enters it. If the track changes, Dispatch-R works the map out
  again.
- **Dispatch-R uses the map in these places:**
  - the overview of every area (UI-28);
  - the system map in the superintendent's office (UI-35);
  - the search that finds a way across the layout for a run. Dispatch-R first
    finds the lines to follow, and then looks only at the pieces along those
    lines.

## 8. JMRI

JMRI has four tools for this work:

| JMRI's tool | What a person does with the tool |
|---|---|
| [Dispatcher](https://www.jmri.org/help/en/package/jmri/jmrit/dispatcher/Dispatcher.shtml) | The person groups blocks into sections, and chains sections into transits. A train gets a transit. JMRI gives the train one section after another, and can drive the train |
| [Warrants](https://www.jmri.org/help/en/html/tools/WarrantsIntro.shtml) | The person drives a train over a route once, and JMRI records the throttle. JMRI then sets that route and plays the recording back. A JMRI warrant is a different thing from the track warrant of UI-31 |
| [Entry/Exit](https://www.jmri.org/help/en/html/tools/EntryExit.shtml) | The person pairs an entry spot with an exit spot on a panel. A click on the entry spot and then on the exit spot sets the switches between the two spots. JMRI can also reserve the track between them |
| [CTC](https://www.jmri.org/help/en/package/jmri/jmrit/ctc/CTC.shtml) | The person fills in tables that describe the columns of a CTC machine and their locking. JMRI then checks each request from that machine against the tables |

- **Dispatch-R reads JMRI's occupancy blocks, portals, and paths as track**
  ([0009](0009-track-model.md), section 7).
- **Dispatch-R does not read or change the rest of what a person set up in those
  four tools.** The rest is the sections, the transits, the trains saved for
  Dispatcher, the recorded warrants, the Entry/Exit pairs, and the tables of the
  CTC tool. That data stays in the layout's folder. JMRI still uses that data
  when JMRI runs the layout.
- **A person who set those tools up in JMRI does not get that setup in
  Dispatch-R** (JMRI-7).
- **The person does not have to enter most of that setup again.** Dispatch-R
  finds a route when someone asks, and works the locking out from the pieces.
  The person records only the track and the signals. Dispatch-R reads both from
  JMRI ([0009](0009-track-model.md), section 7, and
  [0013](0013-track-diagrams-and-signals.md), section 6).
- **Dispatch-R does not play back a recorded warrant.** Dispatch-R drives a
  train by the signals (section 6).
- **JMRI has no place for areas, track warrants, or runs.** Dispatch-R keeps
  them in the extras or in the install's data folder, and JMRI does not show
  them.

TODO: describe the four tools in [docs/reference](../reference/README.md). Then
test a changed block in JMRI. Make a folder with a section, a warrant, and a
table of the CTC tool that all use one block. Change that block in Dispatch-R.
Open the folder in JMRI. Then remove the block in Dispatch-R. Open the folder in
JMRI again. JMRI must open the folder both times (JMRI-8).

## 9. Size and crates

- **One person with a small layout** never sets up an area. The layout is one
  area that nobody holds. If the person asks to send a train to the yard,
  Dispatch-R lines the routes and drives the train. A person with the permission
  to work every area can also set a switch there without taking the area
  (section 2).
- **The largest layouts** have 1,321 trains and 3,752 switches (ARCH-8). A
  waiting run asks again only when something in the way of that run changes,
  such as a block or a switch. After one change, only a few runs ask again. The
  simplified map of such a layout has a few thousand lines. The search for a way
  across the layout looks at those lines, and then only at the pieces along
  them. Routes are checked one at a time, in memory
  ([0010](0010-train-safety.md), section 8).
- **Any number of people can dispatch.** The layout can have any number of
  areas, and one person can hold several.
- `dispatchrr-dispatch` holds the areas, the search for a route, the test for
  opposing routes, the track warrants, and the simplified map. The crate depends
  on `dispatchrr-track` and `dispatchrr-signals`. `dispatchrr-dispatch-server`
  carries out its requests.
- `dispatchrr-runs` holds the runs. The crate depends on `dispatchrr-dispatch`.
  `dispatchrr-runs-server` carries out its requests. A run sends the same
  requests as a throttle and a dispatcher's desk. The same permission check and
  the same interlocking cover those requests.
- The track module tests whether track is free ([0009](0009-track-model.md),
  section 6). The dispatch module adds checks for route locks, track warrants,
  and opposing routes to that test. The signals module uses that one test.
