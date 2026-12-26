# Requirements: screens (section 5)

Part of [Dispatch-R's requirements](../REQUIREMENTS.md). The section "Rules for
this file" there covers this file too.

- **UI-1.** Each screen emulates the real-world railroad job it stands for,
  wherever that is possible. The realism is selectively compressed, much as
  modelers compress scenery. Some work is split among several people on a real
  railroad but not on a model railroad. Dispatch-R merges those jobs, such as
  the tower operator's and the dispatcher's.
- **UI-2.** A screen that stands for a real-world job has two versions. The
  realistic version presents a real railroad. The user-friendly version presents
  a model railroad. A version is available only while its look is switched on.
  With the Realistic module switched off, there is no Realistic look. Which
  one a person sees is their own setting, kept in their personal menu. Both
  versions always show the same information, offer the same functions, and allow
  the same changes. Beyond presentation, how a change is made may differ where
  that fits the look's purpose: the Friendly look works like a model railroad's
  panel (press a button and it happens), the Realistic look like a real railroad
  (set things up, then send). A throttle's controls, the emergency stop, a
  signal set to stop, any request whose only effect is to stop a train or bring
  its speed to zero, and turning track power off act at once in both. When a
  person makes a stop, Dispatch-R discards any change they have staged that
  would undo it. Sometimes a stop is made while a person's change is still
  waiting to be sent. The stop can come from another person, a program, or
  Dispatch-R itself. If sending the change would undo that stop, Dispatch-R
  shows a conflict. A signal sent with other changes set up together is never
  cleared until every switch in its route is lined, as HW-18 counts it. Changes
  set up and sent together are never partly carried out without the person being
  shown exactly which parts went through, and switching looks never sends them.
  The details are in [0001](../architecture/0001-architecture-outline.md)
  section 8.
- **UI-3.** The dispatcher is the model case. If trains are automated and you
  are the dispatcher, you see a screen that looks like a real dispatcher's and
  you do what a real dispatcher does.
- **UI-4.** The cab's screen is the exception to full realism: a throttle is
  easy to understand as it is. It may look like a locomotive's controls, but
  this is not a remake of the game Train Simulator: no full 3D model of a train
  or its cab. The Friendly throttle looks and works like the handheld throttles
  model railroaders already know: a speed knob, a small display, direction, and
  numbered function keys with their names. Each function is latching (tap on,
  tap off) or momentary (on while held), as the roster records it, and the
  person can change which. The brake is a handle with release, lap, service, and
  emergency positions. The Realistic look shows a brake valve. The Friendly
  look shows brake keys, and calls the emergency position "Stop this train".
  The service and release positions work the decoder's brake function.
  If the decoder has no brake function, the throttle slows the locomotive
  at the rate its momentum settings give. Braking never changes the settings
  in the decoder. The brake acts on every locomotive that this throttle
  drives in the train, including the locomotives in a consist. The
  emergency position stops them at once and sets this throttle's speed to
  zero, so moving the handle out of it starts nothing. The brake's
  emergency position stops only this train. The emergency stop (HW-10)
  stops every train. The Realistic throttle matches the type of locomotive:
  a steam engine's backhead for steam, a control stand for a diesel. Every
  control on a throttle stands for a command that can be sent (speed,
  direction, or a function), or belongs to an optional module that is switched
  on, such as the supplies module's injector. A throttle offers every function
  the locomotive's decoder has, by name, and lets the user add one the roster
  does not list yet. The throttle and the locomotive picker show the
  locomotive's picture: its cover photo where a photo library is connected
  (INV-16), otherwise the image in the roster. Gauges for things no hardware
  reports (steam pressure, brake pressure, fuel, load) show a believable
  reading, which the throttle works out from the speed asked for, the estimated
  speed, the direction, which functions are on (a brake applied, the blower
  running, or the compressor running), and how hard and how long the locomotive
  has been working. A decoder with momentum slows a locomotive down gradually.
  While the locomotive is slowing, the brake gauge shows the brake as applied.
  The same state always gives the same reading, and a gauge never changes what
  is sent to the locomotive. A person can hide these worked-out gauges with a
  switch in their own menu. If the supplies module is on (HW-12), the fuel,
  water, and tender gauges show its levels. Some hardware sends real readings.
  For example, a detector can measure a locomotive's speed on the track, and a
  decoder with RailCom can report how fast the locomotive is going. A gauge with
  a real reading shows that reading in place of the worked-out one. Dispatch-R
  adds no momentum of its own. For a decoder with momentum, the throttle uses
  the momentum settings in the decoder to estimate the locomotive's speed as it
  slows down or speeds up. The throttle shows that speed as an estimate. The
  locomotive's moving speed is kept as one signed number that is positive for
  forward and negative for reverse, so a change of direction while it is still
  moving shows it easing through zero before it picks up speed the other way,
  never jumping from forward to reverse.
- **UI-5.** The throttle has a cab view: someone remote sees only the camera
  feed from the locomotive and their controls, whether they are in another city
  or just hidden away somewhere. The cab view is part of the throttle screen, so
  one screen is enough to drive: in the Realistic look the feed is the cab's
  windshield, in the Friendly look a picture beside the controls. A locomotive
  with no camera simply has no picture there.
- **UI-6.** The conductor works from a train's switch list. The list shows each
  car to set out or pick up, where to do that, and how much work is left. The
  conductor ticks off each car as the work is done, and Dispatch-R then records
  the car's new place. Before the work starts, the list warns the conductor if a
  set-out would put more cars on a track than fit there. The conductor reports
  the train's progress to the dispatcher (on duty, leaving a place, arriving at
  one, work done, tied up), and picks which train to work from the trains
  running. A phone with no connection keeps the ticks and reports, and sends
  them once it reconnects (INV-49).
- **UI-7.** Realistic screens follow North American practice first. A setting,
  or hook, lets another region (British practice, for example) be added later. A
  region can be delivered as a module, and the setting offers the regions
  installed.
- **UI-8.** Displays for onlookers, such as an arrivals board, are wanted at
  shows and at home when showing the layout to friends. They stand on their
  own, apart from any job's screens. A display shows no controls: its look is
  chosen when it is opened. A tap anywhere, or Escape, closes it. A short
  hint saying so shows as it opens, then fades away, and is also read to
  screen readers. A display opened for onlookers can be locked. While a display
  is locked, a tap or Escape does nothing. Only the person who opened the
  display, or someone with the permission to manage displays, can unlock it.
  They unlock it from their own device. Among the displays are an arrivals board
  (time, train, where it comes from, track, and status, using places' short
  names where space is tight, one station to a board, paging through more rows
  than fit) and, with the fast clock on, a layout clock (its time and the model
  date). A display shows a change as it happens, such as a board's flaps turning
  over once when a train's status changes.
- **UI-9.** Localization is easy, and is thought about from the first moment,
  not added later. Some scales have their own words. In N scale, for example,
  a box is a "jewel case". Screens use a scale's words for the items of that
  scale. Each item's scale chooses the word for it. A word not tied to one item,
  such as a heading, uses the layout's scale. A language ships only when every
  message has a translation, and an automatic check enforces this. A missing
  message is never shown in English. It shows as gibberish, so that people
  notice it.
- **UI-10.** The Realistic look is skeuomorphic: it is drawn as the real
  objects of the job look, such as paper forms on a clipboard, a tag on a
  string, a control stand, or a dispatcher's panel. Every element on a
  Realistic job's working surface stands for something that exists in real
  life, and anyone should be able to say what. Elements shared across
  screens are the exceptions: the search, the personal menu, the top bar,
  the emergency stop (HW-10), the help (UI-45), and a display's closing hint.
- **UI-11.** Everything is obvious. Many model railroaders are older and not at
  home with computers. Anything that can be tapped looks like it, and targets
  are large. The whole card or row is the target, not a few words inside it.
- **UI-12.** Screens show only the words a person needs. If removing a piece of
  text costs the user nothing they need to act on, it is removed. A value has no
  fixed maximum or range beside it, and no label repeats the control beside it.
  A screen explains how it works only when the person asks for help (UI-45).
- **UI-13.** Screens name [JMRI](https://www.jmri.org/) only where a person needs to know about it,
  such as when opening or handing over a folder.
- **UI-14.** Every screen is built for phones and for desktop computers alike,
  and is checked on both, a phone-sized screen included, before it is called
  finished.
- **UI-15.** A railroad can have its own herald (logo). It shows beside the
  railroad's name wherever that appears, on its paperwork, and on its displays.
  One layout can model several railroads (two railroads side by side, say).
  The layout has its own name, shown in the top bar beside the herald of every
  railroad it models. The heralds are small and sit side by side (as many as
  fit, then "+N" for the rest), and each herald is named for its railroad for
  screen readers. Each railroad modeled has its own name, herald, paperwork,
  region, and era (UI-21), and a train's or car's paperwork carries the herald
  of the railroad it belongs to. Places, the shop, and the dispatcher's desk
  can belong to one railroad or be shared. A shared place, shop, or desk follows
  the region and era of the layout's first railroad until someone chooses
  another region or era for it.
- **UI-16.** Setting up the layout has a job of its own, the engineering
  department: the track diagram, signals, switches, sensors, and automations
  for lights, crossings, and accessories. Planning operations has another,
  the superintendent's office: routes, trains, timetables, and
  schedules. An automated train is set up there, and runs on a schedule or is
  sent on demand (by the assistant or by [Home
  Assistant](https://www.home-assistant.io/), for example). The dispatcher runs
  it like any other.
- **UI-17.** The home screen starts with "What do you want to do?" Typing a task
  finds the task and shows where it lives, so nobody has to know which job holds
  it.
- **UI-18.** In the Friendly look, every job also goes by a plain name (the
  office is "Settings", the superintendent "Trains & schedules"), and the task
  search accepts both names.
- **UI-19.** Every search in Dispatch-R works the same way and accepts the other
  names things go by. A railroad can be found by its reporting mark or by a name
  (ATSF, Santa Fe). Any alias the user adds works as well. If a railroad is not
  on Dispatch-R's list, a person can add it with a reporting mark and names. A
  person can also add another name to a railroad on the list. The layout keeps
  both, and every search finds them. The search is built once and used
  everywhere a list can be searched.
- **UI-20.** The fast clock keeps a model date as well as a model time, and it
  need not be today: a layout set in another era runs on its own calendar. The
  layout has one fast clock and one model date, shared by every railroad it
  models. While the fast clock is on, paperwork for running trains (train
  sheets, timetables, the arrivals board) shows the model date and time.
  Paperwork about the real collection (pick lists, repairs) shows the real
  date. Wherever a date matters, its
  weekday is shown with it. The office sets the fast clock's speed and the
  model date and time. The dispatcher's clock and the office each have a stop
  and run knob, and anyone with the permission to can stop the clock. Starting
  it again, changing its speed, date, or time, or switching the fast clock
  module on, while trains run by it needs the permission to move trains, since
  trains on the timetable may set off. After any restart the fast clock comes
  back stopped.
- **UI-21.** A Realistic look belongs to a region and an era: a railroad of
  the 1950s gets the paper and machines of the 1950s, a modern one a modern
  dispatch screen. Both region and era can be swapped by installing a module
  or a user's plugin, without changing the rest of the program. The first
  built is North American practice of the 1990s. Every look, Friendly
  included, is a module of its own built on the same list of views and
  controls, which belongs to the screens and not to any look. The first two
  looks prove the arrangement, and a later one (German practice of the 1910s,
  say) works by being installed. Every look module must pass the same
  automated screen checks before it is accepted, and the checks compare each
  look against that shared list. If only some looks have a control, the shared
  list may mark the control as optional. An example is the Code button of a CTC
  machine. In a look that leaves the control out, a person must have another way
  to do the same thing. The checks test that the other way works. Light and dark
  are not separate modules: every look supplies both, plus high contrast, and
  the checks run each look in each. At least one look always stays switched on.
- **UI-22.** Every screen, in both looks, meets the [Web Content Accessibility
  Guidelines](https://www.w3.org/WAI/standards-guidelines/wcag/) (WCAG) 2.2 at
  level AA: it works with a screen reader, a keyboard alone, assistive devices
  such as controllers, enlarged text, and reduced motion. Its text has enough
  contrast. The Realistic look is held to the same bar as the Friendly one. An
  automated screen check enforces as much of this as a program can judge, on
  every change. Every look also has a high-contrast setting and works with the
  device's forced colors. The high-contrast setting is chosen in the person's
  menu or followed from the device. Nothing depends on telling colors apart:
  signal aspects, track occupancy, and status lamps also differ by word, letter,
  shape, or position, and the checks run every screen through simulated
  red-green and blue-yellow color blindness. An animation always plays to its
  end before the thing it animates goes away. For example, a bad-order tag stays
  until its stub has torn off. If the animated item changes again before the
  animation ends, the screen stops the animation and draws the item as it is
  now. If reduced motion is on, the screen changes at once. Dispatch-R never
  waits for an animation before it sends a command or a stop.
- **UI-23.** Anything that can be filtered offers only choices that match
  something in the records, and each filter narrows the others. When the
  choices narrow to one record, that record is shown. Entering a new record
  is the exception and offers every value. The quick bad order (INV-4)
  offers the roads and types already owned first, and typing whatever is
  known stays possible for equipment not yet recorded.
- **UI-24.** Using Dispatch-R is fun. Every screen has playful touches that
  make it feel tactile and enjoyable, such as the pull cords for the bell
  and whistle overhead in a steam locomotive's cab. The Friendly
  look is the plainer, standardized version, for those who prefer it. No
  touch is taken out of the Realistic look unless something requires it.
- **UI-25.** One throttle can hold several locomotives and switch between
  them with one tap. Each locomotive keeps the speed, direction, and functions
  it was given, and the throttle always shows which of them are moving. The
  locomotives are separate, and do not run together as a consist does. Any
  of them can be released once it has stopped.
- **UI-26.** A throttle takes a locomotive by searching the roster (road,
  number, or name), from the person's recent locomotives, from their own
  locomotives, or by typing any address. A typed address need not be on the
  roster (HW-11 still applies). Each locomotive offered shows its picture,
  model, address, and state: free, on this throttle, in the shop (with its bad
  order or work stage), or held on another throttle. One in the shop can still
  be taken, to test it. One held on another of Dispatch-R's throttles (a
  throttle page or a throttle app) can be taken over by the dispatcher or stolen
  from that throttle, and whoever held it is told. The locomotive keeps the
  speed and direction it had and answers the new throttle from then on, and
  nothing else on the old throttle changes. The command station can have
  handheld throttles of its own. If someone is driving a locomotive with one of
  them, nobody can take that locomotive in Dispatch-R. A locomotive held by a
  program is marked that way and cannot be taken. Stopping the program frees the
  locomotive. A person needs permission to stop a program from running. A
  program needs the same permission to stop another program. A throttle can also
  be handed to someone else with its locomotives. It goes only to someone whose
  permissions let them drive those locomotives (a guest's throttle takes only
  what ACC-10 allows), and only once they accept it on a screen or throttle they
  have open. Until then it stays with the giver. The locomotives keep their
  speed and direction within the new holder's limits. If a locomotive is running
  faster than the new holder's speed cap, it slows to the cap. Both people are
  told. On a layout with several command stations, each locomotive is driven
  through exactly one. Either the computer's connection settings name that
  command station, or the person picks it. A command is never sent to every
  station. When someone takes a locomotive, Dispatch-R records the holder, the
  address, and the command station. If two roster entries have the same address
  on the same command station, both show the same holder. If a person types that
  address by hand, the throttle shows the same holder too. A locomotive in a
  consist is shown as part of it and is taken only with its whole consist.
- **UI-27.** The layout can be split among any number of dispatchers, each
  with an area of any size, from most of the railroad down to one spot such
  as a yard or a junction. One person can hold several areas side by side
  or across several windows or screens. Each switch and signal belongs to
  one area at a time, and is changed only by whoever holds that area or by
  someone with the permission to work every area. The holder, or the area's
  setup, can let others change them too, such as a crew within its warrant
  or an approved automation, all still under HW-18. Areas are set up by
  someone with the permission to manage them, and an area nobody holds can
  be taken by anyone allowed to dispatch. Handing someone a local panel for
  one place is the same thing.
- **UI-28.** The dispatcher's diagram shows each train's place, number, and
  direction. The diagram can be zoomed, moved, and searched to jump to a switch,
  a signal, or a train. If track runs off the edge of an area's diagram, the
  diagram names the place it goes to, and tapping the name opens the next area.
  Picking a train on the diagram, the train sheet, or the radio log picks it
  out in all three. An overview shows every area as a
  small diagram with its occupancy and trouble shown by more than color.
  Tapping one opens that area. When a dispatcher opens the overview, their own
  area is marked. The overview can open as a display across several screens. If
  a camera integration gives feeds, the overview can show them too.
- **UI-29.** A status strip sums up the whole layout: track power,
  connections, stopped trains, and alarms.
- **UI-30.** The dispatcher's train sheet lists the trains in that area with
  their engine, where each is, what it is waiting for, and its status. When
  Dispatch-R keeps a train from leaving or going on, the train's row gives every
  reason in plain words, such as a train too long for the track or a route
  locked for another train. The fix is beside each reason, and HW-18 still
  applies to it. A route a train is waiting for can be set or cleared from its
  row. The dispatcher records when each train passes each station. A long sheet
  scrolls inside itself, not the page. Times are model time while the fast clock
  is on, otherwise real time.
- **UI-31.** A track warrant is written permission for a train to occupy a
  stretch of track. On a railroad whose region and era use track warrants, the
  dispatcher issues them on that era's form. A warrant is refused if it overlaps
  a warrant that is still in force. A warrant is also refused if it overlaps a
  route that is set, locked, or signaled for another train. If detection shows
  another train on the track, a warrant for that track is refused. If detection
  has lost its reading on the track, the warrant is refused as well. If a
  warrant would send its train toward a route of another train on track where
  the two trains cannot pass, the warrant is refused. A dispatcher can issue a
  warrant that names one or more other trains to share the track with. The
  dispatcher does this for jobs such as a helper or a switching job. Those
  trains are then no reason to refuse the warrant. If a warrant in force already
  lets a train share any of that track, the new warrant has to name that train
  too. Each crew is told which trains share the track. When a warrant is issued,
  Dispatch-R holds the track that the warrant covers. Releasing the warrant
  frees the track. While the track is held, Dispatch-R does not line a route,
  clear a signal, or send a train into it for any other train (HW-18). If two
  trains share track, neither train's warrant keeps the other train off that
  track. When the dispatcher issues or releases a warrant, Dispatch-R carries
  out the request at once or refuses it. The request is never carried out late.
- **UI-32.** The yardmaster's job has a list for each yard track. The list shows
  everything on the track, the number of cars, and the destination of each car.
  The same job makes up and breaks down trains. Each make-up or break-down lists
  the moves it takes and how full the track will be afterwards. The make-up or
  break-down ends with the train's switch list.
- **UI-33.** A change that has been sent shows that it is on its way until
  the layout answers, as a CTC machine's Code lamp stays lit.
- **UI-34.** Every train has a type (such as passenger, freight, local, or
  mixed). A word and a small symbol beside the train's number show its type on
  the superintendent's map and timetable and on the dispatcher's train sheet.
- **UI-35.** The superintendent's office shows a system map with each train's
  run, the employee timetable with mileposts, and the railroad's named routes
  with their lengths. It also has a card for each train. The card shows the
  train's type, start, destination, engine, and work, and whether the train runs
  itself. While the fast clock is on, the card also shows the days of the week
  when the train runs. A route lists its stops in order, with their mileposts,
  and the trains that run on it, and can be changed there. The map and timetable
  can be narrowed by route, direction, and type, and a large timetable is
  shown a route or subdivision at a time, as real employee timetables are.
- **UI-36.** Every switch, signal, and sensor has a record: its address and
  hardware; for a switch its motor, feedback, and normal position; for a
  signal its heads, the way it faces, and what it protects; and for a sensor
  what it detects and where it is wired. Tapping one on the track plan in
  layout setup opens it. Tapping a switch or signal on the dispatcher's diagram
  sets it. In the Friendly look, the change is sent at once. In the Realistic
  look, the dispatcher sets up the change and then sends it. On a CTC machine,
  the Code button sends the change (UI-2). If the dispatcher sets a signal to
  stop, Dispatch-R sends that change at once in both looks. A list that can be
  searched and filtered finds any of them.
- **UI-37.** The office sets the layout's default language. Shared screens and
  displays use that language, since they have no person or device language of
  their own. If Dispatch-R has none of a person's languages, that person's
  screens use the default language too.
- **UI-38.** A list that has grown long, of locomotives, trains, places,
  connections, modules, or anything else, starts from search, recent items, and
  items that belong to the person, then filters and pages. The list never lays
  out every record at once. A train sheet, a yard's tracks, and any other
  working list scoped to one area hold every row and scroll, drawing only the
  rows on screen. A screen showing a whole area, or the overview of every area,
  of a layout of the largest size the project aims at (ARCH-8) still opens
  promptly on a mid-range phone, within a time the screen checks hold it to.
- **UI-39.** Each person has a personal menu with settings that make the
  screens easier to read. If a person has already chosen a setting on their
  device, such as large text, Dispatch-R starts with that choice. The settings
  a person changes follow them to every device where they sign in. The settings
  are text size, the font (a font made for readers with dyslexia and a
  plain, legible one among the choices), wider spacing between letters,
  words, lines, and paragraphs, contrast, motion, whether sounds play, and
  number help (UI-41). Every screen in every look still works with the
  largest text and the widest spacing, and nothing is cut off or
  overlapping.
- **UI-40.** The first time a person signs in to a new account, before
  anything else, they are offered a short walk-through of the settings
  that change how the screens look and read, including their look, language,
  and units, with each change shown as it is made. It can be skipped at once
  and run again from the personal menu. A guest invited to drive is not held up
  by it. Their phone's settings apply, and the same choices are in their
  menu.
- **UI-41.** Nobody needs to be good with numbers. The program does the
  arithmetic: no screen asks a person to add, subtract, convert units, or work
  out a decoder's bits in their head. A person who turns on number help also
  sees each amount as words, a gauge, or a position. Number help covers every
  amount that a person acts on, such as a speed, a time due, a distance, or a
  count. The style of the words and gauges matches the look that the person
  picked.
- **UI-42.** Every screen can be used with a game controller as fully as
  with a keyboard, using the browser's standard controller support: the
  direction pad or stick moves to the next control in that direction, one
  button presses, another goes back, and where the focus is always shows
  plainly. A control that takes the arrow keys (a slider, a speed knob, a
  list) is entered with the press button and left with the back button,
  and only while entered does the pad work it, so moving around a screen
  never changes a train's speed. A stick at rest sends nothing. On a screen
  that can move a train, one fixed button takes the focus straight to the
  emergency stop from anywhere, so the next press makes it. A game
  controller that is unplugged, runs flat, or switches itself off while
  someone drives a train with it counts as their connection going away
  ([requirements](../REQUIREMENTS.md) section 17). Switch
  devices and voice control work too, because every control can be reached
  from the keyboard and answers to the words it shows.
- **UI-43.** On the dispatcher's diagram and a local panel, a whole route can
  be lined by tapping the track where it starts and then where it ends.
  Dispatch-R works out the switches between, and HW-18 applies to every one.
  If more than one route joins the two places, Dispatch-R lines the most direct
  route that is free. A person can get another route by naming a track to go
  through. The panel for a yard also offers one key for each yard track, which
  lines the ladder to that track. A route is lined whole or not at all: when it
  cannot be lined, nothing moves, and the person is told what is in the way.
- **UI-44.** Whoever holds an area, or may work every area, can in one step
  set every signal in it to stop and put every switch back to normal, as at
  the end of a session. HW-18 still applies to each switch. If a switch or
  signal could not be changed, the screen names it.
- **UI-45.** Every screen except a display has a help key in its top bar:
  in the Realistic look a wayside phone box labeled "Help", whose handset
  lifts off its hook when pressed, since a crew with a question calls the
  dispatcher; in the Friendly look a "?" button. The help key offers a tour
  of the screen. The tour picks out each type of control in turn, with a
  few words on what it does and when to use it. The help key also has a
  "What's this?" mode. In that mode, a person taps a control to learn what
  it does. The help key also offers to read the help aloud. While help is
  open, a tap only explains a control, but anything that stops a train or
  turns track power off still acts at once, and the emergency stop is never
  covered.
- **UI-46.** At every screen size and in both looks, a throttle shows the
  train's speed without scrolling.
