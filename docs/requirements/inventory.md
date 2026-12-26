# Requirements: inventory and the shop (section 7)

Part of [Dispatch-R's requirements](../REQUIREMENTS.md). The section "Rules for
this file" there covers this file too.

- **INV-1.** New rolling stock is easy to record: categorize it, say where it
  is stored (on or off the layout), and record which industries it serves.
- **INV-2.** The digital record of a locomotive or car maps to where the thing
  is in physical space. Finding a car that is stored in a box is easy.
- **INV-3.** Moving something is easy: for example, taking a car out of its
  box and putting it in the bag that goes to a show.
- **INV-4.** Bad orders are handled. When something breaks at a show, logging
  what broke takes no effort, because the show is running and must go on.
  Anything can be bad-ordered in a couple of taps from the throttle as well
  as the shop: the locomotive being driven, or any car or other piece of
  equipment. A quick bad order takes whatever is known in the moment. The road
  and type are enough, as in "Union Pacific boxcar". The person chooses the road
  and the type from what the collection holds, and each choice narrows the
  other. The bad order is matched to the right record later, in the shop.
- **INV-5.** Bad-order reasons come as presets, and the user can add new ones.
  Each type of equipment has its own presets. When someone reports a bad order
  on a car or a locomotive, the screen lists only the presets for that type.
  The presets for a locomotive include "stalls" and "needs programming", and the
  presets for a car include "coupler" and "too light".
- **INV-6.** A label code is a short code that identifies one item or set.
  The code is kept in the record of that item or set. The code belongs
  to the item or set and stays with it when the box changes, so a code on
  a box's label is the code of the item or set the box belongs to. The
  user can always type the code. A label can be handwriting on something
  removable. The person decides whether to label at all. They also decide
  whether to use label codes. Either decision can cover the whole layout or only
  some places. What goes on a label is up to them.
- **INV-7.** Nothing is applied to a model or its packaging in a way that
  hurts resale. Labels are non-destructive.
- **INV-8.** The numbering scheme a layout already has is used as it is. The
  first scheme supported works like this:
  - The label code is the unique thing. A road number is not, because several
    cars can share a road number. Cars share a label code only if they belong
    to the same set.
  - In [JMRI](https://www.jmri.org/) the label code is stored after the road number. A car numbered
    12345 with label code 0042 has the JMRI road number `12345-0042`, and its
    label reads "0042" with the road and type.
  - A label code names an item or a set, not always one item. A set and its
    box share the set's code. An item in a set may carry an item number after
    the code, as in `12345-0042-1`. Not every item in a set has one.
- **INV-9.** A person can ask for all their boxcars, or for all
  their items of any other type. The answer lists what to grab
  and where it is. The list names each thing by its label code.
  A thing with no label code is named by its road and number, name, or box
  marking. A pick list can be narrowed by type, by road, by the maker of the
  model, and by place. If a person picks a place, the list also shows what is in
  the boxes and shelves inside that place. For locomotives, the list can also be
  narrowed by steam or diesel, and by the builder of the real locomotive. A
  person can also type part of a name to narrow the list. Dispatch-R looks for
  that text in the names of places too.
- **INV-10.** The next label code to use is easy to see. A label code given
  out or typed is unique across everything kept in one layout's folder
  (repeats that come in from elsewhere are kept and pointed out, INV-44),
  since one layout can model several railroads that share the same boxes, and
  short enough to write by hand. If label codes are used, a person can look
  up any code. If no item carries the code, Dispatch-R shows a message such as
  "No item has this code", along with the next code to use. A list shows the
  codes given out most recently. Each code is beside the item or set it belongs
  to.
- **INV-11.** A car that arrives in the mail, or is bought at a show, can be
  inventoried quickly. A record can be copied to start a new one, and a group
  of similar items, such as a run of numbered cars or a set, can be recorded in
  one step. Each item gets its own number. If label codes are used, each item
  also gets its own code. The items in one set can share the set's code instead
  (INV-8).
- **INV-12.** The system can suggest a place with room for a new item. A
  person can record the number of boxes a place has room for, or the length of
  its shelves. Dispatch-R then shows how full the place is. Given a container's
  inside measurements, it estimates how many things fit, from the sizes of what
  goes in (a box, or a car's length at its scale), and the person can correct
  the number. Common storage products (a hobby tote, a drawer unit, a divided
  tray) can be picked by name with their sizes already filled in. The list of
  products comes with Dispatch-R, and a person can add to the list. Because real
  contents come in many shapes (single boxes, set boxes, loose loads), how
  full a container is comes from the space its actual contents take, each by
  its own size where known, and is always shown as an estimate. Before putting
  something away, a person can check that it will fit in the place they
  have in mind. Dispatch-R also looks at how fast things have been arriving,
  and estimates when the space will run out. To decide whether a thing fits,
  Dispatch-R checks its volume and longest side. For example, an empty tub
  cannot hold a set box that is longer than the tub.
- **INV-13.** The shop has stages of work as well as faults. The stages are:
  - *Intake*: received, but not yet categorized. Something just bought goes
    here (INV-17);
  - *Needs programming*: the locomotive has a decoder that is not programmed;
  - *Needs test*: the locomotive is programmed but has not been run yet.
- **INV-14.** Having no label code is normal for an item, and Dispatch-R
  never treats it as an error. For someone who uses label codes, such an
  item has not been given a code yet: not yet found, or just bought and
  still in intake. Some people do not use them for the whole layout or for
  some places. Such a person never sees those items as waiting for a code,
  and finds them by road and number, name, or their own box marking.
  JMRI's operations keys each car and locomotive by its road and number
  and keeps only one of any that repeat. A layout can number its equipment in
  any way, and can use label codes everywhere, in some places, or nowhere.
  Every car and locomotive in JMRI's operations needs a road and number of its
  own. Before Dispatch-R adds a car or locomotive to JMRI's operations, it
  checks that no other car or locomotive there has the same road and number.
  Whether a locomotive known only from the roster is also put in JMRI's
  operations is settled in the inventory record. By default, copies are numbered
  the way the JMRI guide suggests for cars (3150-1, 3150-2). The numbering is a
  visible setting of the layout (JMRI-8). Dispatch-R records whether each suffix
  is a copy number or a label code. Some layouts have codes that could look like
  copy numbers. On those layouts, Dispatch-R writes copy numbers in a style that
  nobody could mistake for a label code. JMRI still leaves those copy numbers
  off printed paperwork. No number already in JMRI changes unless the person
  accepts the change, the data JMRI holds for an item is never lost short of
  emptying the trash (INV-48), and a locomotive's roster entry stays in JMRI's
  roster (apart from a record in the trash, INV-48). If an item has no road
  number, JMRI leaves the item out of its operations lists. Dispatch-R shows a
  note about that on the item. The note goes away when the item gets a number or
  when the person lets the item's name stand in for the number. Before
  Dispatch-R reads what follows a hyphen as a copy number or a label code, the
  person confirms how the folder's numbers are read, place by place where they
  differ. On the read-only screen that answer only changes what is shown. How
  all this is written is settled in the inventory record.
- **INV-15.** Equipment kept in storage can be marked out of service in JMRI,
  locomotives as well as cars.
- **INV-16.** "Show me all photos of this locomotive" should work. Dispatch-R
  does not manage photos itself. The requirement is for an integration that
  works nicely with an outside photo library that already does that job well
  (GOAL-4). [Immich](https://immich.app/) is an example. Once a photo library
  is connected, an item's photos appear with its record. Any photo opens
  to fill the screen, and a tap shows the photo at full size. However many
  photos an item has, its record stays short. It shows a chosen cover photo and
  the count. The full set opens as a gallery that loads photos as they come into
  view and can be swiped through. Dispatch-R only links to the photos,
  which stay in the photo library.
- **INV-17.** A person can say "I bought this at a show" without placing the
  thing anywhere yet. What they bought goes into intake (INV-13), recorded as
  received with no place and no label code. It stays in intake until it is
  categorized and placed.
- **INV-18.** A car whose label code is changed in JMRI is recognized as the
  same car, and its record is updated without asking. The match has to work
  although road numbers repeat. The user is asked only where two cars are alike
  in everything JMRI records, so that nothing can tell which one changed.
- **INV-19.** A place can have a short name as well as its full one, for
  wherever space is tight: an arrivals board, a column of printed paperwork, a
  phone screen. The short name is optional, and is offered already filled in
  with an abbreviation of the full name, which the user can change.
- **INV-20.** A pick list has two parts. One part lists the items that the
  person still has to get, and the other part lists the items already taken.
  Everything taken can be moved to a place in one step, such as the go bag for a
  show. After the show, Dispatch-R helps the person put everything away. The
  person picks the place to empty, such as the go bag. Dispatch-R then lists
  everything there that belongs somewhere else. For each item, the list shows
  which box the item goes into and where that box is kept. The person can then
  move everything on the list back in one step.
- **INV-21.** An item's record carries who made the model and its catalog
  number. A locomotive's record also shows whether the locomotive has a
  decoder. If it does, the record gives the decoder's maker, model, and address,
  and shows whether the decoder has sound. A car can have a decoder that runs
  its lights or sound, and the car's record then carries the same details. A car
  with no decoder is never marked as missing one. Rules about the address of a
  locomotive, or about driving or programming one, also apply to a car with a
  decoder.
- **INV-22.** Recording a new car or locomotive offers its length already
  filled in with the usual prototype length for its type, with the other
  common lengths to pick from. Any other length can be typed in scale feet,
  real inches, or real centimeters, and is converted using the layout's scale,
  or the scale of the item where it carries one. Real measurements are shown in
  inches or centimeters, as each person chooses in their personal menu,
  starting from their language's usual units.
- **INV-23.** Containers nest as deep as a person keeps them (a tote holding
  tubs and totes holding the boxes items come in). A storage container (a
  tote, a tub, a drawer, a carry case) can carry a label of its own, with a
  container code in a different scheme from item codes (for example, letters
  where items use numbers). A box never gets a code of its own: a code on its
  label is that of the item or set it belongs to (INV-6). A container can be
  away from its usual place for a while, such as a tub taken out to be worked
  on, and still shows where it belongs. A box sits inside a container or on
  a shelf. A model in its box is at that place. A model out of its box has
  its own place, and its box stays where it is (INV-36). Places of every
  type (a room, a shelf, a drawer, a tote, a tub, a box) form one tree of any
  depth, and the screens show the tree. A place can be added inside any other
  place or at the top level. Moving a place moves everything inside it. A place
  can carry a note on its conditions, such as an unheated shed or a liner that
  may harm paint over time, and can be marked as hard to get to (behind the
  layout, in the attic), which a pick list shows.
- **INV-24.** Things that are not rolling stock, such as piggyback trailers,
  shipping containers (as models), loads, structures, signals, and other
  accessories, can be inventoried like anything else: given a label code, a
  place, and a record, without being entered as cars. A load can be recorded
  as on a car, moving with it, and be moved from one car to another. JMRI keeps
  a note of each car's load. Dispatch-R keeps a link between a load and the car
  it is on. See decision record [0005](../architecture/0005-inventory.md) for
  more about that link and about JMRI's note. The record of which car carries a
  load is never changed behind the person's back.
- **INV-25.** Every way people keep a collection works, not just one: cars
  lined up on display shelves or on racks of storage track, in their original
  boxes on a shelf, loose in lined drawers, one per cell in divided storage
  tubs, in foam carry cases, parked in a staging yard, standing on top of a
  cabinet, or no system at all. A row of track on a shelf or rack is a place
  with an order and a length, like a yard track. It shows how full it is in feet
  of track and which car sits where along it. "On display" is a state of its own
  beside stored, on the layout, and in the shop. Some people store whole trains
  together (a tray or case per train, "tray 1 of 2"), so a place can be tied to
  a train and pulling it brings out the whole train. Others keep each stored
  car's card or waybill in a pocket at its slot, so a slot can carry the car's
  paperwork too. A place can also hold things in no order at all, such as a
  carry bag whose contents get shuffled at a show: what is in it is known,
  without positions. A place and a label code are optional, and everything can
  be saved without them. Labels are gently encouraged. The app suggests a label
  code, and prints a label for whatever the person chooses to label. The person
  chooses what the label shows. The label can show the road and number, the
  label code, or a list of everything a container holds. For example, the label
  on a bin can list one train's empty boxes. The app also lists the items that
  still have no label code. If a person has chosen not to use codes in a place,
  the app leaves out the items kept there. If an item has a label, a person can
  search for what the label shows and see where the item is kept. If a person
  never labels anything, the rest of the app still works. A person can mark a
  box some other way, such as with a sticky note or with writing on its end.
  That marking can be recorded, and a search then finds the box.
- **INV-26.** A record starts small and grows. Beyond the basics, a person can
  switch on groups of fields as they need them: buying and selling (where,
  when, price, condition when bought, the condition of the model, who owns it
  where a collection is shared, past owners, original box kept, whether it
  is a special run or limited edition, its number in the run, the series it
  belongs to (a club's car of the year), what it is worth now, for sale, sold,
  when and for how much); the prototype (builder, class, wheel arrangement,
  era, paint scheme, AAR car type, capacity, load limit, light weight, reweigh
  date, special markings, and a name for a car that carries one, such as a
  sleeper) apart from the model; equipment (couplers, wheels, a resistor axle
  for detection, weight (with its removable load and without it), lighting,
  sound, paint (painted and lettered, painted but not lettered, or
  undecorated, where road and number can stay empty), weathering, whether it
  is a kit or ready to run, build status, the work done (with what was used,
  such as paint, decals, and detail parts, and where each came from) and still
  to do, when a decoder was fitted, when it was last inspected); how it must
  be stored (on its side, or upright on its wheels as a crane or a car with a
  loose load needs); and operation (home-road, foreign, or interchange status,
  minimum curve radius, how many cars it can haul, service class, and the
  consist it runs in with its position and direction in that consist). They
  can add fields of their own, and link a record to outside catalogs and
  pages.
- **INV-27.** "Do I already own this?" answers fast on a phone at a show or a
  shop, and works offline. The check looks a thing up by road and number or by
  maker and catalog number, and also warns about duplicates when recording. A
  read-only copy of the collection and the wish list is saved on the phone
  with the offline page, so the check works with no connection, and it is
  refreshed whenever the phone is back in touch with Dispatch-R. Permissions
  govern the copy. Only a person allowed to see the collection gets it. Prices
  and values are left out unless that person may see them. The copy is removed
  when they sign out, or, when that permission is withdrawn, the next time the
  phone is in touch. It also expires after a set time with no contact.
- **INV-28.** The collection can be seen by road (reporting mark) and by
  country, as a for-sale list, and split between what is in service on the
  layout and what is stored, for people who rotate equipment.
- **INV-29.** People can bring in a collection they keep in a spreadsheet and
  take it out again as one, so no one's records are trapped in Dispatch-R.
  Before saving a spreadsheet's records, Dispatch-R shows everything it would
  leave out, including unused columns and formatting. Each tab can become a
  type of thing. Each column maps to a field or becomes a field the person
  adds (INV-26). A count on a row ("(2x)") becomes that many items (INV-11),
  and a location column becomes places (INV-23). The person chooses what their
  placeholders and combined values mean ("--", "Yes, Kit"). If a row or a
  cell has a color, the person can choose what the color means. Red might mean
  "sold". Tabs about the same items can be joined. For example, a tab of speed
  curves can be joined to the tab of locomotives. A person can also save the
  collection as a new spreadsheet. The new spreadsheet has the same columns
  as the one they brought in. Only someone who may see prices gets the price
  columns (INV-31).
- **INV-30.** A wish list sits beside the collection: wanted (now or someday),
  not sure it exists, owned, sold. The "do I already own this?" check shows the
  wish list at a show. A wish can be tied to a group (INV-37), and a group can
  have a target size ("autoracks: 25"), so what it still needs shows beside it.
- **INV-31.** The collection can be summed up at a glance: how many cars of
  each type, from each maker, of each road, or by any other field, as simple
  charts, counts, and shares, with totals where a field holds an amount (such
  as what was paid), the way people use pivot tables on their spreadsheets
  today. Records with no value in a field are counted too, not left out. A price
  is typed once, as it was paid, in any currency ("£85"). Dispatch-R keeps that
  price and also shows about what it was worth in the currency the layout uses
  on the day the item was bought. Totals add up those amounts. Other amounts,
  such as what an item is worth now, are in the currency the layout uses. The
  rates come from a table of past rates that is part of Dispatch-R, so this
  never needs the internet. An item bought after the table ends uses the newest
  rate in it. When Dispatch-R gets the rate for that day, from an update or from
  the internet, it corrects the amount once, and the amount then stays the same.
  With no rate for a currency, the price shows only as it was paid, and a total
  shows how many items it leaves out. If a price is in another currency,
  Dispatch-R needs the day the item was bought. If nobody entered that day, the
  price shows only as it was paid, and totals leave it out. Prices and values in
  tables, totals, charts, prints, and exports are left out for people who may
  not see them, as in INV-27.
- **INV-32.** Things beside the trains can be kept too, such as reference
  books, timetables, and railroad documents, with their own simple fields
  (title, author, year, publisher, type, price) and a place, like anything else.
- **INV-33.** Labels can carry a printed QR or bar code as well as the label
  code. Pointing a phone's camera at one opens that record (a box's label
  opens the item or set it belongs to). Scanning a box's label and then a
  place moves the box, and with it each model recorded as in it. If a model is
  recorded elsewhere, the scan asks whether the model moved too. Scanning a
  container and then a place moves the container and everything in it. The bar
  code that the maker put on a box can be scanned too: it lists every record
  carrying that bar code, opening it directly when there is only one (such a
  scan never moves anything), and a new record keeps the bar code, so the next
  box carrying it starts with the maker and catalog number filled in.
- **INV-34.** An optional module takes locations from tag readers: an RFID or
  NFC tag on a car, read as it passes a reader on the layout or sits on a
  shelf, updates where the car is without anyone typing it. It only reads tags
  whoever owns the model has chosen to fit. Dispatch-R never asks anyone to
  fit one, or to change a model in any other way.
- **INV-35.** An insurance report lists the collection with what each piece
  cost and is worth, its condition, and photos, in a form a person can hand to
  an insurer.
- **INV-36.** A model and the box it came in are tracked apart. While a car is
  out (in the go bag, on the layout, in the shop), its empty box stays in
  storage, and the app keeps track of where. Full boxes and empty ones can be
  kept in different places, and the put-back list shows where each model's empty
  box is. A model keeps its label code in its record even when it has no box.
  Dispatch-R never asks anyone to label or change a model. Whether a model
  carries a label of its own is the choice of whoever owns it, and tag reading
  (INV-34) reads only tags whoever owns the model has chosen to fit. A model
  sitting in another box (many boxes look alike) is still the same model, with
  its own label code, and the box is marked as mismatched until the two are
  swapped back.
- **INV-37.** People group equipment the way they run it: a named train or
  theme, such as a passenger train with its own power, an intermodal train,
  or a mixed freight. A car can belong to several groups (the same car in
  two different trains). Pulling a group shows which of its members are
  already out, in the go bag, on the layout, or in the shop, and lists only
  what is left to grab.
- **INV-38.** Each bad order has a level that shows how bad the
  problem is. "Runs, but needs a tweak" (speed matching, a car
  that is a little light) is kept apart from "out of service",
  so the quick fixes are easy to find and the equipment can still be used with
  care. The work still to do can be listed quickest first, so a spare half
  hour clears a few. Loose parts that belong with a bad order, such as a screw
  that fell out, can be noted with it and where they are kept. Raising a bad
  order from an item's record can also say where the item now waits, such as a
  repair tray. Some folders have JMRI tracks named for bad-order reasons
  (INV-40). In those folders, JMRI lists a bad-order item on the track that
  matches the reason. For example, a car with a bad coupler waits in a repair
  tray, and JMRI lists the car on the track for bad couplers. Dispatch-R saves
  the waiting place in the part of the folder that only Dispatch-R uses. The
  quick bad order (INV-4) needs no place.
- **INV-39.** Dispatch-R adds up the known weights of the items in a carry
  case (a container) and shows roughly how heavy the case is. A person packing
  for a show can aim at a weight as well as a count. While the person packs,
  Dispatch-R shows the total so far and how much room is left in each carry
  case.
- **INV-40.** Collections already kept in JMRI keep their own conventions. A
  folder that uses JMRI tracks for spots or bad-order reasons, locations for
  storage places, or label codes and notes written into the comment field, is
  understood as it is, and saving keeps those conventions, so JMRI reads the
  folder as it did before.
- **INV-41.** A storage planner helps someone set up or reorganize. The planner
  proposes a place for everything the person owns, once it has a list of their
  containers and the size of each one. Full boxes and empty ones are kept
  apart, and oversized sets go where they fit. Some space is left free for new
  arrivals, and some for bad orders still to come. The plan ends with a list of
  any containers the person does not need. Each suggestion shows the arithmetic
  behind it, and the person can change any of it before accepting.
- **INV-42.** Every scale works, not only N. The range runs from the smallest
  scales to garden railways and ride-on (live steam) scales: Z, N, TT, HO, S,
  O, large scale, the ride-on scales, and narrow-gauge variants such as HOn3
  and On30. The layout's scale applies to everything in it. An item may carry
  its own, because many people own equipment in more than one scale. The scale
  is what turns scale feet into real inches or centimeters, sets the usual box
  sizes used to estimate how much a container holds, and fills in usual
  lengths when recording. A scale that is not listed can be added by giving
  its ratio. One layout can mix gauges, such as HO standard gauge beside HOn3.
  Dual-gauge track, which carries both, works too. Dispatch-R records the gauge
  of every item and every track. For dual-gauge track, it records both gauges.
  Operations never send a car onto track it cannot run on.
- **INV-43.** Any list of the collection can also be shown as a table, like
  the spreadsheets many people keep today, with a column for each field. The
  person chooses the columns, their order, sorting, and filters, and can keep
  them as a named view, such as "operations prep" or "work to do". A view can
  show one type of thing (cars of one scale or one road, locomotives, passenger
  cars, books) or everything. A view can group rows by any fields in turn
  (diesel, then builder, then model), show a small photo on each row, and be
  printed or exported. The person can set rules that mark a view's rows and
  cells. For example, one rule might mark the items that are for sale, sold, or
  waiting for work. In a column of yes-or-no answers, another rule might give
  each answer its own mark. A list of recently opened records sits beside it.
- **INV-44.** Possible duplicates are pointed out: two items or sets with the
  same label code (other than the members of one set, INV-8), two items with
  the same road and name (a named sleeper or locomotive), and two locomotives
  on one layout that would answer the same commands. Locomotives
  answer the same commands if their decoder addresses match. A
  short 3 and a long 3 do not match. Sharing an address on purpose
  is a normal way to run locomotives together. That notice is marked once
  as "these run together" and stays quiet after. Taking any of those
  locomotives on a throttle still shows which others will answer and where
  each one is. A locomotive's decoder address and its road (cab) number are
  separate, and Dispatch-R never takes one to be the other, though the address
  may be suggested from the number and changed. Items that share a road and
  number are pointed out as well, and the notice stays quiet once the person
  marks them as intended copies. Copies the person numbered or coded apart
  themselves count as marked, while copies Dispatch-R numbered stay pointed
  out until the person marks them. Items with no road number are never pointed
  out as repeats. Those not recorded as undecorated or named can be listed as
  still needing one. Dispatch-R still saves a record that has a notice.
  Dispatch-R checks each label code that is typed or offered for a new or edited
  record. If the code is free (INV-10), Dispatch-R accepts the code. If the code
  is already taken, the record can join the set that holds the code (INV-8). If
  the record does not join that set, Dispatch-R refuses the code. Repeated codes
  that come in from a spreadsheet or a JMRI folder are kept and pointed out, and
  are settled by giving one of them a new code or by making them one set
  (INV-8). A record keeping a code it already had is never refused for it. Any
  other notice leads to renumbering or to marking the pair as intended.
- **INV-45.** A layout or a club can choose to set standards its equipment
  must meet, such as a coupler type, metal wheels, a resistor axle so detection
  picks up the car, or a recommended weight for the car's length. Where a
  published recommendation covers the car's scale (the NMRA's RP-20.1 gives one
  for some scales), it can be picked. Otherwise the layout enters its own. Each
  car's record then shows its recommended weight next to its own, and Dispatch-R
  lists what falls short of the standards, and any of it can be added to the
  work still to do in one step, so that a club's rules can be checked before a
  show. With no standards set, nothing is checked.
- **INV-46.** Every change of where an item is kept (stored, on display, on
  the layout) is kept as history: where it has been, when, and how it was
  moved (by a person, by scanning a label, or by a tag reader such as RFID).
  If a tag reader reads an item again and the item has not moved, Dispatch-R
  saves the time of the new reading. A person can look up when the item was last
  seen. The item's history stays as it was. A running train may pass many tag
  readers. Dispatch-R does not record each reading as a move. Dispatch-R can sum
  up the whole run in one history entry
  ([0001](../architecture/0001-architecture-outline.md), section 4). A list of
  recent moves updates as they happen.
- **INV-47.** Parts and supplies are kept by quantity: couplers, wheelsets,
  decoders, weights, track, and the like, each with a count, a place, and the
  sizes that set like parts apart (a wheelset's axle length, a coupler's shank
  length).
- **INV-48.** A deleted record is kept where it can be restored from, until
  the person empties it. While it waits there, its JMRI entries, roster file
  included, are kept as they were but left out of JMRI's files. Restoring it
  writes them back unchanged. If another car or locomotive has taken the same
  road and number, Dispatch-R follows the rules for repeated numbers in INV-14.
  Because Dispatch-R deleted the record and JMRI did not, it is never paired
  with a new JMRI entry by any rule (a road and number made again, as
  [0001](../architecture/0001-architecture-outline.md) section 5 allows for an
  entry deleted in JMRI, or a relabel): any possible match is shown to the
  person, who chooses whether to restore the record onto it or treat it as a new
  item. Emptying the trash, after asking, removes those JMRI entries for good
  and keeps the record's history.
- **INV-49.** A phone at a show with no connection can still record what
  happens: log what was bought and mark something as bad-ordered, placed on the
  layout, or moved. The changes wait on the phone and are sent when it is back
  in touch with Dispatch-R, and anything that changed meanwhile on both sides
  is shown to the person to settle, never overwritten silently.
- **INV-50.** Dispatch-R can suggest what to rotate in. Suggestions include what
  has not been to a show or on the layout for a while. Groups (INV-37) are
  suggested when they are short of a member, whether one is bad-ordered,
  missing, or sold, or the group is below its target size (INV-30).
- **INV-51.** Dispatch-R lists the trains that a person can make up from the
  cars they have packed. The list shows the length of each train. Dispatch-R can
  make the same list for the cars in any place. The cars for a train can come
  from a group, or the person can choose the types of car to use. At home, a
  person can find out whether the packed cars are enough for the length of train
  they want.
- **INV-52.** An item's record keeps its repair history: each bad order, what
  it was, when it was raised and when it was repaired.
- **INV-53.** Marking a bad order repaired offers to return the item to where
  it lives, to put it somewhere else, or to leave it where it is, and adds the
  entry to its repair history. In a folder that keeps bad orders as tracks
  named for their reason (INV-40), marking one repaired always takes the item
  off that track in the files JMRI reads.
- **INV-54.** Routine care can be kept for any item as a list of tasks (tune
  and lubricate the trucks, clean the wheels, check the couplers, service a
  locomotive), each with the date it was last done, ticked off from the item's
  record or the shop. A task can repeat after a set time or, for a locomotive,
  a set running time. Tasks that are due are listed with the shop's other work
  (INV-38). If a locomotive's roster entry has a running time from JMRI,
  Dispatch-R uses that running time. Time run under JMRI and under Dispatch-R
  both add to the running time. A person can correct it by hand. A place can
  carry a repeating task too, such as renewing the drying packets in a tub. With
  no tasks set up, nothing is ever due.
- **INV-55.** Documents can be kept with a record, such as a model's or a
  decoder's instruction sheet or a parts diagram: stored in the part of the
  layout's folder that only Dispatch-R uses, or linked from elsewhere, and
  opened from the record.
- **INV-56.** For layouts that run car-card operations, car cards can be
  printed from the collection, in the card sizes the person uses. A car card
  shows what identifies the car at a glance, since printed reporting marks are
  hard to read at small scales: color and markings, type, and road and number,
  with a photo where one is linked (INV-16). Its back can carry the car's
  repair history and the date each care task was last done (INV-52, INV-54),
  so card and record stay together.
- **INV-57.** Someone allowed to see everything a layout keeps can take a copy
  of everything, wherever its profile keeps it, in one step, to keep somewhere
  else. Photos and documents kept in other places stay there and are not part
  of it.
- **INV-58.** A locomotive's record offers, with one tap each, to drive it on
  a throttle and to program its decoder, where those are switched on.
- **INV-59.** Each person chooses which fields (INV-26), shown as rows, the
  record of every piece of rolling stock shows. One piece can have fields
  of its own. When a person adds a field to one piece, Dispatch-R offers a
  switch that adds the field to new pieces too. While the switch is on, each
  piece that the person adds has the field by default. On screen, "rolling
  stock" is the name for cars, locomotives, and all other equipment that runs
  on the rails. If a list or a record is only for cars, the screen uses the word
  "car". If the list or the record is also for locomotives or other equipment,
  the screen uses "rolling stock".
