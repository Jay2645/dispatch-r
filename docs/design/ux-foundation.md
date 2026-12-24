# UX foundation

How Dispatch-R's screens are organized and how every screen behaves. Each
screen is designed inside this frame, so that someone who has learned one part
of the program can find their way around the rest. The goals behind it are in
[the screens' requirements](../requirements/screens.md) and in
[VISION.md](../VISION.md) ("The jobs"); how the screens are built is in
[record 0001](../architecture/0001-architecture-outline.md), section 8.

## 1. Organized by job

The program is laid out the way a railroad divides its work, not the way the
software is divided. That realism is selectively compressed, as modelers
compress scenery: jobs that a model railroad does not need apart are merged.
A person goes to a job and finds everything that job needs there. In the
Friendly look each job also goes by a plain name (`UI-18`).

| Job | Friendly name | Contents |
|---|---|---|
| **The cab** | Drive | The throttle. If the locomotive has a camera, its view is on the same screen. |
| **Conductor** | Train paperwork | A train's paperwork: its switch list, its work, reporting in |
| **Dispatcher** | Dispatch | One or more areas of the railroad, each from one spot to the whole line: lining routes, clearing signals, track warrants, the train sheet, the emergency stop |
| **Yardmaster** | Yard | Yards: making up and breaking down trains, what is on each track |
| **Superintendent** | Trains & schedules | Planning operations: planning routes, trains, timetables, schedules, and automated trains |
| **Engineering** | Layout setup | Setting up the layout: the track diagram, installing signals, switches, and sensors, and automations for lights, crossings, and accessories |
| **The shop** | Shop | Inventory, bad orders, repairs, the locomotive roster, decoder programming, and speed matching |
| **The office** | Settings | Setting Dispatch-R up: the layout and its railroads, people, permissions, connections, integrations, modules, and the region |

- **Jobs are told apart by what you do in them,** in a few plain words that no
  other job's description shares, and are grouped under "Run trains", "Plan
  and build", and "Behind the scenes". The dispatcher can hand someone a local
  panel for one place, which covers what a tower operator would do. A throttle
  can be attached to the desk or a local panel, on the same screen as the
  switches, for an operator who works the switches with one hand and holds a
  throttle in the other. It can be shown or hidden, closed, or handed to
  someone else (`UI-26`).
- **The home screen** opens with "What do you want to do?": typing a task
  finds it and shows where it lives. Below that it offers the jobs, and above
  them the few things the person does most often, as plain actions: "Find
  rolling stock", "Run a train", "Log a bad order". An action opens the job
  that owns it. The search's hint shows a different example task each
  time Home opens.
- **Every screen except a display has a "Home" button,** on a phone as
  well as on a desktop. Tapping the layout's name goes there too. The
  phone's or browser's Back button steps back through the screens the person
  visited, so no one gets stranded in a job they wandered into.
- **A person sees the jobs their permissions allow,** and can hide the others.
  A guest with a throttle sees only the cab's screens.
- **A job a module adds** takes its place in the same list. A module names the
  job that its screens belong to, and never adds a menu of its own.
- **Displays for onlookers,** such as an arrivals board, are full-screen views
  with no navigation and no controls at all. They are not a job, so the home
  screen lists them in a group of their own. Each display opens in the look the
  person picks there. A tap anywhere or Escape on a keyboard closes a display. A
  display opened for onlookers can be locked; a locked display ignores these
  until whoever opened it, or anyone with the permission to manage displays,
  unlocks it from their own device. A short hint saying how to close it shows as
  it opens and fades within a few seconds; it is also read to screen readers
  (`UI-8`).

**Made for every modeler.** Dispatch-R is shared by many railroads, each
storing, labeling, and running things its own way. Designs and sample data use
varied, made-up examples, never one person's setup.

## 2. The frame around every screen

- **A top bar** with the layout's name and the small, side-by-side heralds of
  every railroad the layout models (each herald's accessible name is
  its railroad's name), a status line for the layout's connections,
  and the personal menu (the person's look, language, units, theme,
  reading settings, and sign-in). If the heralds do not all fit, the bar
  shows as many as fit, and then "+N". The top bar has no drop-down for
  jobs. On a phone, the top bar slides away while the page scrolls down and
  returns when it scrolls up, when anything in it has focus, or when track power
  or a connection changes; with reduced motion it hides and returns without
  sliding.
- **On a phone,** a bar along the bottom goes to Home and to the jobs. The
  person's most used jobs each have their own place on the bar. "More jobs"
  opens a list of the others. The bar is reachable with one thumb. The views of
  the current job are tabs at the top of the screen.
- **On a larger screen,** a column on the left lists Home and every job the
  person can do, with the current job's views under it, and a list and the
  thing chosen from it sit side by side.
- **A help key** sits in the top bar of every screen except a display: in
  the Realistic look a wayside phone box labeled "Help", whose handset lifts
  off its hook when pressed, since a crew with a question calls the
  dispatcher; in the Friendly look a "?" button. The help key offers a tour
  of the screen. The tour picks out each type of control in turn, with a
  few words on what it does and when to use it. The help key also has a
  "What's this?" mode. In that mode, a person taps a control to learn what
  it does. The help key also offers to read the help aloud. While help is
  open, a tap only explains a control, but anything that stops a train or
  turns track power off still acts at once, and the emergency stop is never
  covered. Nothing on a screen is explained until the person asks
  (`UI-45`).
- **Navigation appears once.** A view's sections are listed once in the
  side column or the tabs, never again in the body.
- **Every view has its own address,** so it can be bookmarked, saved to a
  phone's home screen, or sent to someone.
- **Track power shows in the top bar** as a lamp that is lit or dark. Switching
  power is a tap on the switch, for people with the permission to switch
  power; a second tap that would switch it back on within a short time is
  ignored, switching it off always works, and connecting the command station
  never switches power on by itself. Disconnecting while Dispatch-R is
  driving trains makes the emergency stop first, after asking (`HW-14`).
  The same switch is also on the throttle and dispatcher screens. On a
  screen without the emergency stop bar, a compact stop key sits beside the
  switch (section 5). With no command station connected, the top bar has a
  notice in place of the switch.
- **The layout being off is normal.** The status line lists the state of each
  connection ("Command station: not connected"). A layout that is off is never
  shown as an error, and every screen that does not need the layout keeps
  working.
- **Nothing the screens need comes from the internet.** Fonts, icons, and
  pictures are served by Dispatch-R itself.

## 3. The Realistic and Friendly looks

Each job's screens come in two looks that always show the same information,
offer the same functions, and allow the same changes (`UI-2`). A look never
offers something the other lacks: every reading, gauge, list entry, function,
change, and "show more" in one is in the other. Beyond presentation, how a
change is made may differ where that fits the look's purpose: the Friendly
look works like a model railroad's panel (press a button and it happens), the
Realistic look like a real railroad (set things up, then send, as a CTC
machine's Code button sends its lever moves). A throttle's controls, the
emergency stop, a signal set to stop, any request whose only effect is to stop
a train or bring its speed to zero, and turning track power off act at once in
both. Switching looks never sends a change that was set up but not sent: the
other look shows it and lets the person send it or discard it ([record
0001](../architecture/0001-architecture-outline.md#8-the-screens), section 8).
Before a screen is finished, its information, functions, and the changes it
allows are listed side by side for both looks and the two lists match.

- **Realistic** presents a real railroad. The look is modeled on what the real
  job uses, in the railroad's region: a dispatcher's desk, a yard check sheet, a
  bad-order card, a switch list, a locomotive's control stand. Realistic screens
  are drawn as those objects look: card stock and ledger paper, a clipboard, a
  tag on a string, and a painted panel with levers and lamps. Apart from the
  frame and the help (section 2), every element on a Realistic screen stands for
  something that exists in real life. Whoever designs an element must be able to
  name that real object. For example, a location picker is drawn as tabbed yard
  check sheets on a clipboard. A row of invented buttons would stand for nothing
  real. The Realistic look uses the words that people in the job use.
- **Friendly** presents a model railroad. The look is plain: lists, clear
  buttons, everyday words, nothing to learn first.
- **Each person sets the look for themselves,** in their menu. It follows them
  to any device they sign in on and stays as chosen when they change job.
  Switching keeps the person on the same view with the same thing chosen.
  Guests and shared screens start in the layout's default look, set in the
  office.
- **Realistic does not mean hard to use on a phone.** Paperwork is drawn at a
  readable size, a panel too large for the screen scrolls inside its own frame,
  and controls keep the touch size below.
- **The cab's screen is a throttle in both looks** (`UI-4`). The
  Realistic one may resemble a control stand or a steam backhead, but there
  is no 3D cab.
- **A job with no real-world counterpart** (most of the office's set-up screens)
  may have the same screen in both looks.

## 4. Region and language

Region and language are separate settings (record 0001, "Translation, from
the first screen"; [record 0002](../architecture/0002-translation.md)):

- **Region belongs to each railroad** the layout models (`UI-21`), and is
  set in the office. It chooses
  which railroad practice the Realistic looks follow (how signals are drawn,
  what the paperwork looks like, what the dispatcher's desk is modeled on) and
  what things are called. A region is delivered as a module: its Realistic
  presentations and terms. The setting lists the regions installed, and
  North American practice is the first region built (`UI-7`).
- **Era belongs to each railroad too** (`UI-21`): the same job looks
  different in 1955 and in 2025 (paper train orders and a CTC machine, or a
  dispatch screen). An era is a set of Realistic presentations and terms,
  delivered like a region by a module or a user's plugin. Each Realistic screen
  is built so that its presentation can be replaced without touching what it
  does.
- **Language belongs to the person or the device.** A guest's phone can show
  their own language on any layout. If Dispatch-R has none of the languages on
  the phone, the phone shows the layout's default language (`UI-37`).
- **A missing translation shows as gibberish, never as English** (`UI-9`).
- Every word on every screen comes from the translation files (`UI-9`).
  Screens do not assume how long a word is: buttons and labels wrap or grow.

## 5. The emergency stop

- The stop is on every screen from which a train can be set moving: throttles,
  the dispatcher's screens, local panels, speed matching, running on the
  main, and sending an automated train (`HW-10`).
- **Each control that stops trains or cuts track power shows a symbol** beside
  its word, so that a person can find it in any language (record 0002).
- **On a screen without the full bar,** a compact red stop key sits beside
  the power switch in the top bar while power is on or its state is unknown,
  so any screen that can switch track power on can also stop everything.
  Anyone who may switch power on can press it. With no command station
  connected, neither the switch nor the key shows. On a phone the key stays
  pinned at the top edge while the rest of the top bar slides away, and the
  page leaves room for it.
- On every screen size, the full bar is pinned to the bottom of the screen
  and is as wide as the content. The Realistic look and the Friendly look
  each draw the bar in a different style. On the Friendly throttle, the
  bar looks like a key. On the control stand and the dispatcher's panel,
  the bar looks like a button. The bar is always visible and always in the
  same place. Opening a menu or scrolling the page never covers or moves
  the bar. On the dispatcher's desk and on a local panel it is easy to
  find without being the largest, and may be a thin bar along the bottom
  edge, never smaller than a touch target, so most of the space serves
  the job (`HW-10`). While a throttle is attached to that screen, even
  hidden, the stop there is the largest control, as on a throttle; its size
  never changes while it is being touched. Everywhere else it is larger than
  any other control. On a phone, where the bar of jobs runs along the bottom
  edge, the stop sits directly above that bar, so the navigation stays at the
  edge where it is on every other screen. It never covers another control: the
  page leaves room for it.
- The stop is never disabled and never asks "are you sure?".
- **Clearing it** is offered and accepted only for people and programs with
  the permission to clear it (`HW-10`); a guest's throttle shows the stop but
  no way to clear it.
- **While a stop is in force,** everyone it affects sees a notice on every
  screen. The notice uses words as well as color, names who can clear the stop,
  and stays until the stop is cleared.
- **When it is cleared,** the notice on every affected screen changes to show
  who cleared it, then goes away. Clearing starts no train: each stays stopped
  until it is driven again.
- **The brake on a throttle** has an emergency position that stops only
  that train; the Friendly look labels it "Stop this train", so it is never
  mistaken for the emergency stop.

## 6. Built for the hand and the eye

- **Make it obvious.** Many railroaders are older and not at home with
  computers. Whatever can be tapped looks like it can be tapped, and the whole
  card, row, or tile is the target, never just a few words of text inside it.
  Plain words over icons; no hidden gestures. A control does its work where
  it sits: it never sends the person to another part of the screen to finish.
- **Phones and desktops both.** Every screen works at 320 pixels wide (a
  small phone, or a phone set to large text), held in one hand, and uses the
  room a desktop screen gives. Touch targets are at least 44 pixels square.
  A screen is not finished until it has been tried in both looks and in light
  and dark, at phone size, at desktop size, and at the tablet and narrow-window
  sizes between them, with its menus, lists, pickers, and dialogs open and its
  hover and selected states tried: nothing cut off, nothing scrolling sideways,
  nothing hidden behind something else, nothing hard to read. The one
  exception to scrolling sideways is a framed panel, which may scroll inside
  its own frame. A dispatcher's panel too large for the screen is an
  example. Long words, long names, and every column of a table fit or wrap
  at all those sizes, and nothing a person must reach, such as the emergency
  stop, scrolls out of reach on a phone. A throttle shows the train's speed
  without scrolling (`UI-46`).
- **Every screen has its other states designed too:** empty, loading,
  error, not allowed, offline (the layout or the server unreachable) and
  far more items than usual. Tapping a button twice by accident never does
  the thing twice.
- **A module that is switched off leaves no trace.** No button, menu entry,
  empty space, or setting for it remains, only its switch in the office.
- **In a mockup, a stand-in for a real photo or video** (a car's photo, a
  cab camera view) is marked "PLACEHOLDER", so it is never mistaken for a
  designed part of the screen.
- **Light, dark, and high contrast.** The screen follows the setting of the
  device until the person picks one of the three. Every look supplies all three,
  and works with the device's forced colors (such as Windows high contrast).
- **Color never carries meaning alone.** A bad order is red and also has the
  words "Bad order"; a status is a word as well as a dot; a signal lamp or an
  occupied block also differs by letter, shape, or position, so a person who
  cannot tell red from green reads it as easily as anyone.
- **Text has enough contrast** to read on a phone in a bright room, and to read
  the Realistic paperwork at arm's length.
- **Every screen meets
  [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/) 2.2 level AA**
  (`UI-22`), in both looks. The automated screen check (`tools/screen-check`)
  enforces as much of this as it can, on every change.
- **Every control can be reached and worked from a keyboard,** has a name a
  screen reader can read, and shows clearly when it has focus. Changes a
  person must notice, such as track power going off or an emergency stop,
  are announced to screen readers as well as shown. An optional module can
  speak alerts aloud; screens never speak by themselves.
- **Motion is short and optional:** none for anyone who asks for reduced motion,
  in their own setting or, by default, on their device.
- **Beyond the standard,** each person can change the font, spacing, text
  size, and number help. A new account starts with an optional walk-through
  of their settings, and a game controller works every screen
  (`UI-39` to `UI-42`).

## 7. The words the screens use

Screens use these words, in both looks, with the meaning given here. The
Realistic look for a region or an era may use its own term instead, through the
translation files.

| Word | Means | In [JMRI](https://www.jmri.org/) |
|---|---|---|
| **Layout** | The model railroad as Dispatch-R records it: one folder with its track and hardware | A profile |
| **Railroad** | A railroad the layout models, with its own name, herald, and paperwork. A layout can model several. Region and era belong to each railroad (`UI-21`). | |
| **Job** | One of the eight areas in section 1, each with its Friendly name there | |
| **Look** | Realistic or Friendly | |
| **Place** | Anywhere a thing can be: a room, a shelf, a drawer, a bag, a track on the layout. Places nest, and a place is shown as its path ("Storage cabinet › Shelf A1"). A storage spot is never called a track. | A location, or a track within it |
| **Box** (N scale: **Jewel case**) | The packaging one item or a set lives in, such as the box it came in, and may carry a label; the item's scale chooses the word | Not a separate thing: in the first supported numbering scheme the label code rides in the road number (`INV-8`) |
| **Label** | The label on a box or a container. Each layout chooses whether to use labels. | |
| **Label code** | The short code written on a label, such as `0042`, or a container's letters. Unique across the layout, and always typeable. Never called a box number, since the code belongs to the item, not its box. | In the first supported scheme, the part of the road number after the hyphen (`INV-8`) |
| **Item number** | A number that separates items in one box that share a road number, as in `-2` | The last part of the road number |
| **Copy number** | A number that separates copies that share a road name and number, as in `-1` and `-2` in `3150-1`, `3150-2` (`INV-14`) | The last part of the road number |
| **Rolling stock** | Any locomotive, car, or other piece of equipment that runs on the rails. Use this name in place of "car" when a record or list can also hold other equipment (`INV-59`). | Cars and engines are kept in separate rosters |
| **Road name, road number** | What is painted on the model. Road numbers can repeat. | The same |
| **Intake** | The shop stage for something received but not yet sorted out. It may have no place and no label code yet. | However the folder records it (`INV-40`); one common convention is a track for each stage at a location set aside for the shop |
| **Bad order** | A fault recorded against a thing. The record gives the reason and how bad it is: it runs but needs a tweak, or it is out of service until fixed (`INV-38`) | However the folder records it (`INV-40`); one common convention is a track named for the reason |
| **Work stage** | Where a thing is in the shop's work: intake, needs programming, needs test | However the folder records it (`INV-40`) |
| **Out of service** | Left out when trains are built | The out-of-service flag |
| **Pick list** | The items to grab for a purpose, grouped by where they are | |
| **Manufacturer** | Who made the model | For a locomotive, the roster's manufacturer; otherwise however the folder records it |
| **Still to find and label** | Things recorded in the layout that have no label code yet, in places that use label codes; elsewhere an item with no code is never shown as waiting for one (`INV-14`) | |
| **Roster** | The locomotives that can be driven and the cars that have a decoder, with their decoder settings | The roster |
| **Throttle** | The control that drives one or more locomotives or consists | The same |
| **Emergency stop** | Sets the speed of every train to zero | |

### Help text

Rules for the help key's text about a control (in the tour and in "What's
this?"):

- **An entry either defines a thing or describes the effect of a control.** A
  thing gets a definition, as a glossary would: "Where the dispatcher sits." A
  control that acts on the layout, a train, or a record starts with its verb:
  "Turns track power on or off for the whole layout." Some controls only open
  help, a mode, or a view. For these, name what the person will see: "Help for
  one control." Leave out verbs such as "opens", "shows", and "turns on".
- **One plain sentence,** two at most, of no more than 25 words.
- **Leave out steps, dashes, lists after a colon, and pointing at the screen.**
- **Stop when it is said:** no tail that sells the feature ("so you can"),
  describes the reader ("when you want"), pairs two ideas ("where ... and
  who") or adds a second clause, and no short order at the end. A "so"
  joins two halves only in a warning: "Dispatch-R can't reach your command
  station, so nothing you do here will move a train until it's connected."
- **Things don't talk.** A form, screen, board, or signal never takes a verb
  such as `says`, `shows`, `tells`, `knows`, `wants`, or `decides`. Write around
  it every time; the screen check lets through a signal showing a quoted aspect
  only so that a rulebook name is not flagged.

The screen check enforces the rules that a program can check (`help-text`).

## 8. How a screen is designed

- **Start from the real job.** Before a job's Realistic look is designed, find
  out how the real job is done in the region: its forms, its displays, its
  terms.
- **Design both looks together** at phone and desktop sizes, so that
  neither gains information, a function, or a change the other lacks.
- **Take every word from the translation files,** from the first version.
- **Two clocks.** While the fast clock is on, screens about running trains
  show the layout's model date and time from it, which may be in another era;
  with it off they show the real date and time; screens about the real
  collection show the real date. Wherever a date matters, its weekday is
  shown with it.
- **Controls send real commands.** A control exists only for something the
  system can do, and has only the states it can be in. A gauge for
  something no hardware reports (steam or brake pressure) is optional,
  shows a believable reading worked out from the throttle's state,
  momentum included (UI-4),
  and never sends anything.
- **A tool you can use looks raised; a mark already made looks flat.** In the
  Realistic look an action is drawn as the tool itself, standing off the page
  (a rubber stamp with its handle, a lever, a button), and what it leaves
  behind is flat ink. Nothing flat is clickable, and nothing clickable is
  flat. Every action is the real act on the real object: a stamp marks the
  paper it lies on, a new record comes off a pad of blank forms, a lever
  turns.
- **Things belong where they are.** Being a real object is not enough: each
  Realistic object is something a railroader would find in that place,
  beside the things around it: a corkboard holds pinned paper (forms,
  cards, tags, notes), never a metal plate.
- **Act on the thing itself.** To change something shown on a screen, a person
  taps its picture. On a track diagram, for example, a person taps a switch, a
  signal, or a route. Separate controls may also exist, but are never the only
  way. When an action takes more than one tap, each tap shows what can come next
  (a route's first tap lights every place the train can go).
- **A value looks like what it is, everywhere.** A label code looks like the
  label on a box: a plain printed label that is the same for items and
  containers, since every layout labels its containers its own way; a road
  number looks like the number on a car; a type is plain text. Both looks
  use the same cues, so nobody has to guess which number is which.
- **Hint text looks like a hint:** faint, italic, ending with "…", so it reads
  as something to replace, never as a value already filled in.
- **A list is never empty-handed.** Before anything is typed, a long list
  starts with the person's recent and own records, then shows the whole list a
  page at a time, and typing narrows it (`UI-38`). A working list scoped to
  one area (such as a train sheet or a yard's tracks) holds every row and
  scrolls inside itself, drawing only the rows on screen, instead of paging. A
  blank space with nothing to do in it is not obvious to anyone.
- **One job, one control.** Things that do the same job are the same control:
  every on/off setting is one switch that works and reads the same way, from a
  locomotive's horn to a module in the office. The switch can wear variants
  where the setting calls for them, such as a pull cord in a steam cab or a
  lever on a dispatcher's panel. On every variant, people can read
  the setting's name and see whether it is on or off. The lettering
  is the same on all variants. Every searchable list is the same list
  too: one piece that searches, narrows, and pages (or that scrolls and draws
  only the rows on screen, for a working list scoped to one area), which each
  screen fills with its own rows and dresses in its own look. A new control is
  added only for a job no existing one does.
- **Content first.** On a phone, the main content starts in the top third of
  the screen. A job's views fit in one row of tabs, so fold views together
  rather than add rows, and put no examples or repeated actions above the
  content. One action appears once per screen.
- **Filters offer only what is there.** A filter's choices come from the
  records it filters: no road, type, or place that would match nothing. Each
  filter narrows the others, so picking a road leaves only the types held
  in that road. When the choices narrow to one record, show it. Entering
  something new, such as a wish-list item, is the exception: it offers
  every value.
- **One search, everywhere.** Every list that can be searched uses the same
  search, which accepts aliases (a road's reporting mark and its names, and
  any the user adds) and tolerates small typing slips.
- **Say only what needs saying.** If removing a piece of text costs the
  person nothing they need to act, remove it. Show a control's value, not its
  fixed maximum or range (a speed of "34", not "34 of 126"); counts that
  matter to the person are shown, such as how full a place is or "tray 1 of
  2". No label that repeats the control or heading beside it; no paragraph
  explaining the screen, which the help key does when asked (section 2); no
  reassurance that a state is normal.
- **Name JMRI only where a person needs it,** such as
  when opening or handing over a folder. A screen shows the railroad, not how
  it is stored.
