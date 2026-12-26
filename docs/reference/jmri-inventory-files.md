# JMRI's inventory files

What a [JMRI](https://www.jmri.org/) layout folder keeps about the collection,
in the files Dispatch-R reads for its inventory: the locations, the cars, the
Operations list of locomotives, and the roster. This description is drawn from
real layout folders written by JMRI 5.x and from JMRI's help pages on
[Operations](https://www.jmri.org/help/en/package/jmri/jmrit/operations/Operations.shtml)
and the
[roster](https://www.jmri.org/help/en/html/apps/DecoderPro/Roster.shtml). It
describes what the files hold, not how JMRI's program is built. The section on
changes comes from running JMRI and comparing the files that it saved.

## The folder

A layout folder (JMRI calls it a profile, usually named with `.jmri` at the
end, though a copy may be renamed) is recognized by what is inside it: a
`profile/profile.properties` file, or in older profiles a `profile.properties`
at the top of the folder with no `profile/` folder (which holds no folder
settings, so the defaults below apply). The Operations files and, by default,
the roster sit in the profile's *user-files folder*, which is usually the
profile folder but need not be:

- `profile/` holds the profile's shared settings
  (`profile/profile.properties`). It also holds one folder per computer that has
  opened the profile, named by an ID JMRI gives that computer, each with its own
  `profile.properties`. These are Java properties files (colons, backslashes,
  and other characters are escaped), so they are read with a standard properties
  parser.
- The key `jmri-implementation.user-files` sets the user-files folder. The
  shared value is read first, and a missing shared value counts as
  `profile:`. A computer uses the value in its `profile.properties` instead
  only when the shared value does not start with `profile:`. If neither value is
  set, the user-files folder is the profile folder. If a computer has no folder
  of its own in `profile/`, or its folder has no `profile.properties`, the
  computer uses the shared value.
- The key `jmri-jmrit-roster.directory` sets the roster folder. JMRI reads
  it only from the shared settings. If the key is missing or empty, the
  roster folder is the user-files folder.
- A folder setting is a path, or a prefix followed by a path: `profile:`
  (the profile folder), `preference:` (the user-files folder),
  `settings:`, `home:`, and `program:` (JMRI's settings folder, the user's
  home folder, and the folder JMRI is installed in). These are read from the
  files, never assumed: a profile may keep its user files in a different
  folder on each computer. JMRI writes these paths with forward slashes. If
  the path after a prefix is absolute, JMRI uses it and ignores the prefix. A
  path with no prefix must be absolute, and JMRI reports an error when it is
  relative.
- `operations/`, in the user-files folder: the Operations files. Each file
  is an XML document whose root is `operations-config`. JMRI keeps the
  version from before the last save beside each one with `.bak` added (a
  writer keeps the same convention), may keep dated copies under
  `operations/autoBackups/`, and may keep manual copies under
  `operations/backups/`, may export the same lists as CSV files
  (`Export…Roster.csv`), and keeps train-building output under
  `operations/buildstatus/`. Only the XML files are the record; the rest are
  copies or by-products.
- When someone opens an Operations window or the `/operations/trains` web page,
  JMRI makes a dated folder in `operations/autoBackups/` before saving any file.
  Starting JMRI makes no folder. Reading the cars from JMRI's web server at
  `/json/cars` loads them and makes no folder either. JMRI 5.18 and 5.19.2 did
  this in a test with automatic backups on, the default setting.
- `roster.xml`, the roster's index, and `roster/`, one XML file per
  locomotive, in the roster folder.

The Operations files carry an XML declaration, a stylesheet line, and a document
type line before the root. They also carry a comment naming the JMRI version
that wrote them. Roster files carry a stylesheet line, and their root points to
JMRI's schema with `xsi:noNamespaceSchemaLocation`; those written by older JMRI
versions may also carry a document type line. The paths of the stylesheet and
the document type point into the folder JMRI is installed in, and the schema is
a jmri.org address; none of them is ever fetched. A writer keeps all these as
they are when it writes a file back. JMRI keeps the version from before the last
save of `roster.xml` and of each roster file beside it with `.bak` added, as for
the Operations files, and a writer keeps the same convention.

### While JMRI is saving

JMRI does not lock these files, so another program can read one halfway through
a save:

- JMRI saves an Operations file by renaming the old file to `.bak`, making a new
  empty file, and filling it. During the save, the file can be missing, empty,
  or cut short.
- The command "Reset Database" in Operations deletes the Operations files and
  keeps the `.bak` files. If a program finds only the `.bak` file, JMRI may be
  saving the file, or someone may have reset Operations.
- JMRI 5.14 and earlier save `roster.xml` by renaming the old file to `.bak` and
  then writing a new `roster.xml`, so it can be missing or cut short too. JMRI
  5.16 and later write the new roster to `roster.xml.new` and copy `roster.xml`
  to `.bak`. Then they rename `roster.xml.new` to `roster.xml`, so a reader finds
  a whole file.
- JMRI saves a `profile.properties` file by emptying it and filling it again, so
  the file can be empty for a moment. A finished file is never empty, because
  JMRI starts it with a comment. Reading an empty file as if it had no settings
  would give the wrong user-files folder.

## Locations and tracks: `operations/OperationsLocationRoster.xml`

Under `locations`, one `location` element per location, and inside it one
`track` element per track. JMRI has only these two levels; a folder that keeps
storage in JMRI uses a location for a room, a shelf unit, or a "storage"
heading, and its tracks for the boxes, drawers, or shelves.

- `location`: `id` (a short number, unique in the file), `name`, `comment`
  (free text; JMRI may store simple HTML formatting in it), and operating
  settings (`ops`, `dir`, `switchList`, and others) that inventory does not
  use. A `types` child lists the car and locomotive types the location accepts
  (`carType`, `locoType`, each with a `name`).
- `track`: `id` (the location's id, the letter `s`, then a number, such as
  `12s3`), `name`, `trackType` (`Spur`, `Yard`, `Interchange`, or `Staging`,
  capitalized as shown; older folders may instead have `locType`, with
  `Siding` for a spur, which JMRI still reads), `length` and `moves`, with its
  own `types` list.
- `length` is in the layout's length unit (`Operations.xml`, the `settings`
  element's `lengthUnit`, `Feet` or `Meter`; a folder saved by JMRI in another
  language may hold the translated word) and in scale units, as a length of
  track. Some folders use a large round number, such as 10000, to mean "no
  limit"; do not use that length to work out how much fits in a box or on a shelf.
- The file may also hold `divisions` and `schedules`, which inventory does
  not use and keeps as they are.

## Cars: `operations/OperationsCarRoster.xml`

Under `cars`, one `car` per car. Before it come the lists JMRI offers in its
pickers: `roads`, `types`, `colors`, `lengths`, `owners`, `loads`, the
`newKernels` list of kernels (cars kept together), and `options`. A writer
that gives a car a road, type, color, length, or owner not yet in its list
adds it to that list too. The lists name their entries differently (`road`,
`type`, `color`, and `owner` by a `name` attribute, `length` by `value`).

A `car` has:

- `roadName` (the reporting mark) and `roadNumber`: free text. The base
  number alone is not unique (many models carry the same base number), so some
  folders make each car unique by adding a box or label code, or a copy
  number, to the road number after a hyphen.
- `id`: always the road name and road number joined with nothing between them
  (`ATSF` and `12345-7` give `ATSF12345-7`). JMRI finds a car by road and number
  through it. JMRI rebuilds it on load wherever a stored id does not match, and
  changes it whenever the road name or number changes. It must be unique in the
  file. If two entries have the same id, JMRI 5.10 and later keep the first
  entry and drop the other, and a reader should do the same. Versions before
  5.10 keep the last entry. Cars with different road names can end up with the
  same id: `CN` with `W1` and `CNW` with `1` both give `CNW1`. A writer sets
  `id` from the road name and number whenever it writes either, and refuses a
  road and number whose joined id is already in use; a reader keys a car by its
  road name and number joined, as JMRI does, not by a stored `id` that may be
  stale.
- `type` (such as Boxcar, Hopper, or Autorack, one of the `types` list),
  `length` (scale, in the layout's unit), `color`, `weight` (in ounces as a
  model), `weightTons`, `built` (free text, usually a year but sometimes a
  month and year), `owner`, `comment` (free text).
- Current place: `locationId` and `secLocationId` are the ids of its location
  and track. A car at no location has neither; `locUnknown="true"` marks one
  whose location is not known. A car may also have a `locationId` with no
  `secLocationId`: it is at that location on no track. JMRI writes that for cars
  on a train between stops and leaves it so after a train is reset partway. A
  car whose stored track id is not one of that location's tracks is also read as
  at that location on no track. If no location has the ID in `locationId`, JMRI
  treats the car as being at no location.
- Movement in operations: its destination (`destinationId`,
  `secDestinationId`), its final destination (`nextDestId`,
  `nextDestTrackId`), the route it is on (`routeLocationId`,
  `routeDestinationId`, `routePath`), a spur schedule it is under
  (`scheduleId`, `wait`, `pickupId`, `nextLoad`), and where to return it
  empty or loaded (`rweDestId`, `rwlDestId`, and their track and load
  attributes). A car with any of these set, a `train`, or a clone (below)
  is part of a planned move. Moving the car in inventory changes what JMRI's
  trains will do. The inventory record decides how that is handled,
  including for a car in a kernel.

  JMRI uses `trainId` to find the train. If there is no `trainId`, it looks for
  the train's name in `train` instead. If `trainId` does not match any train,
  JMRI treats the car as not being on a train. The destination is where the
  car's train will set it out. A person can also set a destination on a car that
  is not on a train. If `destinationId` does not match any location, the car has
  no destination in JMRI. If `secDestinationId` is not one of that location's
  tracks, the car has a destination but no track there.
- Past movement, which inventory keeps unchanged: `lastLocationId`,
  `lastTrackId`, `lastTrainId`, `lastRouteId`, the `previous…` attributes,
  `divisionId`, `pickupTime`, and `setoutTime`.
- `outOfService="true"` when the car is out of service. Folders that keep
  stored cars in JMRI often mark them so, so that JMRI's train builder
  leaves them alone.
- Operating state that inventory reads but does not change: `load`, `train` and
  `trainId` (the train it is assigned to), `kernel` and `leadKernel`,
  `blocking`, `passenger`, `caboose`, `fred`, `moves`, `date`, `selected`,
  `value`, and `rfid`. JMRI ignores a `kernel` that is not in the file's list of
  kernels.

**Clones.** While a train built through a quick-service track exists, JMRI adds
a second `car` or `engine` with `clone="true"`. The clone stands in for the
original, and no physical item matches the clone. Its road number is the
original's, then `-(Clone)` and a number, such as `200-(Clone)0002`. JMRI 5.16
and later pad the number to four digits, and earlier versions write
`200-(Clone)2`. Every car in a kernel and every engine in a consist gets a
clone.

The clone's entry has the present location of the car or engine, its train, and
the place where that train will set it out. The original's entry looks as if
the train has already dropped it off there. A car's clone has the load that is
in the car now, and the original has the load it will have after the train
delivers it. When the train is reset, JMRI gives the original the clone's place
and load, and deletes the clone.

An item can have several clones, one for each time a built train will set it out
on a quick-service track. JMRI numbers the clones in the order it makes
them. The clone with the lowest number stands where the item is now. The
rule fails when a person resets an earlier train while a later one is still
built. Reset the last train built first, as JMRI's help recommends.

A reader never lists a clone as an item. The reader finds the clone's original
by its road name and the number before `-(Clone)`. It then shows the original
where the clone is. If there are several clones, it uses the clone with the
lowest number. The train, the destination, and a car's load come from that clone
too. JMRI does not copy `locUnknown` to a clone, so the location is unknown if
either the original or that clone has `locUnknown="true"`. A clone whose
original is not in the file is left out.

## Locomotives in Operations: `operations/OperationsEngineRoster.xml`

The same pattern for locomotives: the lists `models`, `types`, `lengths`, and
`newConsists`, then under `engines` one `engine` each, with `id`, `roadName`,
`roadNumber` (unique together, as for cars, with `id` formed the same way),
`model`, `type` (such as Diesel or Steam), `length`, `weightTons`, `hp`, `bUnit`
(a cab-less unit), `color`, `built`, `owner`, `comment`, `locationId`,
`secLocationId`, and `locUnknown` (read as for cars, a location with no track
included), `outOfService`, `train`, `trainId`, `destinationId`,
`secDestinationId`, and `consist` and `leadConsist`. JMRI ignores a `consist`
that is not in the file's list of consists.

`type`, `length`, `hp`, `weightTons`, and `bUnit` are values of the model as a
whole: JMRI keeps one value of each per model name, applies the last value it
reads for a model to every engine of that model, and writes that value onto each
of those engines on its next save. An empty value counts as one read and
replaces the model's value; an attribute that is left out does not. An engine
left out as a repeat of an earlier one still gives its values to the model. For
some models, JMRI has its own `type`, `length`, `hp`, and `weightTons`. If a
file leaves one of them out, JMRI uses its own value and writes it to the file
on its next save. If an engine has an empty `model`, JMRI still keeps its `type`
and `length`. It does not keep `hp`, `weightTons`, or `bUnit`. When JMRI saves
that engine, it writes `hp=""` and `bUnit="false"`. It does not write
`weightTons` at all. A writer changes these for the whole model, or changes the
engine's `model`, and a reader takes them as the model's.

This list is separate from the roster. A locomotive may be in either or
both, and the files hold no link between an Operations engine and a roster
entry. JMRI pairs them by guessing, taking the first match in this order:
road name and number, then number alone, then the number against the
roster entry's DCC address, then the number against the roster entry's
`id`. Empty road names and numbers are common in rosters, so the later
rules often decide.

When JMRI compares road numbers, a label code after a hyphen counts as part of
the number. If one of the two numbers has a label code and the other number does
not, JMRI does not pair the engine and the entry by road number. If someone
changes an engine's road number in Operations, JMRI leaves the roster entry
alone. If someone gives the roster entry the new number too, JMRI pairs the two
again.

JMRI can also import locomotives from the roster into Operations. If a roster
entry's road name and number match no engine, the import adds an engine for that
entry. The import leaves out an entry that has no road number. Suppose that an
engine's road number has a label code and the roster entry's number does not.
The import then adds a second engine for that locomotive.

Dispatch-R keeps a link of its own (record 0001, section 5). A folder may have
locomotives in the roster that Operations does not list, and the other way
round.

## The roster: `roster.xml` and the files it lists

`roster.xml` (root `roster-config`) lists every locomotive under `roster`, one
`locomotive` each, repeating the main fields of each locomotive file so that
a program can list the roster without opening every file. The per-locomotive
file in `roster/` (named by `fileName`) is the full record, with its root
`locomotive-config`. Only the files `roster.xml` lists are roster entries:
`roster/` may also hold pictures, a `consist/` folder, and leftover and
backup files, none of which is an entry. A change to a field that
both files carry is written to both, or JMRI shows the old value and may write
it back over the change. After `roster`, `roster.xml` has a `rosterGroup`
element listing the roster's groups.

JMRI can rebuild the roster's index from the files in `roster/`. If a file
there has a name that ends in `.xml`, a rebuild can make an entry of the file.
`roster.xml` does not have to list the file. JMRI 5.2, 5.16, and 5.18 were
each run on the made-up railroad in
`crates/jmri-records/tests/layouts/sample.jmri`, with a copy of a locomotive's
file beside the file. After a rebuild, a copy named `PHW_10.old-7f3k2m.xml`
was a second roster entry with the same DCC address. A copy named
`PHW_10.xml.old-7f3k2m` was not an entry.

A `locomotive` has `id` (the roster name, unique in the roster),
`fileName`, `roadName`, `roadNumber`, `mfg` (who made the model), `model`,
`owner`, `comment`, `dccAddress`, `maxSpeed`, `imageFilePath` and
`iconFilePath` (its pictures), and the decoder as read (`manufacturerID`,
`productID`, `developerID`).

In `roster.xml`, JMRI writes `<?p?>` for each line break in the `comment` of a
`locomotive` or its `decoder`. Inside an XML attribute, that appears in the file
as `&lt;?p?&gt;`. A program that reads `roster.xml` turns each one back into a
line break, and one that writes the file does the opposite. The per-locomotive
files have `&#xA;` for each line break.

The children of a `locomotive`:

- `decoder`: `model` and `family` from JMRI's decoder library, `comment`,
  `maxFnNum`.
- `locoaddress`: the address, kept in more than one place. JMRI looks first at
  the `number` and `protocol` children. If there is no `number` child, JMRI
  ignores `protocol` and reads the `number` and `longaddress` attributes of the
  `dcclocoaddress` child. The `locomotive` element's `dccAddress` attribute is
  read only when there is no `locoaddress`. An empty `number` gives no address.
  A `number` child or a `dccAddress` must be a whole number with no space before
  or after the digits, or the entry has no address. If an entry has no
  `locoaddress` and no `dccAddress`, JMRI gives it address 3, and saves that the
  next time it writes the roster. A reader should leave the address empty
  instead, because nobody chose that 3.

  JMRI stops reading the roster at an entry with either of these faults:

  - The `number` child is a whole number, but `protocol` is missing, empty, or
    not one JMRI supports.
  - The `number` child is missing, and `dcclocoaddress` is also missing, has no
    `number` attribute, or has a `number` attribute that is neither empty nor a
    whole number.

  That entry and all the entries and groups after it are left out, and are lost
  if JMRI then saves the roster. Any other program that reads the file should
  treat the entry as having no address. A program that writes the file must
  never write such an entry.

  A writer that changes the address sets every copy in both the index and the
  file for that locomotive (`number`, `protocol`, `dcclocoaddress`'s `number`
  and `longaddress`, and `dccAddress`); it clears an address by leaving
  `number`, `protocol`, `dcclocoaddress`'s `number`, and `dccAddress` empty, as
  JMRI does (the schema JMRI publishes does not allow that empty number, so a
  schema check flags files JMRI itself writes).
  - Among the protocols are `dcc_short`, `dcc_long`, `dcc`, `selectrix`,
    `motorola`, `mfx`, `m4`, `openlcb`, `tmcc1`, `tmcc2`, and `lgb`, and newer
    JMRI versions may add more. `tmcc1` and `tmcc2` are known only to JMRI
    5.16 and later (and the 5.15 test releases), so a writer writes one of
    them only where the entry already has it. Only the three `dcc` forms are
    DCC addresses. A protocol a reader does not know gives no usable address and
    is never taken as DCC.
  - `dcc_short` is a short address and `dcc_long` a long one. JMRI is
    inconsistent about a plain `dcc`: some parts of JMRI treat the address as
    long and others as short. Some entries have a `dccAddress` and no
    `locoaddress`. For those, JMRI decides between short and long by looking at
    which command station is connected. The file alone does not show whether a
    plain `dcc` or a `dccAddress` is short or long.
  - In `dcclocoaddress`, `longaddress="yes"` means a long address. If
    `longaddress` has any other value or is missing, the address is short.
- `functionlabels`: one `functionlabel` per named function, with its number,
  whether it latches (`lockable`), and its text.
- `attributepairs`: key and value pairs (`keyvaluepair`, with `key` and
  `value`). Some are pairs the person added. JMRI also keeps its own here:
  `OperatingDuration` (seconds the locomotive has been run),
  `LastOperated` (a date and time), and `RosterGroup:<group name>` with the
  value `yes` for each group the locomotive belongs to. Renaming or
  removing a group means changing these keys.
- `dateUpdated`.
- In the per-locomotive file only, `values`: the decoder's settings
  (`CVvalue`, and `decoderDef` with `varValue` entries).

Other attributes and children (`soundlabels`, `decoderModes`, `URL`,
`IsShuntingOn`, `locoDataEnabled`) are kept as they are. Empty attributes
are common and mean "not set".

## Settings: `operations/Operations.xml`

Inventory reads only two attributes of the element
`operations-config/operations/settings`: `lengthUnit` and `scale`. `scale`
is a number: 1 Z, 2 N, 3 TT, 4 HOn3, 5 OO, 6 HO, 7 Sn3, 8 S, 9 On3, 10 O,
11 Gauge 1, 12 G (1:24). The rest
(train building, manifests, switch lists, printing) is operations' and is
kept as it is.

## What JMRI writes when something changes

JMRI 5.2, 5.16, and 5.18 were run on a made-up layout. Scripts made the changes.
Some scripts filled in JMRI's windows and pressed the buttons. Other scripts
called JMRI directly. The files were compared before and after each change. If a
rule below names no version, all three versions follow it. As a last test, new
entries that follow these rules were added to the layout. All three versions
loaded the entries and saved them again without a change.

### How JMRI lays out the Operations files

- Each element is on its own line. The line is indented two spaces for each
  level. An element with nothing inside ends in ` />`.
- On Linux, JMRI ends every line with a line feed. The last line has one too.
  JMRI on Windows was not tried.
- In an attribute, JMRI writes `&` as `&amp;`, `<` as `&lt;`, `>` as `&gt;`, and
  `"` as `&quot;`. It writes a tab as `&#x9;`, a line feed as `&#xA;`, and a
  carriage return as `&#xD;`. An apostrophe, an accented letter, and a no-break
  space stay as they are. An emoji becomes a number, such as `&#x1f682;`. The
  letters in the number of an emoji are small. The `A` and the `D` in the codes
  for a line feed and a carriage return are capital.
- An empty list stays in the file as one element, such as `<cars />`.

### Lists of names

- JMRI sorts each list and drops repeated names. JMRI sorts the lengths as
  numbers and the other lists by character code. Digits come before capital
  letters, capital letters come before small ones, and accented letters come
  last. JMRI keeps `Boxcar` and `boxcar` as two different names.
- Cars and locomotives share the lists of roads, colors, and owners. These lists
  are in the car file. The locomotive file has the lists of models, locomotive
  types, and locomotive lengths. If a writer adds a locomotive with a new road,
  the writer adds the road to the car file.
- If a car or locomotive has a road, type, color, length, owner, or model that
  is not on its list, JMRI does not add the value to the list. JMRI loads the
  car or locomotive with the value that is in the file.
- If someone opens that car or locomotive in JMRI's edit window, JMRI asks
  whether to add the missing value to the list. If the person answers no, the
  window picks another value from the list and shows that value. If the person
  then clicks Save, JMRI saves the value that the window shows. If the value is
  on the list, JMRI does not ask.
- JMRI also asks about a locomotive with no model. If the person answers no, the
  locomotive gets the model that the window shows. When the person clicks Save,
  JMRI can change the length, weight, and horsepower of every locomotive of that
  model.
- If the list of owners has no empty name, JMRI also asks about a car or
  locomotive with no owner. When JMRI makes a new layout, it puts
  `<owner name="" />` in the list of owners.
- If someone adds a car type in JMRI's window for editing the car types, JMRI
  asks whether to change the locations and the trains too. No location or track
  accepts the new type until someone adds the type to its `types` list.

### The types that come with JMRI

These lists come from running JMRI 5.2 and 5.18 with empty settings. Both
versions have the same lists. The layout in
`crates/jmri-records/tests/layouts/techline.jmri` has the same types. JMRI 4.26
saved that layout.

- A new layout starts with 33 car types: `Baggage`, `Boxcar`, `Caboose`, `Coal`,
  `Coilcar`, `FlatBulkHead`, `FlatBHPaper`, `FlatBHWood`, `FlatTimber`,
  `FlatTrailer`, `FlatWood`, `Flatcar`, `Gon-scrap`, `Gondola`, `HopChem`,
  `HopCmnt`, `HopCoal`, `HopCoal-Ety`, `HopGrain`, `HopSand`, `Hopper`, `MOW`,
  `MOWBox`, `Passenger`, `ReefMech`, `Reefer`, `ReeferIce`, `Stock`,
  `Tank Food`, `Tank Gas`, `Tank Kero`, `Tank Oil`, and `Tank Veg`.
- A new layout starts with 10 locomotive types: `Diesel`, `Electric`, `Engine`,
  `Gas Turbine`, `Steam`, `Steam-heavy`, `Steam-light`, `Steam-mixed`,
  `Steam-pass`, and `Switcher`.
- A person can choose AAR (Association of American Railroads) codes for the car
  types in JMRI's settings. The list of car types then has 92 codes, such as
  `XM` for a boxcar. If a car has one of the 33 types, JMRI also changes that
  type to a code. For example, `HopCoal` becomes `HF-coal`. `Coal` and `Hopper`
  both become `HT`.
- The language of the computer decides which types a new layout starts with. If
  the computer is set to British English, a new layout starts with 10 car types
  in place of the 33. `Brake van` is one of the 10. If a person then chooses AAR
  codes, the layout still has those 10 types. If the computer is set to German,
  the 33 car types are the same as above, and the locomotive types have German
  names.

### A new car

Here is a made-up car:

```xml
    <car id="PHW9-0081" roadName="PHW" roadNumber="9-0081" type="Tank Car" length="36" color="Silver" weight="2.5" weightTons="50" built="1957" locationId="4" secLocationId="4s1" moves="0" date="" selected="false" owner="Kim" outOfService="true" comment="Needs a coupler" load="E" />
```

- The attributes are always in this order. The example does not need every
  attribute. The attributes of a car that is on a train are left out of this
  description. `value`, `rfid`, and `locUnknown` go between `owner` and
  `outOfService`, in that order. `blocking` goes just before `comment`.
  `passenger`, `hazardous`, `caboose`, `fred`, `utility`, `kernel`, and
  `leadKernel` go between `comment` and `load`, in that order.
- JMRI always writes `id`, `roadName`, `roadNumber`, `type`, `length`, `moves`,
  `date`, `selected`, and `load`. If the file leaves out `type`, `length`,
  `moves`, `date`, or `selected`, JMRI writes `type=""`, `length="0"`,
  `moves="0"`, `date=""`, or `selected="false"`. For a missing `load`, JMRI
  writes the value of the `empty` attribute of the `defaults` element in the
  list of loads. That attribute usually holds `E`.
- JMRI leaves out any other attribute that has no value. If `outOfService`,
  `locUnknown`, or `leadKernel` is not `true`, JMRI leaves it out.
- If a file has `weightTons=""`, JMRI leaves out `weightTons` when it saves.
- If `weightTons` is missing, JMRI works out the weight in tons:
  - If the car has `caboose="true"` or `passenger="true"`, JMRI uses nine tenths
    of the number in `length` and drops the fraction.
  - For all other cars, JMRI starts from `weight`. If there is no `weight`, JMRI
    uses `0`.
  - If there is a `weight`, JMRI multiplies the `weight` by a number for the
    layout's `scale` and drops the fraction. The number is 130 for Z, 80 for N,
    36 for TT, 20 for HOn3, OO, and HO, 16 for Sn3, 14 for S, 8 for On3, 5 for
    O, and 2 for Gauge 1 and G.
- If a car or a locomotive has no `color`, JMRI 5.18 writes `Black`. JMRI 5.2
  and 5.16 leave `color` out.
- JMRI sorts the cars by `id`. It compares the IDs one character code at a time.
  For example, `PHW10` comes before `PHW9`. `PHW9` comes before `PHW9-0080`.

### A new locomotive

Here is a made-up locomotive:

```xml
    <engine id="PHW14" roadName="PHW" roadNumber="14" type="Electric" length="71" color="Silver" weightTons="238" built="1934" locationId="4" secLocationId="4s1" moves="0" date="" selected="false" owner="Kim" outOfService="true" comment="Runs well" model="GG1" hp="4620" bUnit="false" />
```

- Up to `comment`, a locomotive's attributes are in the same order as a car's.
  After `comment` come `model`, `hp`, `bUnit`, `consist`, and `leadConsist`. A
  locomotive has no `weight` and no `load`.
- JMRI always writes `model`, `hp`, and `bUnit`. If the weight is not known,
  JMRI leaves out `weightTons`.
- JMRI sorts the locomotives by `id`. It compares the IDs one character code at
  a time.
- The values of `type`, `length`, `hp`, `weightTons`, and `bUnit` belong to the
  locomotive's model. See "Locomotives in Operations" above. If one locomotive
  of a model gets a new weight in JMRI, every other locomotive of that model
  gets the new weight in the same save.

### A changed car or locomotive

- **A new road number changes only `id` and `roadNumber`.** Even if the car is
  on a train or leads a kernel, its other attributes stay the same. The entry
  moves to its new place in the order. JMRI changes only the file that holds the
  entry. It leaves the roster alone.
- **Moving a car or locomotive changes only `locationId` and `secLocationId`.**
  If a person moves a car in JMRI's window, `moves` and `date` stay the same,
  and JMRI adds no `lastLocationId` or `lastTrackId`. If the person moves the
  lead car of a kernel, JMRI asks whether the other cars in the kernel move too.
  JMRI 5.16 and 5.18 ask the same about the lead locomotive of a consist. If the
  person answers yes, the places of the other cars or locomotives change too.
- If someone changes a car's length in JMRI's window, the window also works out
  a new `weight` and `weightTons`. The person can switch that off.
- If someone saves a car in JMRI's window, each line break in its comment
  becomes a space.
- **Deleting a car or locomotive removes its entry.** Its road, type, color, and
  owner stay on the lists. A kernel or consist stays on its list too. If the
  deleted car led a kernel, the first car left in the kernel gets
  `leadKernel="true"`. If the deleted locomotive led a consist, the first
  locomotive left in the consist gets `leadConsist="true"`.

### Where a car may stand

- If a track's `types` list does not include a car's type, the car can still be
  on that track. JMRI loads the car and leaves it on the track. In JMRI's
  window, a person sees a warning and can put the car there anyway.
- When JMRI builds a train, it can pick up a car from a track that does not list
  the car's type. The train and the place where the car is going must accept the
  type.
- If a car has a location but no track, JMRI leaves the car out of trains built
  there. The train's build report lists the car as having no track.

### A new track and a new location

Here is a made-up location with one track:

```xml
    <location id="6" name="Shelf 2" ops="1" dir="15" switchList="true" comment="" switchListComment="">
      <types>
        <carType name="Boxcar" />
        <locoType name="Diesel" />
      </types>
      <track id="6s1" name="Tote 1" trackType="Yard" dir="15" length="10000" moves="0">
        <types>
          <carType name="Boxcar" />
          <locoType name="Diesel" />
        </types>
      </track>
    </location>
```

- When JMRI makes a location, it puts every car type and every locomotive type
  in the location's `types`. A new track gets every type that its location
  lists. If a track in the file lists a type that its location does not, JMRI
  drops the type from the track when it loads the file.
- A new location's `id` is one more than the highest location `id` in the file.
  When JMRI makes a track, it takes the highest track number at the same
  location and adds one. If a location has `4s1` and `4s20`, the next track is
  `4s21`. If someone deletes the highest track or location while JMRI is
  running, JMRI does not use that number again before it restarts.
- JMRI sorts the locations by number. It compares the track IDs one character at
  a time. For example, `4s10` comes before `4s2`.
- A track of the type `Interchange` or `Staging` also has
  `onlyCarWithFD="false"`. A location with a staging track has `ops="2"`.

### Road numbers that JMRI's windows refuse

JMRI loads and keeps any road number that is already in the file, even one that
its windows refuse. If a person adds or saves a car or locomotive with such a
number, the window refuses it. The person then cannot save any other change to
that car or locomotive in the window.

- No version accepts any of the characters `. < > : " / \ | ? *`.
- JMRI 5.2 refuses a number that is longer than 10 characters.
- JMRI 5.16 and 5.18 accept some longer numbers. At most 10 characters come
  before the first hyphen. After that hyphen comes a whole number up to
  2147483647, or something in parentheses. A second hyphen may come next, with
  anything after it. For example, both versions accept `12345-0042-1`,
  `1234567890-0042`, and `1234567-(1)`. Both refuse `1234567890-AB` and
  `12345678901-0042`.

## What has to survive a write

Every element, attribute, comment, and processing instruction that Dispatch-R
does not change is written back as it was, in its place. Free-text fields
(names, comments, road numbers) are kept byte for byte, including any
formatting markup JMRI stored in them.
