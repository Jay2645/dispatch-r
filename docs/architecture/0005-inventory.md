# 0005. The inventory model

**Status:** Accepted

## The decision

1. **The conventions a layout folder already follows are read as they are,
   and the person confirms them first.** How a folder uses
   [JMRI](https://www.jmri.org/)'s locations and tracks (storage, the shop,
   the layout itself) and where it carries label codes (nowhere, after the
   road number, or in the comment field) are settings of the layout, with a
   default for the whole layout and exceptions for any location, track, or
   place that differs. Dispatch-R proposes them from what it finds and the
   person confirms them before anything is read that way.
2. **Places are one tree, and JMRI's locations and tracks stay as they are
   within it.** Each JMRI location and track of the storage or layout role is a
   place, at whatever depth the person puts it. Places JMRI has no level for (a
   room above a location, a tote that sits between a location and its boxes, or
   a box in a tub) live in Dispatch-R's extras. If JMRI and Dispatch-R disagree
   about where an item is, Dispatch-R moves the item to the track that JMRI has
   for it. If the write guard was tripped, a person confirms the place instead
   (section 2).
3. **If an item is in the shop, Dispatch-R records its fault or the stage of its
   work.** Dispatch-R records separately where the item is. In a folder that
   keeps bad-order reasons and work stages as tracks of a shop location, each
   such track is read as a fault or a stage, never as where the item is, and is
   written back as that track. Out of service in JMRI is read as not in use,
   which is separate from a bad order.
4. **A car or locomotive is found in JMRI by its road and number,** and
   Dispatch-R keeps that pair unique: a code or copy number goes after the
   road number in the forms INV-14 sets out.
5. **A locomotive known only from the roster is shown as equipment and is
   entered in JMRI's Operations list only when it is given a place or put on
   a shop track.** If possible, the Operations entry carries the road and
   number that JMRI's pairing will match to the locomotive's roster entry.
6. **The type of a car or a locomotive is its JMRI type.** A layout
   can also put types into wider groups (cabooses, maintenance of way).
   Dispatch-R shows a readable name for a common type and never renames the
   type in JMRI's files.
7. **A load is an item whose place may be a car.** It moves with that car.
   The load field that JMRI keeps on the car belongs to operations, and
   inventory does not change it.
8. **An entry that changes in JMRI keeps its ID.** If someone relabels an item
   in JMRI, a rule matches the old entry with the new entry. If the rule cannot
   settle a change, Dispatch-R lists the entries, and the person pairs them.
   Only a thing whose entries have all gone, with nothing new to pair it with,
   goes to the trash.

The requirements this answers are INV-8 to INV-10, INV-12 to INV-15, INV-18, INV-23, INV-24,
INV-38, INV-40, INV-48, and INV-53, within records
[0001](0001-architecture-outline.md) (section 5) and
[0003](0003-label-codes-layouts-and-licenses.md). What JMRI's files hold is
described in [jmri-inventory-files](../reference/jmri-inventory-files.md).

## 1. The folder's conventions

### Why

People who already keep a collection in [JMRI](https://www.jmri.org/) use
its two levels in different ways: a location for each room and a track for
each shelf; one "storage" location with a track per box; a shop location
whose tracks are bad-order reasons; label codes after the road number or in
the comment field; or no codes at all (INV-40, INV-25). Guessing wrong would
show a car as lost, or read a road number as a code. Asking once, with a
proposal already filled in, costs the person a minute.

### Rules

- **Each JMRI location has a role:** layout (where trains run: operations
  owns it), storage (where things are kept), or shop (its tracks are faults
  and stages). If a location holds tracks of another role, the role is
  set track by track.
- **Dispatch-R proposes the roles** from names and use (a track named for
  a fault such as "Broken coupler", a location that trains run through),
  and the person confirms or changes each. Nothing is read or written under
  a role until it is confirmed. On the read-only screen the answer only
  changes what is shown.
- **Label codes:** the person chooses whether codes go after the road number or
  in the comment field. The person can also choose to use no codes. Dispatch-R
  uses that choice for the whole layout. If a place needs something else, the
  person can change the setting for that place. If codes are in use, the person
  picks the form of a code, such as four digits. After the road number, the code
  is the part after the first hyphen that has that form. An item number may
  follow it (`12345-0042-1`). In the comment field, it is a code of that form at
  the start of the comment.
- **The still-to-label list** shows only items in places where codes are in
  use. Elsewhere an item with no code is simply an item.
- Moving an item between places with different code settings never
  rewrites its JMRI road number or comment.
- These settings travel with the folder, in the extras (0001 section 5), and
  anyone who may change the layout's settings can see and change them.

## 2. Places

- Each JMRI location and track of the storage or layout role is a place in
  the tree. A track stays inside
  its location, but either may sit at any depth. For example, a room can be
  added above a location, or a tote between a location and its tracks. Places
  JMRI has no level for, a box as a place (0003), and a container's code, home
  place, and "away" state (INV-23) are kept in the extras.
- **Adding or moving a place never removes, renames, or re-levels a JMRI
  location or track.** Some moves cannot be shown with the locations and tracks
  that JMRI already has. Dispatch-R asks the person before it writes anything
  for such a move.
- **What JMRI is told:** an item in a place that is not a JMRI track is
  written on the nearest JMRI track above it, so the lists in JMRI still show
  it in the right box or on the right shelf. With no JMRI track above it, it
  has no location or track in JMRI.
- **Dispatch-R follows a move made in JMRI.** If JMRI's location or track for an
  item differs from what Dispatch-R last read or wrote for it, Dispatch-R puts
  the item where JMRI has it and shows the change to the person. If JMRI's
  location and track for the item are still what Dispatch-R last read or wrote,
  Dispatch-R keeps the place that it has on record. That place can be one with
  no JMRI track, or the place that a person recorded for an item in the shop. If
  the write guard was tripped and the item's place has two versions
  ([0007](0007-saving-changes-to-a-layout.md), section 3), a person confirms
  which place is accurate.
- **An item that is part of a planned move in JMRI** (on a train, with a
  destination, with a schedule, in a kernel, in a consist, or with a clone, as
  the reference description lists) is moved only after the person is told what
  JMRI's trains will do about it and agrees. Nothing is taken off a train, and
  no kernel or consist is split, without asking.
- **Room** (INV-12): a JMRI track counted by length writes its length to
  JMRI, in the layout's length unit, as JMRI expects. Any other count (slots,
  a place that is not a JMRI track, or none) is kept in the extras, and JMRI's
  track lengths are left as they were.
- A folder that has never been written by Dispatch-R, as on the read-only
  screen, has only JMRI's two levels.

## 3. The shop

- A shop track is a fault (a bad-order reason) or a stage (intake, needs
  programming, needs test, or another the person names). If an item is on a shop
  track, Dispatch-R gives the item the fault or stage of that track. If the
  track stands for a fault, the item is bad-ordered for that fault. Faults and
  stages are separate facts from the place (0001 section 5).
- An item in the shop also has a place. The place is where the item is now. For
  example, a person may keep a car with a broken coupler in a drawer until
  someone fixes it. Dispatch-R offers to record that new place. Dispatch-R saves
  the new place in the extras, and JMRI keeps the item on its shop track
  (INV-38). If nobody records a new place, Dispatch-R works out the place in
  these steps:
  1. Dispatch-R starts with the smallest place around the shop track and works
     outward. It stops at the first place with the layout or storage role. If a
     place has no role of its own, it has the role of the next place around it.
     For example, an item on the repair track of Barstow yard is at Barstow
     yard.
  2. If no place around the track has either role, the item is at the repair
     shop. To find the repair shop, Dispatch-R starts at the track and works
     outward. It stops at the first place that a person marked as a shop. If no
     place is marked as a shop, the repair shop is the outermost place around
     the track. For example, a car on the "Broken coupler" track of a Workshop
     location is at Workshop.

- If someone moved an item to a shop track in JMRI, Dispatch-R uses these steps
  too. Every list of items in the shop shows the place of each item.

- Dispatch-R also keeps the place where the item was before someone put it in
  the shop. The item goes back to that place when the work is done. For example,
  Dispatch-R may show that a car goes back to track 3 of Barstow yard. When a
  person marks the fault repaired, Dispatch-R offers to move the item back there
  (INV-53).

  TODO: Let a person record the new place. Also save the place from before the
  shop. Until then, Dispatch-R saves neither of these places. With both, a person
  can find a car that they set aside, and they can return it to its old place.

  TODO: Build the place filter with "No place recorded" as a choice. An item
  with no recorded place shows those words. A person can then list these
  items.

- Each shop track stands for one fault or stage. If someone moves an item off
  the track in JMRI, Dispatch-R clears that fault or stage from the item. If the
  item went to another shop track, Dispatch-R gives the item the fault or stage
  of the new track. The item's history records that the change was made in JMRI.
  Dispatch-R also shows the change to the person. Only a person marks a fault
  repaired (INV-53), because a car can leave a repair track without being fixed.
- A folder with no shop location gets one only when the person first
  bad-orders something and agrees to keep bad orders the JMRI way. Otherwise
  bad orders live in the extras alone.
- An item can have several faults. It can also have both a fault and a stage.
  JMRI's shop track shows only one of these, and the person picks which one. The
  rest are in the extras.
- If JMRI marks a car or a locomotive out of service, Dispatch-R shows that the
  item is not in use. If the item is on a storage track, Dispatch-R shows the
  item as stored. If the item is on a shop track, Dispatch-R shows the fault or
  stage of that track. If the item is on a track where trains run, Dispatch-R
  shows the item on that track and marks it as out of use. JMRI's mark is never
  read as a bad order by itself.
- A bad order that puts an item out of service (INV-38) also marks it out of
  service in JMRI, so the train builder leaves it alone. A "runs, but needs a
  tweak" bad order does not.
- Marking a fault repaired (INV-53) takes the item off that fault's track. An
  item with another fault or a stage goes on the track for that one, and the
  person picks if there are several. The out-of-service mark is cleared only
  if a bad order set it and no open bad order still needs it.

## 4. Road numbers, codes, and copies

- JMRI joins the road and the number of a car or a locomotive into one name.
  JMRI uses that name to find the entry. If two entries end up with the same
  name, JMRI keeps only one of them. When Dispatch-R puts an item in JMRI's
  Operations lists, Dispatch-R gives the item a name that is not in use.
- A layout can put codes after the road number, with a hyphen between, as in
  `12345-0042`. If a set needs item numbers, the item number comes last, as in
  `12345-0042-1` (INV-8).
- If the person chose not to put codes after the road number (section 1), two
  copies of a car or a locomotive can share a road and number. The copies then
  get `-1`, `-2`, and so on after the number. The JMRI guide suggests the same
  for cars (INV-14). If a layout's codes could be mistaken for copy numbers,
  copies are numbered `-(1)`, `-(2)` instead. JMRI also leaves those off printed
  paperwork. Which form a layout uses is one of its settings.
- JMRI's road number field can hold a road number, a code, and a copy number.
  Dispatch-R records which part is which for each item.
- No number already in JMRI is changed unless the person accepts the change
  (INV-14).

## 5. Locomotives

- If a locomotive is in JMRI's Operations list, details such as its road,
  number, and type come from that list. Details such as its DCC address,
  decoder, and function names come from the roster. Dispatch-R keeps its own
  link between the Operations entry and the roster entry (0001 section 5).
- Both lists can have a model for a locomotive. Dispatch-R uses the model from
  Operations. If Operations has no model, Dispatch-R uses the model from the
  roster. The list of rolling stock shows the model in place of the type. If a
  locomotive has no model, the list shows the type.
- **A person can add, change, or delete a locomotive while the roster cannot be
  written.** The change waits ([0007](0007-saving-changes-to-a-layout.md),
  section 7). A changed value, such as a DCC address, is shown with the roster's
  value beside it. A deleted locomotive goes to the trash. The roster may still
  have an entry for that locomotive. Dispatch-R does not show that entry as a
  new locomotive.
- **If a new DCC address waits for the roster, a throttle uses the new address
  right away.** After Dispatch-R has written the address to the roster, the
  address in the roster counts as usual. A throttle that works through JMRI uses
  the address in the roster. If the roster gets a different address in the
  meantime, the throttle asks which one to use until a person has picked one. If
  another locomotive has the address that a person enters, the form shows a
  warning. See [0010](0010-train-safety.md), section 2, for a change while the
  locomotive is being driven.
- A locomotive in the roster and not in Operations is still a piece of
  equipment: it is shown, found, and listed like any other, with no place. The
  locomotive is entered in Operations when the person gives it a place or puts
  it on a shop track, because that is when JMRI needs a record of it.
- **Pairing what is already there.** If an equipment record names its DCC
  record, the rules in 0006, section 1 come first. Those rules can also keep a
  locomotive out of the steps here. Dispatch-R links all other Operations
  engines to roster entries in two steps. First it links those with the same
  road name and the same full road number. The second step covers only the
  engines and roster entries that had no match in the first step. In this step,
  Dispatch-R compares base numbers. A base number is the road number without its
  code or copy number. Dispatch-R looks for an engine and a roster entry with
  the same road name and the same base number. If the engine and the roster
  entry both have a code or copy number, Dispatch-R does not link them. In each
  step, it links an engine and a roster entry only when neither fits any other.
  An entry with an empty road name, road number, or base number fits nothing.
  Everything that these two steps leave unpaired is listed for the person to
  pair or to confirm as separate. Likely matches are suggested, such as a road
  number that equals a DCC address (INV-44). Until the person answers, the
  read-only screen marks these entries as unpaired. If the roster cannot be read
  and Dispatch-R has no earlier copy of it, the screen shows "DCC record cannot
  be read" beside each locomotive. Dispatch-R marks a locomotive as unpaired
  only after it has read the roster. Some label codes are only in the roster.
  Dispatch-R reads the roster before it adds any locomotive to the
  still-to-label list.
- **A car can have a decoder** that runs its lights or sound (INV-21). If the
  car's equipment record names its DCC record, the rules in 0006, section 1 pair
  the two. JMRI gives no such name, and nothing in the roster shows if an entry
  is for a car or a locomotive. Many people list their locomotives only in the
  roster, and a car can have the same road name and number as one of them.
  Pairing the two by road number would hide the locomotive and show its address
  on the car. Dispatch-R only suggests a car, and a person decides. An unpaired
  roster entry gets a suggestion if a car has the same road name and base
  number. The person can confirm that car, pick any other car, or answer that
  the entry is not for a car. Dispatch-R saves the answer and does not suggest a
  car that the person turned down for that entry again.
- Until a person pairs the roster entry with a car, the entry is listed as an
  unpaired locomotive. After that, the entry is part of the car, and leaves the
  inventory's list and count of locomotives. The entry stays in the roster,
  where the car can still be found for a throttle or for programming. A car with
  no DCC record is never marked as unpaired.
- **Counting unpaired locomotives.** Within either list, each entry is a
  different locomotive. An unpaired engine and an unpaired roster entry with the
  same road name may be the same locomotive if their full road numbers match, or
  if their base numbers match and at least one has no code or copy number.
  Dispatch-R counts the fewest locomotives that the entries can stand for. For
  example, one engine and two roster entries for ATSF 2650 count as two
  locomotives. Many rosters leave the road name empty, so for the count an empty
  road name fits any other. If several equipment records name the same DCC
  record, any of them may be the right one (0006, section 1). A locomotive whose
  DCC record cannot be read now counts as one. An entry that fits nothing else
  counts as one. A DCC record is not counted if it belongs to a car or if the
  equipment record of a car names it. A DCC address does not affect the count.
- If possible, Dispatch-R gives an Operations entry the road and number that
  lead JMRI to the right roster entry (0001 section 5). JMRI cannot pair the
  Operations entry with the roster entry if only one of them has a code after
  the road number. Dispatch-R offers to change the roster entry, and explains
  what JMRI will do with the change (0001 section 5). If the person declines,
  Dispatch-R still writes the code in the Operations entry. JMRI leaves the
  locomotive unpaired, and Dispatch-R keeps a link between the two entries.
- If a roster entry has no road number, JMRI leaves the entry out of its
  Operations lists. Dispatch-R shows a note about that on the entry. The note
  goes away when the entry gets a number or when the person lets the entry's
  name stand in for the number (INV-14).
- JMRI keeps some values once for each locomotive model: the type, length,
  horsepower, weight, and whether it is a B unit. Dispatch-R shows that these
  values belong to the model. If a person changes one of them, Dispatch-R offers
  to change it for the whole model.

## 6. Types

- The type of a car or a locomotive is its JMRI type (Boxcar, Hopper, Diesel).
  JMRI's train builder and Dispatch-R's pick lists then use the same types.
- Dispatch-R shows the name of a common type in the person's language. For
  example, the type `HopCoal` is shown as Coal Hopper. JMRI's files keep
  `HopCoal`. If a type is not one of the common types, Dispatch-R shows the type
  as JMRI has it. The search finds a car by either name.
- For pick lists and summaries, a layout can put types into groups, such as
  cabooses or maintenance-of-way equipment. The groups live in the extras, and
  the types themselves are left as JMRI has them.
- Dispatch-R has its own types for structures, signals, loads, and other
  accessories (INV-24). Dispatch-R does not enter these things in JMRI's
  Operations lists.

## 7. Loads

- A load (INV-24) is an item with a record and, if wanted, a label code. Its
  place may be a car. The load then moves with that car, and moves to another
  car only when a person moves it.
- JMRI's load field on a car decides whether operations treats the car as empty
  or loaded. A person can change it from operations, and inventory never does.

## 8. Entries that change or disappear in JMRI

- **A relabel is matched by rule** (0001 section 5, INV-18). When Dispatch-R
  reads JMRI's files, it may find that some entries are gone and new ones have
  appeared. If an old entry and a new entry have the same road, type, and base
  number, Dispatch-R pairs them, one for one. The base number is the road number
  without its code and copy number. If several entries fit, Dispatch-R compares
  their item numbers first. Next, it compares everything else JMRI keeps for a
  car (such as color, length, owner, date built, weight, comment, and where the
  car stands). Only entries alike in all these are listed for the person to
  pair.
- **In any other case where an entry disappears as new entries appear,**
  Dispatch-R lists the old and new entries together, and the person pairs them.
  For example, someone may have changed the road number or corrected the road
  name. See section 5 of 0001.
- **If all the entries of an item disappear and there is no new entry to pair
  the item with, the item goes to the trash** (INV-48). The trash keeps the
  item's history, its extras, and its last JMRI entries as Dispatch-R read them.
  If a person restores the item, Dispatch-R writes those entries back. A
  locomotive or a car can have both an Operations entry and a roster entry. If
  both entries are gone, the item goes to the trash. If only one entry is gone,
  Dispatch-R keeps the item with the entry that is left. While an item is in the
  trash, Dispatch-R marks its [Home Assistant](https://www.home-assistant.io/)
  entity unavailable instead of deleting it. If the entry comes back in JMRI
  under the same road and number, it is the same thing and leaves the trash
  (0001 section 5). A record deleted in Dispatch-R never comes back this way.
- **Places follow the same rules.** Dispatch-R matches a JMRI location or track
  by the ID that JMRI gave it. If someone renames a location or track in JMRI,
  Dispatch-R still treats it as the same location or track. If the entry of a
  location or track is gone, Dispatch-R lists it beside any new locations and
  tracks that appeared in the same reading of the files. The person then pairs
  the old entry with a new one. If nothing new appeared in that reading, the
  missing location or track goes to the trash. The places and the record of the
  items that Dispatch-R keeps under the location or track go with it, so that
  restoring the location or track puts them back. The location or track is gone
  for good only when the person empties the trash.

## What the read-only screen shows

The first inventory screen opens a folder Dispatch-R has never written.
It shows:

- JMRI's locations and the tracks in each, with their roles;
- items keyed by JMRI's road and number;
- label codes, once the person has confirmed where the folder keeps them;
- the still-to-label list;
- each item's faults and stages from the shop tracks;
- which locomotives are still unpaired;
- the next code (one past the highest in use, 0003).

It accepts no requests, so its role and code settings are given when it is
installed. The install step prints Dispatch-R's proposal for the folder, and the
installer confirms or changes it. Until they do, the screen shows JMRI's
locations, tracks, and road numbers as they are, and Dispatch-R applies no roles
or codes to them. The first time Dispatch-R writes the folder, the confirmed
settings move into its extras.

The settings are in the TOML file `layout.toml` in the server's data folder
(0004, section 14). Each location and track has the ID that the layout's program
gives it, such as JMRI's `2` and `2s1`.

TODO: Let the install step write this file. Until then, a person writes the file
by hand. See `docs/install.md`.

In this example, a label code is the last four digits of a road number such as
`12345-0042`:

```toml
label_codes = { after_road_number = 4 } # or { in_comment = 4 }, or "none"
copy_numbers = "plain" # "plain" is 3150-1, and "parentheses" is 3150-(1)

[places.2] # a location
role = "shop" # or "layout", or "storage"

[places.2s1] # a track in that location
role = "fault" # or "stage", or any role that a location can have
```
