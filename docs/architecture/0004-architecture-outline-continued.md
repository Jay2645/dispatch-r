# 0004. Architecture outline, continued

**Status:** Accepted

This record holds sections 9 to 15 of the architecture outline, continued
from [0001](0001-architecture-outline.md) so that neither file grows too
large to work with. The sections keep their numbers. The words used here,
and the decisions they rest on, are in 0001.

## 9. Entry points, sign-in, tokens, and adapters

### Entry points

- Each entry point is a separate listener: the same-computer entry point
  (for a screen on the computer that runs Dispatch-R, and reachable only
  from that computer), plain http on the local network, HTTPS from the local
  network, and HTTPS from the internet.
- **No entry point serves anything without sign-in or an invite,** and no web
  request is ever treated as coming from nobody in particular. The complete
  list of exceptions:
  - the sign-in page, and the page for using an invite;
  - the page where the one-time setup code creates the first sign-in, which is
    never offered over the internet;
  - the page for a forgotten password, where a one-time link from the data
    folder signs a browser in, which is never offered over the internet;
  - the calendar link: long, unguessable, replaceable, and offered on the
    local network only unless the user opens it up;
  - roster pictures for throttle apps, on the local network only;
  - Quit, from the page that Dispatch-R opened itself on its own computer
    (section 14);
  - the page that a copy on a USB stick opens itself on its own computer, for
    the person who was signed in there last (section 14);
  - the web addresses that Dispatch-R offers for signing in an assistant. These
    addresses work only over HTTPS. See "Signing in an assistant" below;
  - the files the web page is made of (its code, loader, styles, and
    translations), which carry nothing about any layout;
  - once [AT Protocol](https://atproto.com/) sign-in exists, the few files and the return address it
    needs.

  The first read-only inventory screen is one temporary exception more
  (section 15).
- **A request belongs to the entry point it arrived at.** Nothing in the request
  can raise its standing. The standing can only be lowered. A request at the
  same-computer or plain-http entry point that carries a proxy's forwarding
  marks is refused. The marks mean that a proxy or a router has been pointed
  at the wrong place, and outside traffic would otherwise be treated as local.
- **The local entry points also check where a connection comes from.** The
  same-computer and plain-http entry points, and the open throttle protocols,
  refuse any connection whose source address is not a local one (or one of the
  ranges the user has named). A router or a container set up wrongly adds no
  forwarding marks, so this is a second, independent line of defense. If a
  network setup hides the real source address, this check cannot help, and the
  install guide has to say so. Some container setups do that. A proxy or a
  tunnel that runs on the Dispatch-R computer itself hides the real source
  address, because all its connections come from that computer. The security
  review that comes before Dispatch-R is first opened to the internet checks
  both lines of defense by name.
- **Every entry point checks which address a request was sent to and which
  page sent it,** and refuses one that another site's page has made the
  browser send. The same-computer entry point needs this most: any web page open
  on that computer can try to reach it.
- The two HTTPS entry points answer only to a reverse proxy that presents that
  entry point's secret. If Dispatch-R holds the certificate itself, with no
  proxy, that listener follows the rules for the internet.
- **The local HTTPS entry point starts switched off,** and is switched on only
  once the proxy is known to send it local visitors and nobody else. A proxy
  that cannot tell the two types of visitor apart sends everything to the
  internet entry point. The check made from outside before Dispatch-R is
  opened to the internet tries the local HTTPS entry point as well.
- **The link between a proxy and Dispatch-R carries everything:** passwords
  as they are typed, every session, and every token. If the two are on
  different computers, that link is as open as any other plain http on the
  network between them. The install guide has to say how to encrypt it.
- A computer with no screen of its own, such as a container, has the
  same-computer entry point switched off.
- **One setting decides whether risky actions work over the internet.** These
  are the risky actions:
  - editing or approving a flow or a script;
  - opening the [Node-RED](https://nodered.org/) editor;
  - letting every script run without asking;
  - installing or changing a plugin or an extension;
  - approving a network share.

  The first four can run code on the computer that runs Dispatch-R. Approving a
  network share is risky for another reason. Dispatch-R runs under a user
  account on the computer. Dispatch-R uses that account to sign in to the share.
  If the share belongs to an attacker, the attacker can collect that sign-in.

  One setting allows every action in this list. The setting is off at first.
  Whoever holds the permission "Allow risky actions over the internet" (0011,
  section 4) can turn it on, and only from the local network. While the setting
  is off, nobody can do these things over the internet. Dispatch-R refuses these
  requests even from a person who is signed in. It also refuses them from a
  program that has a valid token.
- **The open throttle protocols are never offered over the internet.**

### Sessions

**The entry point decides what may be done. How a session was made decides
which entry points will accept it.**

- **A password can be typed at any entry point,** including the entry point that
  uses plain http on the local network. Anything typed over plain http can be
  read by whoever is listening on that network. Signing in with a pairing code
  or an invite is safer where strangers share the network, as at a show.
  The sign-in page warns people when the connection is not encrypted.
- A session made over **plain http**, however it was made, is good at the
  plain-http entry point only.
- A session made by a full sign-in at **either HTTPS entry point** is good at
  both. The web page on a phone, signed in on the local network, keeps working
  when the phone leaves. If risky actions are not allowed over the internet, the
  page does not offer them there.
- **The person who makes an invite can choose the entry points where it works.**
  If the person leaves that open, the invite works only at the entry point where
  it is first used. A guest invited on the local network is then not also let in
  from the internet. By default, a guest's short code works only on the local
  network. The person who made the code can also let the code work over the
  internet (ACC-10).
- A session made at **the same-computer entry point** is good there only.

### API tokens for programs

[Home Assistant](https://www.home-assistant.io/), Node-RED, an assistant,
and any script a person writes use the same interface as the web page, and
none of them can type a password. Most of them use ordinary API tokens. Some
assistants cannot use a token. See "Signing in an assistant" below for how those
assistants connect.

- **A token has a name and its own set of permissions,** chosen when it is made:
  read the inventory, drive trains, change settings, manage connections, and so
  on. It need not match any person's role. Making a token needs the permission
  "Make API tokens", and pairing a device needs the permission "Pair a device"
  (0011, section 4). A person's new sign-in gets both. If the maker of the
  sign-in does not hold one of the two, the new sign-in does not get that one.
  The maker can also leave either one out.
- **A token can be taken away at any time** without disturbing the others, and
  can be given an end date. A program may be driving a train when its token is
  taken away or runs out. Dispatch-R then stops that train right away.
  Dispatch-R also stops each train that could reach the program's train (section
  11). Everything sent afterwards with that token is refused, even a stop
  (ACC-6). A token is shown once when made, and kept only in a form that cannot
  be read back.
- **Each token is a requester in its own right,** so the rules and the history
  can tell which program did what.
- **A new token works from the local network and from the internet.** The page
  for making a token has an obvious switch that limits the token to the local
  network. The switch is off until someone turns it on. The page works the same
  way over plain http and over HTTPS. If someone makes a token over plain http,
  anyone who is listening on the local network can copy the token. The copy
  stops working when someone revokes the token or when the token runs out.
- **A token may be allowed to make other tokens.** If someone gives an assistant
  the permission "Make API tokens", the assistant can set up another connection
  by itself. It can join Dispatch-R to Home Assistant, for one, with nobody
  copying a key by hand. These limits apply:
  - it can pass on only permissions it holds itself, never more;
  - a token it makes can be used in no more places than it can, and lasts no
    longer. A token that works only on the local network can never make one
    that works over the internet;
  - every token it makes is listed under it, and taking the parent away takes
    those away too. A connection that an assistant's token set up, to Home
    Assistant for one, ends when the assistant's token does, and its trains
    are stopped (section 11). If a token was made by another token, the office
    shows which token made it;
  - a new token gets "Make API tokens" only if whoever makes the token gives it
    that permission.

### Signing in an assistant

Some assistants cannot use an API token. They use the
[sign-in from the MCP standard](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)
instead (ACC-13).

- **A person approves each assistant.** Approving one needs the permission "Make
  API tokens" (0011, section 4). The assistant sends the person to a Dispatch-R
  page. The person signs in there and sees the name and the web address of the
  assistant. The person then picks the assistant's permissions. A person can
  give an assistant only the permissions that the person has.
- **Dispatch-R treats the approval as an API token.** The approval appears in the
  list of tokens and follows every rule in "API tokens for programs". A person
  can revoke the approval at any time. A person can also give the approval an end
  date.
- **The assistant holds a temporary key.** The assistant renews the key as it
  works. The approval is still valid after the key runs out. If the assistant is
  driving a train at that moment, the train keeps running.
- **Dispatch-R slows down repeated failed sign-ins.** An assistant that is
  already approved keeps working at full speed.
- **An approved assistant can connect from any network address.** Some assistants
  run on the servers of the company that makes them. The company can change the
  addresses of those servers at any time. The page for approving an assistant has
  a switch that limits the assistant to the local network. The page for making a
  token has the same switch.

### Adapters

Every other way in is an adapter: the [WiThrottle](https://withrottle.com/) server,
[MQTT](https://mqtt.org/), the Home
Assistant integration, Node-RED nodes, the assistant interface, scripts,
plugins. An adapter does two things only. It works out the requester as well
as its protocol allows, and it turns what it receives into requests for the
permission check. It has no abilities of its own.

**An adapter can start with the program.** For example, the WiThrottle
server can be set to start by itself whenever Dispatch-R starts. Throttle apps
then find the server without anyone opening a screen.
[JMRI](https://www.jmri.org/) has a similar setting. In JMRI, a person can add
the WiThrottle server to the list of things that run at startup.

**The open throttle protocols are the stated exception to sign-in.**
WiThrottle and similar protocols have no way to sign in. Club members must still
be able to use the throttle apps they know. These rules cover those apps:

- a device on an open protocol is a requester with a *device role*: owner,
  member, or guest, and an unknown device is a guest. A device role covers
  only what a throttle may do over that protocol. The role called owner gives a
  device nothing outside that protocol;
- a device names itself, so its role is for convenience and cannot keep
  anyone out. For this reason a limited throttle for the public is offered
  as a web page only;
- these protocols are offered on the local network only and never through a
  proxy or over the internet.

### Requesters

A requester is: who (a person, a shared computer, or a named program,
automation, or integration), what they are allowed (a role, or a token's
permissions), the device, and the entry point or adapter they came through. A
script, a flow, and an assistant are each a requester in their own right, so
that the history shows which of them did what. For permission, the check never
asks whether a requester is a person. The difference counts when a train is
stopped. A shared computer counts as a person there, because a person is at its
keyboard. An emergency stop ends the leases programs hold and leaves a person's
throttle alone (section 11). After a person stops one train, programs wait until
the train is given back ([0010](0010-train-safety.md), section 3).

## 10. Hardware

- **A connection is a path to a command station or a bus.** Each connection is a
  module that offers some of a set of abilities: throttle, track power,
  accessories, sensors, programming, clock, and measurements such as speed and
  current. The set is defined in one place, and it grows only there. That place
  is a shared module of its own. Every connection and every module that drives
  hardware lists that shared module as a dependency. A module that needs a
  reading asks for the ability, never for one manufacturer's crate.
- The server reaches a command station through a network bridge at the
  layout, a network port on the station, or a USB or serial cable. Over the
  network, nothing of ours has to be installed on a computer at the layout, so
  the server can live wherever it is always on.
- Several connections run at once, and two can lead to the same command
  station ([LocoNet](https://www.digitrax.com/support/loconet/home/) through
  a bridge, and the protocol made for that station). A large layout can use
  many command-station and bus connections, while one server keeps the
  layout. Some of those connections are reached through helper
  machines on the network, such as a small computer beside a section of
  the layout. The event stream keeps up with about 1,300 trains reporting
  where they are (HW-17).
- **A locomotive is not tied to a connection.** The same locomotive runs at
  home on one system and at a show on another with nothing to change in its
  record.
- **Each computer's settings name the one connection that drives
  locomotives** on each command station it can reach. If two connections
  lead to the same command station, only the named one sends throttle
  commands, so the two never give a locomotive conflicting orders. The other
  still listens. On a layout with several command stations, each locomotive is
  driven through exactly one. Either the computer's connection settings name
  that command station, or the person taking a throttle picks it. A command is
  never sent to every station (UI-26). Who holds a locomotive belongs to the
  locomotive's address on its command station, whichever roster entry or
  typed address reached it. Choosing by where the locomotive is standing
  is a refinement for when the track model exists.
- **An accessory or a sensor is tied to a named system,** as in JMRI's tables.
  Each computer's connection settings match the name to one of its connections.
- The built-in simulated command station is a connection like any other, so
  everything can be built and tested with no layout.
- A connection is a stand-alone protocol crate plus a thin transport (network,
  serial, MQTT). What it reads from the layout comes back as observations,
  so a train run from a handheld throttle shows up on every screen.
- Home Assistant is also a connection: its lights, plugs, sensors, cameras, and
  speakers are accessories and sensors like any others.
- **Each manufacturer's connection stands alone** (0001, section 6). Nothing
  else is built on the assumption that it is present.

See [0008](0008-hardware-connections.md) for the commands each connection sends
and the work of a helper machine.

## 11. Safety

- **Emergency stop is one button that sets the speed of every train to zero.**
  Every screen that can move a train has the button (HW-10). The stop is never
  refused when it comes from a valid source (0001, section 1). If a broker held
  a stop back while its link to Dispatch-R was down, that stop is dropped
  (below). Dispatch-R makes the same stop itself when it has to stop its own
  trains (below). When someone presses the emergency-stop button in a throttle
  app, and the press arrives over an open protocol, Dispatch-R carries it out as
  this stop, though the protocol itself asks only for that app's trains to stop.
  A handheld throttle that talks straight to the command station is outside
  Dispatch-R, and its stop button does whatever the command station makes of it.
  Track power stays as it was, wherever the command station allows (0001,
  section 6).
- **The stop does not wait in the line.** Like any request it comes in through
  one of the ways in (section 9), and only the line is skipped. The server
  shell checks that the stop comes from a valid source, from what the shell
  already holds about the requester, without waiting for the layout's task. The
  stop goes straight to every hardware connection. The layout's task is told
  afterwards. Each connection sends it at once and throws away every movement
  command it had queued. A movement command that passed the permission check
  before the stop is never sent after it.
- **The stop is announced as an event,** like anything else that happens, so it
  reaches every screen, automation, and integration.
- **It ends every lease held by a program.** The server shell ends them at the
  moment the stop goes out, not when the event reaches the layout's task. An
  automation, a flow, a script, or an assistant that was driving a train cannot
  carry on from where it was: a speed change sent on the old lease is refused.
  It has to ask for the locomotive again, and it is given one only once the
  stop has been cleared (below). A person at a throttle is not affected. When
  they move it, the train moves.
- **An emergency stop stays in force until it is cleared.** Clearing it is a
  deliberate request with a permission of its own. The request can come from a
  button, a spoken command, or a program that holds the permission. A
  script that holds the permission may have stopped everything because it
  detected a derailment. That script can clear the stop once the
  derailment has been dealt with. Until then no program is given a
  locomotive. That the stop is standing, and that it has been cleared, are both
  announced as events.
- **A lease is a person's or a program's.** A person's is one held by a throttle
  someone is working by hand, which is either a throttle page in a browser or a
  throttle app on one of the open protocols. A program's is one held through a
  token, or by an automation, a script, or a flow. What comes in with no sender
  named, as over MQTT, counts as a program's ([0010](0010-train-safety.md),
  section 2).
- **A controller holds a lease on what it controls.** A throttle page on a
  phone, a remote operator, and a running automation each hold a lease on their
  trains. A lease ends when the controller's connection goes away (for a
  throttle page driven with a game controller, also when that controller
  is unplugged, runs flat, or switches itself off), or when the
  requester loses the permission to drive: a token is taken away or runs out,
  its parent token is taken away, or the person behind a token or an
  automation loses that permission. If a train's lease ends and nobody has taken
  the train over, Dispatch-R stops the train.
- **A locomotive can be taken over.** One held on another of Dispatch-R's
  throttles (a throttle page or a throttle app) can be taken over by the
  dispatcher or stolen by another throttle. The locomotive keeps the speed and
  direction it had and answers the new throttle from then on. Whoever held it is
  told, and nothing else on the old throttle changes. The takeover ends the old
  lease without stopping the train. One held on a handheld throttle of the
  command station stays with it. One a program holds cannot be taken: the
  automation is stopped first by someone allowed to (UI-26).
- **How much is stopped depends on who was driving.** Driving a train means
  having last commanded it through Dispatch-R, until it is next seen at zero,
  however it came to stop, or is seen to have been taken over by a handheld
  throttle. After a crash, it also ends when someone closes the message about
  the train (0001, section 4). The list in 0001, section 4 records the
  locomotives driven in this sense. A lease on a locomotive that is standing
  still ends quietly, and nothing is stopped. If a program's lease ends while
  the program is driving a train, Dispatch-R stops that train. The train may
  stop where nobody can see it. Another train could then run into it. Dispatch-R
  also stops each train that could reach the program's train. All the other
  trains keep running. If Dispatch-R cannot tell which trains could reach the
  program's train, Dispatch-R makes the emergency stop. See
  [0010](0010-train-safety.md), section 3, for this stop. When the lease was a
  person's, only that person's trains are stopped by default. Someone in the
  room knows where their train is and can tell the others. A setting makes that
  the full stop as well. Remote operators are not in the room to see where their
  train is, so the full stop is the default for them. Remote here means a
  controller whose connection is arriving through the internet entry point at
  the time, wherever its session was first made. Someone out of sight but on the
  local network counts as in the room.
- **A connection that drops while Dispatch-R is driving trains through it leaves
  them running where no throttle and no stop button can reach them.** If
  Dispatch-R loses a connection to the layout while it is driving a train, every
  screen shows at once what was lost. If trains depend on a device on the lost
  connection, Dispatch-R makes the emergency stop at once. The stop goes out
  through every connection that still works. The lost one gets the stop the
  moment it is back, before it accepts anything else (HW-17). Section 4 of
  [0008](0008-hardware-connections.md) lists what trains depend on. A helper
  machine that loses the server stops its trains without waiting
  ([0008](0008-hardware-connections.md), section 8).
- **A command that was waiting when a link came up is never acted on.** A broker
  can hold a message and hand it over the moment Dispatch-R connects. Such a
  message has no time on it. An adapter acts on a movement or power command only
  if it saw it sent after both its link and Dispatch-R were up. Anything held
  back from before is dropped and reported, which is what keeps a restart from
  starting a train. A stop that was waiting when the link came up is dropped and
  reported too. Every screen shows at once that a stop was dropped. Every other
  stop is carried out, even if the sender's program may have sent it late.
- **Every way in has to say what holds its lease.** A sender with no connection
  of its own to keep alive (a command over MQTT or from Home Assistant, a
  one-shot script, an assistant's single call) is covered by its adapter's link.
  The lease outlasts the one message, and lapses when the broker or the
  integration drops off. A speed set from a Home Assistant dashboard holds for
  as long as Home Assistant is connected. An assistant's lease is held by the
  assistant interface and outlasts the conversation. When the conversation ends,
  a train the assistant has set moving keeps its speed. A flow which dies behind
  a broker that stays up, or an assistant whose conversation has ended, is not
  noticed. The train keeps its last speed, as it would under any throttle left
  alone. A time limit can be set on an adapter's link by those who want that
  caught. The limit is off unless someone sets it. A program that drives trains
  through the public interface with a token of its own, without such an adapter,
  has to keep its lease alive itself. It does so by holding the event stream
  open or by renewing on a timer. See [0010](0010-train-safety.md), section 2,
  for the times. Section 3 of 0010 has a table of what happens to a train if the
  program that drives it stops working.
- **When Dispatch-R itself has to stop a train, it usually stops every train.**
  Not every part of a layout can be seen. A train can stop where nobody can see
  it. If the other trains kept running, one of them could hit it. An emergency
  stop sets the speed of every train on the layout to zero. If someone is
  running a train from a handheld throttle, that train stops too. Dispatch-R
  makes an emergency stop in each of these cases:
  - A module that is driving trains is switched off.
  - While Dispatch-R is driving any train, it loses a connection that trains
    depend on (above).
  - Someone disconnects a command station, or switches a connection module off,
    while Dispatch-R is driving any train. Dispatch-R asks the person to
    confirm. Dispatch-R then sends the stop through every connection. The
    connection that is about to go away gets the stop too. Only then does
    Dispatch-R let that connection go (HW-14).
  - Track power goes off while a program is driving a train on that track
    (below).
  - Dispatch-R is told to shut down or restart while it is driving any train.
  - The computer gives notice that it is about to go to sleep while Dispatch-R
    is driving any train.
  - Dispatch-R comes back from a crash within the time limit and finds that it
    had been driving a train (0001, section 4).

  If the last command to a train came through Dispatch-R, Dispatch-R counts that
  train as its own. The command can come through any entry point or any adapter.
  If Dispatch-R is not driving any train, it does not stop any train. In that
  case, a shutdown or a crash leaves the layout as it was. A computer that goes
  to sleep changes nothing either. If a program's lease ends while the program
  is driving a train, Dispatch-R stops that train and the trains that could
  reach it (above). One setting makes Dispatch-R stop every train when a
  person's controller drops off. If that setting is off, Dispatch-R stops only
  that person's trains. If track power goes off under a train that a person is
  driving, Dispatch-R sets the speed of that train to zero (below). Dispatch-R
  leaves the other trains alone.
- **Dispatch-R does not update or restart itself while a train is moving,**
  whether it moves that train itself or detects the train being run from a
  handheld throttle. When something outside it orders it to stop while it is
  driving trains (the operating system, a container, a person), it makes that
  emergency stop first.
- **Every switch and signal Dispatch-R controls is interlocked as HW-18 sets
  out,** for every change that reaches one, whatever asked for it. The actions
  that a module or plugin takes by itself are interlocked too. The interlocking
  is checked in the line, so no way in goes around it. Paths that reach the
  track without Dispatch-R are outside it. See [0010](0010-train-safety.md),
  section 5, for the rules.
- **Switching track power on needs the same permission as moving trains,**
  because a command station can start trains again when it powers up.
- **Starting the fast clock, changing its speed, date, or time, or switching
  its module on, while trains run by it needs it too,** because trains on the
  timetable may set off. After a restart the fast clock comes back
  stopped (UI-20).
- **When track power goes off, every locomotive Dispatch-R drives on that
  track is set to zero,** so that power coming back on starts none of them.
  If a program was driving a locomotive on that track, Dispatch-R makes the
  emergency stop (HW-15).
- **Bad-ordering a locomotive that is being driven never takes it off its
  throttle.** The bad order is recorded at once, and the locomotive stays on
  the throttle until it has stopped. Only then can it be released, and no
  other locomotive is put on the throttle unless the person picks one (HW-16).
- **A throttle's brake has an emergency position of its own,** which stops at
  once every locomotive the throttle drives together as this train and
  sets this throttle's speed to zero. Moving the handle out of it then
  starts nothing. The brake stops that train only. The emergency stop of
  every train is the button above (UI-4).

TODO: decide what a throttle does while track power is off. A driver can turn
the knob then. If the command station switches power back on by itself, that
driver's train may start.

See [0010](0010-train-safety.md) for the rules themselves: who may do what,
speed caps, and time limits.

## 12. The rules for storage

Record [0007](0007-saving-changes-to-a-layout.md) works out these rules in
detail:

- For anything the layout's home program can represent, the home program's data
  is the record, written the way that makes the most sense to that program
  ([0006](0006-reading-and-saving-a-layout.md)). While a change waits, the new
  value that Dispatch-R saved is the record. The next point explains when a
  change waits. The rest of this section uses JMRI as the example. The rules in
  this section hold for every home program.
- **An area set read-only is never written, whatever is asked.** If a change
  needs the home program's files and those files cannot be written now,
  Dispatch-R saves the change in its own database. The change waits there until
  Dispatch-R can write it to the home program's files. An addition, a change,
  and a deletion can all wait. Dispatch-R never refuses a change only because
  the home program's files cannot take it now. A track warrant never waits.
  Dispatch-R issues or releases a warrant only after a copy of the database with
  that change is in the layout's folder. A second Dispatch-R that opens the
  folder then finds the warrant. If the copy cannot be written, Dispatch-R takes
  the change back and refuses the request (0001, section 5). Record 0007,
  section 7 has the rules for a change that waits.
- **When a file changes outside Dispatch-R, what happens depends on what
  Dispatch-R was doing with it:**
  - If Dispatch-R only reads the file, Dispatch-R loads the new version.
  - A file that is caught in the middle of someone else's save, missing, or not
    readable is not a change at all. Dispatch-R tries the file again and keeps
    the last good copy. The file is never shown as an empty layout.
  - A file Dispatch-R writes, changed by another program, trips the write guard.
    Dispatch-R stops writing, goes read-only, and warns. Once the other program
    has stopped using the files, a person confirms which version is accurate
    (0007, section 3). Dispatch-R does not quietly accept the loss and it does
    not knowingly overwrite.
- **The guard has a limit, stated plainly.** JMRI takes no locks on the files it
  writes, so a lock cannot keep the two programs apart. Dispatch-R can only
  check whether a file has changed. It checks again immediately before every
  save. It also keeps a backup of the copy that it replaces. If another program
  saves the file in the instant between that check and the write, Dispatch-R can
  still overwrite that save. Such a loss can only happen while two programs are
  writing the same file. Sharing a folder by area is meant to prevent that.
  Making the backup from the file as it is at the moment of writing keeps the
  overwritten copy in nearly every case. The method is in 0007, section 2.
- **JMRI lets a profile keep its user files or roster somewhere else,**
  and its user files in a different place on each computer. Dispatch-R reads
  where they are from the profile and never assumes. Record 0007, sections 7
  to 9 cover a layout whose parts lie outside its folder.
- **A save that fails is never hidden.** The layout goes read-only, the person
  is told, and the change waits. If Dispatch-R cannot save the waiting change
  either, the change is listed as not saved. No screen shows a layout change as
  done until the change is on disk.
- The facts that only Dispatch-R keeps go in a database on the computer that
  Dispatch-R runs on. Dispatch-R puts a copy of the database in the layout's
  folder a few seconds after a change (0007, section 7).
- **A folder stays in the version of JMRI's file formats it was found in.**
  Dispatch-R never upgrades one silently. The JMRI that was using the
  folder can still open it.
- **Unknown content survives.** JMRI's files are edited as a whole document in
  which the parts Dispatch-R uses are changed and everything else is carried
  through. They are never read into a fixed set of fields and written back out,
  which would silently drop what a newer JMRI added.
- Each file is saved whole. Nothing in the folder needs a lock, a change
  notification, file permissions, or links between files, because a network
  share may provide none of them. To find changes made by other programs,
  Dispatch-R checks the files again.
- Changes are gathered for a moment and written together, and always written
  before the folder is handed over or the program stops. A request is answered
  only once its change is on disk (0001, section 1). A change that waits is on
  disk too.
- **While a layout is checked out, the home copy is read-only** to Dispatch-R.
  If someone makes a change in Dispatch-R during that time, the change waits
  until the layout is back.
- **Checking a layout back in never replaces a home copy that changed
  unnoticed.** JMRI has no record of a check-out. The home copy may have been
  edited while the layout was away. Check-in compares it with what was checked
  out and asks before replacing anything.
- **The storage service divides the folder into areas** (operations, the roster,
  the layout tables, the panels), and each area can be set read-only. Dispatch-R
  divides a layout into these areas itself, and they do not follow from how JMRI
  lays out its files. A file is written only when every area in it can be
  written. Record 0007, section 9 lists the files of each area in JMRI. The
  subfolder `dispatch-r` is read-only only when the layout is handed over or
  checked out, or when another Dispatch-R has it. To share a folder with a JMRI
  that is still running, Dispatch-R writes only the areas it has been given.
- The whole layout is small enough to hold in memory: tens of thousands of items
  at the largest (ARCH-8). The database makes sure that a change is saved whole.
  Dispatch-R opens it only on its own computer, because a database that is in
  use needs locks. The copy in the folder needs no lock, because Dispatch-R
  never works in that copy.

## 13. The no-unsafe rule in the structure

- Every crate opts in to the workspace setting that forbids `unsafe`. The
  build has to check that none has left it out.
- If the plugin loader or the script engine cannot work without `unsafe`,
  each gets a small crate of its own for that code. Such a crate cannot
  inherit the workspace setting. It restates every other rule itself and
  allows `unsafe` only at named places. The build's check for `unsafe` then
  has to carry the list of these crates and fail on `unsafe` in any
  crate that is not on it. The list is capped at two, and a change to it is
  something a reviewer looks at.
- When choosing a dependency, a safe one is preferred.

## 14. Running Dispatch-R

- One executable with the web page built in. It needs two folders: the
  layout's folder and the install's data folder.
- On a PC it starts from an icon and has a visible Quit. It shows its pages in a
  separate window.
  [WebView2](https://learn.microsoft.com/microsoft-edge/webview2/) draws the
  pages on Windows. [WebKitGTK](https://webkitgtk.org/) draws them on Linux.
  Dispatch-R uses the copy that the system has. If the system has no such copy,
  or one that is too old for the pages, Dispatch-R opens the browser. On a
  computer with no screen, nothing opens. On Linux the window is a small program
  of its own. The server does not need WebKitGTK.
- At the first start, Dispatch-R writes `install.toml`, its settings file. The
  file holds the standard port. If another program already uses that port, the
  file holds a free port that Dispatch-R picked. Another program may use that
  port at a later start. If a person opened Dispatch-R from its icon and never
  set the port, Dispatch-R picks a free port again. The screen then shows the
  new address for phones. People have to sign in on their phones again. In every
  other case, Dispatch-R stops and gives the reason in its log. If a person
  opened it from its icon, the screen shows the reason too. At every start,
  Dispatch-R finds the local addresses of the computer by itself (section 9). It
  checks for new addresses while it runs. A person adds other names, such as one
  from a home router. For a container, a person adds the address of the computer
  that runs it.
- On a USB stick, the data folder and the layout's folder are beside the
  program. Dispatch-R finds both there at every start. The stick keeps a
  separate choice of hardware connections for each computer. On a computer that
  is new to the stick, Dispatch-R asks a person who is signed in which
  connections to use. It connects to none until that person answers.
- Quit is accepted only at the same-computer entry point (section 9). Quit needs
  no permission. The server handles it by itself, as it handles signing out. The
  request must come from one of two places:
  - a browser that is signed in there;
  - the page that Dispatch-R opened itself. Dispatch-R opens that page with a
    secret code that works once. In exchange for the code, the browser gets a
    cookie that works only for Quit. The cookie ends when Dispatch-R closes.
- Another program on the same computer could read the code while the browser
  starts. That program could then quit Dispatch-R.
- If a page has neither, its Quit asks the person to open Dispatch-R from its
  icon. The icon opens a page with a new code.
- On Windows, the window and the icon near the clock reach the program directly.
  They send no request. On Linux, the window program quits Dispatch-R with a
  secret code that the server gave it.
- TODO: describe how a copy on a USB stick signs its own screen in (SETUP-6).
  The steps are needed before Dispatch-R runs from a stick.
- The first version with sign-in does less. A person writes its addresses in
  `install.toml`, and it opens its page at one of them (0011, section 1). The
  window, Quit, and the same-computer entry point come later.
- Closing the window closes the page in it. SETUP-10 lists when closing it also
  quits Dispatch-R.
- In a container, the layout's folder and the data folder are both mounted from
  outside, so the container can be replaced without losing either. The data
  folder holds the install's secrets and the layout's database, so it is not put
  on a network share (0007, section 7).
- **A settings file that a person edits by hand is a [TOML](https://toml.io/)
  file.** TOML is easy to read, and people can write comments in the file. JSON
  has no comments.
- **What starts with the program is a setting.** Any module can be set to
  start by itself, which is how the WiThrottle server and the hardware
  connections come up without anyone opening a screen. Dispatch-R itself can
  be set to start when the computer does.
- **One server runs one layout.** A second layout on the same computer is a
  second copy of the program with its own two folders. The railroads one layout
  models share its server. One server for each layout keeps sign-ins, entry
  points, and hardware connections unambiguous, and nothing in the ID scheme
  prevents lifting the limit later.

## 15. Needs of the first pieces of work

- **The read-only inventory screen** comes first. It must already respect the
  crate layout. The JMRI file reader is a stand-alone crate, used only by the
  storage module for JMRI. Equipment and places are a shared-model module, and
  inventory is a feature module that lists it. The web page fetches its data the
  way the public interface later will. It accepts no requests at all, so it
  leaves out the permission check, the extras, and IDs. The folder it reads is
  one that JMRI is still writing. Sometimes JMRI is still saving a file when the
  page reads it. The page must then try again, keep the last good copy, and
  never show an empty layout (section 12). The page must not be able to change a
  folder that someone uses. Mount the folder read-only, or block writes with
  file permissions or in the file share's settings. Then a bug in our code
  cannot change anyone's files. The screen runs without sign-in, on the
  plain-http entry point only. It already makes that entry point's three
  refusals: anything carrying a proxy's forwarding marks, anything from an
  address that is not local, and anything sent to a name or address that does
  not belong to this server, or sent by another site's page. Which names and
  addresses belong to this server is a setting that the person installing it
  fills in. Nothing is taken from the request. It ships with an install guide,
  which warns whoever runs it not to forward that port, and not to put a proxy
  or a tunnel in front of it on that computer or any other. The exception ends
  when sign-in is built. Until then, anyone on that network, guests included,
  can see where every item is kept. Nothing outside Dispatch-R may rely on what
  the screen serves. Until things have permanent IDs, the screen identifies them
  by JMRI's identifiers. The screen's words are already in translation files.
- **The first version that writes to a layout** builds the permission check, the
  event stream, the plain-http entry point, and sign-in for real. It also stores
  the state of the layout and of the install. The other three entry points are
  each built before the first use that needs them.
- **The first version that runs a train** adds the first hardware connection,
  live state, and leases, and opens the public interface to other programs, with
  API tokens. The module-contract record is written straight after it.
