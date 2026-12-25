# 0008. Hardware connections

**Status:** Accepted

## The decision

1. **Each connection lists what its hardware can do.** The rest of Dispatch-R
   asks for an ability, such as reading a sensor. The brand makes no difference
   to it.
2. **An emergency stop sets the speed of every locomotive to zero.** Dispatch-R
   sends a separate stop to each locomotive, and then checks that the command
   station reports each locomotive at zero. Track power stays on. If separate
   stops cannot reach every train on a command station, Dispatch-R first pauses
   the track there. The pause stops every train on that track at once.
3. **A lost connection is noticed within seconds.** When the connection comes
   back, Dispatch-R first makes any stop that it could not make while the
   connection was lost. It then reads the state of the hardware, and only then
   accepts new commands. A new stop does not wait for this.
4. **The fast clock in Dispatch-R sets the time for the layout.** A person can
   pick a command station's clock to set the time instead.
5. **A helper machine runs Dispatch-R as a helper.** If the helper loses the
   server while Dispatch-R is driving trains, the helper stops the trains on its
   command stations.

The requirements this answers are HW-1 to HW-4, HW-10, HW-14, HW-15, HW-17,
HW-19, HW-21, and UI-20. It fills in section 10 of
[0004](0004-architecture-outline-continued.md). See [0010](0010-train-safety.md)
for who may move a train, and when.

## 1. Abilities

A connection offers any of these abilities. The table shows what three systems
offer through their public interfaces.

| Ability | [DCC-EX](https://dcc-ex.com/) | [LocoNet](https://www.digitrax.com/support/loconet/home/) | [Home Assistant](https://www.home-assistant.io/) |
|---|---|---|---|
| Throttle: speed, direction, and functions | yes | yes | no |
| Track power | each track, or every track | the whole command station | no |
| Accessories: switches, signals, and lights | yes | yes | yes |
| Sensors | yes | yes | yes |
| Programming | programming track and main | programming track and main | no |
| Fast clock | yes | yes | no |
| Measurements | current on each track | speed, from an [IoTT](https://myiott.org/) PurpleHat | any sensor that gives a number |

- **The list comes from the hardware that answered.** One command station may
  lack an ability that another of the same brand has. A screen offers only what
  is there.
- **Every reading is either known or not known.** A sensor's reading, a switch's
  position, and the state of track power are not known until the hardware has
  reported them. They stop being known when the connection is lost, or when a
  detector cannot measure ([0009](0009-track-model.md), section 4). Home
  Assistant marks such an entity as `unavailable` or `unknown`. Dispatch-R never
  shows an old reading as if it were current.
- **A position that Dispatch-R asked for is not a reading.** If a switch has no
  feedback, Dispatch-R records the position it asked for (HW-18). On a screen, a
  switch without feedback looks the same as a switch with feedback.
- The shared module that defines the abilities is `dispatchrr-hardware`. Each
  connection is a module that depends on it (0001, section 6). See
  [0003](0003-label-codes-layouts-and-licenses.md) for how LocoNet is licensed
  and credited.
- The simulator offers every ability. Tests can tell the simulator to drop its
  link, refuse a command, or lose an answer.

## 2. Sending commands

- **Only the newest speed for a locomotive waits to be sent.** If a person turns
  a knob quickly, the steps along the way are dropped. An old speed never
  arrives after a newer one.
- **Each command is sent once. Only a stop may be sent again** (0001, section
  1). If there is no answer, the connection reports that, and does not send the
  command again. A speed of zero counts as a stop. The connection sends it as an
  ordinary speed, and the train slows down at the rate set in its decoder. The
  connection repeats a speed of zero that is not confirmed, in the same way as
  the stop of one train (section 3).
- **Some command stations let go of a locomotive that nobody commands.** The
  LocoNet specification gives about 200 seconds. While one of Dispatch-R's
  throttles or programs holds a locomotive there, the connection asks the
  command station for the locomotive's speed and sends that same speed back. If
  a newer speed is waiting, the connection sends the newer speed instead. If the
  command station does not answer, or another locomotive is now in the slot, the
  connection sends nothing. Whoever holds the locomotive then sees a warning
  that the command station may let the locomotive go. A stop throws away a
  waiting repeat, and no repeat is sent until the stop is confirmed.
- **A command station can hold only so many locomotives.** If its list is full,
  the connection refuses the next locomotive and the person is told why.
- On LocoNet, a locomotive that a handheld throttle holds stays with that
  throttle (UI-26). Dispatch-R only ever sets such a locomotive's speed to zero.
- The crate for each protocol names each message and its parts. The connection
  module describes them in plain words from its translation files, for people
  who watch a connection (HW-21).

## 3. Stopping trains

Every connection can stop every train, and can stop one train alone. Both stops
use the emergency-stop step that DCC gives each locomotive, which sets the speed
to zero at once, without momentum.

### Every train

1. The connection throws away every movement command that is waiting.
2. It sends the stop to every locomotive that the command station lists and to
   every locomotive that Dispatch-R was driving through this connection. Moving
   locomotives go first.
3. It checks that the command station has reported each one at zero since the
   stop.
4. If a locomotive is not confirmed, the connection sends its stop again.
   Sending a stop twice does no harm. If someone at a throttle drives the
   locomotive in the meantime, the connection sends no more stops to it.
5. After three seconds, every screen names each locomotive that is still not
   confirmed, so that someone can switch track power off.

| System | The stop |
|---|---|
| DCC-EX | `<!>`, which stops every locomotive on the command station's list. Then an emergency stop for each locomotive that Dispatch-R was driving, because a command station that has restarted may have lost its list |
| LocoNet | An emergency stop in the slot of every locomotive. If the connection cannot read every slot, it sends `OPC_IDLE` first, which stops every decoder at once and pauses the track |
| Home Assistant | Nothing to send, because it reaches no trains |

- **The connection checks that a pause took effect.** If the connection cannot
  read a locomotive's slot, the pause may be the only stop that reaches that
  locomotive. The connection reads the track status while it sends the other
  stops. If three seconds pass and the command station has not reported that the
  track is paused or off, every screen warns that the stop may not have reached
  every train there. Someone can then switch track power off.
- **The stop goes to each LocoNet slot because of what `OPC_IDLE` leaves
  behind.** Nobody can drive on a paused track, but HW-10 lets a person at a
  throttle carry on. [Digitrax](https://www.digitrax.com/) also documents that
  trains take up their old speeds when the pause ends.
- LocoNet's published specification describes up to 120 slots, and a newer
  command station can have 400. Some locomotives may then be in slots that the
  connection cannot read.
- **A LocoNet consist is stopped and checked through its top locomotive.** The
  slots linked to it hold no speed, so they count as stopped with it.
- **A paused track counts as track power off.** The pause can come from
  Dispatch-R, a handheld throttle, or another program. Every locomotive that
  Dispatch-R drives on that track is then set to zero (HW-15).
- **Ending a pause counts as switching track power on** (0004, section 11).
  Before track power comes on, the connection sets every locomotive it can reach
  to zero. If it cannot confirm one, the person is told that trains may start.
- LocoNet carries about 250 short messages a second. Sending a stop to 120 slots
  takes about half a second of LocoNet's time, and reading them all back takes
  more than a second.
- A command station can run trains by itself, as DCC-EX does with an
  [EXRAIL](https://dcc-ex.com/exrail/index.html) sequence. Such a sequence may
  start a train again after the stop. The sequence is outside Dispatch-R, as a
  handheld throttle is (HW-4), and the train is shown moving. The page that sets
  up a DCC-EX connection warns that a sequence can undo a stop.

TODO: add a setting that switches a command station's track power off if a stop
there is still not confirmed after a set time. At first, the setting is off. The
setting is needed when nobody is at a screen to see which train is still
running.

### One train

To stop one train, the connection throws away every waiting movement command for
the locomotives of that train. It sends the stop before every other command that
is waiting. If another stop is already waiting, that stop goes first. A speed
for that train may still arrive after the stop. If that speed was checked before
the stop, the connection refuses it.

The connection stops the locomotives of that train and checks that the command
station has reported each one at zero. If one is not confirmed, the connection
repeats the stop until someone drives that locomotive again. After three
seconds, every screen names it.

## 4. Losing a connection, and getting it back

- **Each connection asks its hardware a harmless question every second.** After
  five seconds with no answer, the connection counts as lost. The question goes
  to the command station itself, because a network bridge can stay up while the
  command station is off.
- Every screen then shows what was lost.
- **If Dispatch-R is driving any train and loses a connection that trains depend
  on, it makes the emergency stop through every other connection** (HW-17).
  Trains depend on these things:
  - hardware that sends commands to locomotives, such as a command station;
  - anything that switches or measures track power, such as a circuit breaker or
    a smart plug that feeds the track;
  - a detector, or any other sensor that may tell a program or a signal where a
    train is;
  - a switch, the bridge of a turntable, or any other track that moves;
  - a signal.
- **The list covers only the devices that the layout uses.** A Home Assistant
  install can have thousands of other devices in the same house. If a helper is
  lost, Dispatch-R looks at the devices on every connection that the helper
  runs.
- **If Dispatch-R cannot tell whether trains depend on a device, it assumes that
  they do.** A flow outside Dispatch-R may use a sensor to stop its train, and a
  smart plug may feed the track. Each sensor and each plug counts until someone
  records that no train depends on it. A device with no recorded type counts
  too. The office lists these devices, so that someone can fill in what is
  missing. The server shell keeps a list of the connections that trains depend
  on, so that it can make the stop without waiting. A connection is on the list
  if one of its devices counts. If the shell does not have the list yet, it
  assumes that trains depend on every connection.
- If a lost connection has only devices such as lights and speakers on it, the
  trains keep running. If a program was driving a train through that connection,
  the program loses that train ([0010](0010-train-safety.md), section 3).
- **When the hardware answers again,** the connection does these things in
  order:
  1. If a stop is still to be made, stops at once every locomotive that
     Dispatch-R was driving there. On DCC-EX, it sends `<!>` first, which also
     stops every other locomotive on the command station's list. On LocoNet, it
     asks again for the slot of each locomotive, because the slot may have
     changed. It does not pause the track in this step.
  2. Finds out what is there and what it can do.
  3. Finishes the stop, by the steps in section 3. If a locomotive's stop is
     already confirmed, the connection does not send it again. If someone has
     driven a locomotive since step 1, the connection leaves that locomotive
     alone.
  4. Reads track power, the locomotives, and the switches and sensors.
  5. Accepts requests.
- If a stop is still to be made and step 2 takes more than three seconds, every
  screen warns that the stop may not have reached every train there. The
  connection goes on trying.
- **The connection carries out a new stop at once, even before all five steps
  are done.** It accepts no other request until then.
- **If someone disconnects a command station while Dispatch-R is driving a
  train, the connection stays open until the command station has confirmed the
  emergency stop** (HW-14). Until then, the connection accepts no command to
  move a train or switch track power on. If a locomotive's stop is not confirmed
  after three seconds, Dispatch-R gives up the disconnect. The connection stays
  open and accepts commands again, so that someone can drive or stop every train
  there. Whoever asked to disconnect is told the name of that locomotive, and
  can still choose to disconnect.
- If Dispatch-R shuts down while it is driving a train, it makes the emergency
  stop first. It waits up to three seconds for the stop to be confirmed, and
  then ends. If a train's stop was not confirmed, that train stays on the list
  of trains being driven. At the next start, Dispatch-R does the same as after a
  crash (0001, section 4).
- **Opening a USB connection restarts some command stations,** such as DCC-EX on
  an [Arduino](https://www.arduino.cc/) board. After any gap, the connection
  reads everything again. Before the person connects such a command station, the
  screen shows that it may restart.

TODO: decide whether Dispatch-R stops the trains if the server freezes but does
not exit. A helper stops its trains when the server falls silent. If the server
freezes, a command station that is plugged into its computer keeps every train
at its last speed. No screen can stop those trains.

TODO: try the limits in this record on real command stations, over Wi-Fi as well
as cable. If five seconds is too short, a weak signal stops every train for no
reason.

## 5. Switches and sensors

HW-18 counts a switch without feedback as lined once the command station accepts
the command. Each system shows that in its own way:

| System | Accepted | Refused |
|---|---|---|
| DCC-EX, for a switch set up in the command station | it answers with the new position | it answers `<X>` |
| DCC-EX, for a plain accessory address | no answer is documented, so the command counts as accepted if the command station still answers its next question | not reported |
| LocoNet, asked with `OPC_SW_ACK` | it answers that it took the command | it answers that it is full |
| Home Assistant | the entity's new state arrives | the action returns an error |

- If a command is refused, or an expected answer does not come, the switch's
  position is not known, and the screen shows that.
- When a connection comes up, it asks for the state of each sensor. A sensor
  that cannot be asked is not known until it next reports.
- Some readers report which locomotive is in a section. If the reader reports
  nothing, that does not show that the section is clear.

## 6. Which decoder writes the hardware confirms

| Where | DCC-EX | LocoNet |
|---|---|---|
| Programming track | confirmed: the answer holds the value, or -1 if the write failed | confirmed if the command station reports the result: the answer names what failed, such as no decoder found. Some command stations accept the write and never report |
| Main | no answer | confirmed only if the command station and the decoder can both report back |

A write that the hardware cannot confirm waits for a person or a program to
confirm it (HW-19). The decoder record covers the rest of programming.

## 7. The fast clock

- Dispatch-R's clock leads. A connection with the clock ability passes on the
  time and speed, so clocks on the layout show the same time. If something else
  changes a command station's clock, Dispatch-R's clock carries on and the
  office shows the difference. Dispatch-R does not set that clock back at once.
  If it did, Dispatch-R and the other program could keep changing the clock back
  and forth.
- **A person can pick one command station's clock to lead instead.** Dispatch-R
  then follows its time and speed. Picking it needs the permission to move
  trains, because trains on the timetable may set off.
- If Dispatch-R restarts, or someone stops its clock, the clock runs again only
  when someone starts it in Dispatch-R. If a command station's clock leads and
  is running, Dispatch-R's clock still waits for someone to start it (UI-20).
- The model date is always Dispatch-R's.

## 8. Helper machines

- **A helper is a computer near part of the layout that runs Dispatch-R as a
  helper.** A helper and its server run the same version of the program. A
  helper runs only connections. The layout's folder, the sign-ins, and the web
  page stay on the server.
- **A helper calls the server.** Someone who may manage connections makes a code
  in the office, and the helper uses the code once. The helper then has a token
  that is good only for being that helper, on the local network (ACC-6).
- The server decides everything. The helper passes commands to its command
  stations and passes back what they report.
- **The helper and the server send each other a message every second.** In each
  of its messages, the server reports whether Dispatch-R is driving any train on
  the layout. A command to move a train or switch track power on also counts as
  driving, until the next message. If no message reaches the helper for five
  seconds and Dispatch-R was driving, the helper makes the emergency stop on its
  command stations. The trains there stop even when the server has crashed or
  lost its power.
- **A stop that a helper made by itself is reported to the server.** The server
  may never have noticed that the link was silent.
  - The helper gives the stop a number. It puts that number in every message
    until the server answers that it has the number.
  - Until the server answers, the helper passes on no command to move a train or
    switch track power on.
  - If the same number arrives more than once, the server acts on it only the
    first time. If the server still counted the helper as connected, it now
    counts the helper as lost. In that case, it also makes the emergency stop
    for a lost connection (section 4), even if every train has already stopped.
  - The helper's command stations do not get this stop again, because the helper
    has already made it.
- Removing a helper disconnects its command stations. If Dispatch-R is driving
  any train, the emergency stop goes out first, and the token ends afterwards
  (HW-14).
- The office lists each helper with what it runs, its state, and when it was
  last heard from (HW-17). It also lists the USB devices the helper has found,
  so that nobody has to know a port name.
- **A plain network bridge works too,** such as the IoTT Stick or a program that
  shares a serial port. Nothing of ours is installed there, so it cannot stop
  trains by itself. The office shows that beside the bridge.

## 9. At both ends of the size range

- **A shelf of cars or a circle of track:** one connection, or only the
  simulator. No helper and no setting from this record is needed.
- **The largest layouts** (ARCH-8): LocoNet carries at most about 250 speed
  commands a second, so a layout with 1,321 trains needs many command stations.
  Every command station has a connection of its own, so a stop reaches them all
  at once.

TODO: try the stop on a real DCC-EX command station and a real LocoNet command
station. The rules in section 3 come from their public documents, and a wrong
detail there could leave a train running. Try these cases too:

- whether a Digitrax DCS210+ or DCS240+ at its factory settings ignores
  `OPC_IDLE`;
- what a throttle with a knob does right after a stop;
- what a command station does with a speed that is set while track power is off;
- whether trains start when a command station switches power back on by itself
  after a short circuit;
- whether checking a stop on 400 slots takes more than three seconds;
- what an EXRAIL sequence does while DCC-EX's `<!P>` has every train paused, and
  after `<!R>` resumes them. Once someone has tried this, the stop may be able
  to use `<!P>`.
