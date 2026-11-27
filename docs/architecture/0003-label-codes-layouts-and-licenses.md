# 0003. Label codes, layouts and licenses

**Status:** Accepted

## The decision

1. **A label code belongs to an item or a set, never to its case.** The code
   is kept in the item's or set's record, and the label on its case shows it.
   A model need not carry a label; whether it does is the choice of whoever
   owns it. A storage container (a tote, a storage box, a drawer, a carry box)
   may carry a container code, in a scheme of its own.
2. **A layout is one folder, and it may model several railroads.** The folder
   is laid out as JMRI lays out a profile. Each railroad the layout models has
   its own name, herald, paperwork, region and era. IDs are unique within the
   layout, and the layout's own ID makes them unique in the world. The scale
   belongs to the layout, and an item may carry its own.
3. **LocoNet is published under the project's license, as other open-source
   LocoNet projects are.** The license question has been put to Digitrax, and
   only the LocoNet crates change if Digitrax answers.
4. **JMRI's decoder and signal definitions are converted into Dispatch-R's own
   formats and shipped under the project's license, with credit to JMRI.**

The project's owner has decided each point, and the requirements record them
(INV-6, INV-8, INV-10, INV-23 and INV-36; UI-15, UI-21, INV-22 and INV-42;
HW-8; JMRI-6 and section 17). This record supersedes the passages of the
architecture outline ([0001](0001-architecture-outline.md)) named under each
point below. The rest of 0001 stands.

## 1. Label codes

### Why

A case is packaging, and models move between cases: many cases look alike,
and a model put back in the wrong one is still the same model (INV-36). What a
person looks for is the item, so its code stays with it, whichever case it is
in. A code that belonged to the case would turn a model in a swapped case into
a different model.

### How it works

- **The short code on a label ("0042") is the user's own unique code for an
  item or a set.** It is kept in that item's or set's record. It is what a
  person reads, types and searches by. The permanent ID works behind the
  scenes, as 0001 says.
- **The label goes on the case.** A case's label shows the code of the item
  or set it belongs to. A set and its case share the set's code, and an item
  in a set may carry an item number after it, as in `12345-0042-1`.
- **A case is a place in the tree of places,** with its own permanent ID.
  It sits inside a container or on a shelf, and a model in its case is at
  that place. A model out of its case (in the go bag, on the layout, in the
  shop) has its own place, and its case stays where it is (INV-36). A model
  sitting in another case is still the same model, and the case is marked as
  mismatched until the two are swapped back.
- **Scanning a case's label and then a place moves the case** (INV-33). The
  models move with it only if they are recorded as in it. If a model is
  recorded elsewhere, the scan asks whether the model moved too.
- **A case never gets a code of its own.** A storage container (a tote, a
  storage box, a drawer, a carry box) may: a container code, in a scheme
  apart from item codes (for example, letters where items use numbers).
- **The next code offered is one past the highest in use** in the same
  scheme, anywhere in the layout, counting any that have been set aside for a
  device working offline. A lower one that happens to be unused is not handed
  out unless the user says it may be, because it may already be written on a
  label. Item codes and container codes each count on their own.
- **An item with no label code yet is an ordinary state:** it has not been
  found yet, or has just been bought and waits in intake.

### What it replaces in 0001

- **Section 1, "Two kinds of request",** the bullet that begins "A new box
  code can collide". It now reads: a new label code can collide, so it is
  treated as a change. A device that creates things while offline may only
  use item and container codes that the layout has set aside for it
  beforehand, each scheme counted on its own. One that
  has used them up records the new item with no label code yet, and the code
  is given when the device is back in reach. A request to create an item, a
  set or a container whose code is already taken is shown to the person; it
  never goes through by itself.
- **Section 5, "Identity",** in the list of things that have an ID: "box"
  means each case and each storage container.
- **Section 5, "Identity",** the bullet that begins "The code on a label is
  something else", apart from its account of how JMRI prints what follows a
  hyphen, which stands. Its rules are replaced by the ones above. How a code
  is carried in JMRI's fields is a setting of the layout, not built in.
- **Section 5, "Identity",** the whole bullet that begins "A match that
  fails". It now reads: a match that fails is never patched up silently. If
  an ID has lost its JMRI entry and an unfamiliar entry has appeared in the
  same load (a renumbering, a relabel, or a thing deleted and added again),
  Dispatch-R does not guess, because quietly making a new ID would orphan the
  old one in Home Assistant and in anything already published. It lists the
  pair and the user decides, unless a rule settles the match; a match that
  follows from a rule is not a guess. Where a layout carries its label codes
  in the road number, a car relabeled in JMRI comes back with a different
  label code and everything else the same. Road numbers repeat as a matter of
  course under such a scheme, so the rule pairs entries one for one: it
  settles a relabel when one entry has gone missing and one has appeared that
  agree on road, type and base number. Where several fit at once, the item
  number and the other things JMRI holds for a car (its color, length, owner,
  date built and the like) tell them apart. Only when two entries are alike
  in everything JMRI records is the user asked (INV-18). The inventory record
  sets the rules out.
- **Section 5, "What the model contains",** the bullet on places. Places are
  one tree of any depth (a room, a shelf, a drawer, a tote, a storage box, a
  case; or a yard and its tracks), and an item need not have a place or a
  label code. Cases are places as above. The rest of the bullet stands.
- **Section 5, "Working with JMRI",** the bullet that begins "Conventions are
  fair game": it is a label code that is carried after the road number, and
  each such convention is a setting of the layout.

## 2. Layouts and railroads

### Why

One layout often models more than one railroad: two railroads side by side,
or a railroad and the line it interchanges with. Some things belong to the
railroad a person is looking at: its name, its herald, its paperwork, and the
region and era its Realistic screens follow. Others belong to the whole
layout: the folder, the IDs, the collection and where it is kept, the
scale, the people. Label codes run across the whole layout, because the
railroads it models share the same cases and shelves (INV-10).

### How it works

- **The layout** is one model railroad, or a collection kept without track:
  its track, if any, and everything that goes with it (the equipment, where it
  is stored, the people). Dispatch-R keeps it as one folder, laid out as JMRI
  lays out a profile, with a name and a permanent ID of its own. One server
  runs one layout.
- **A railroad** is one of the railroads a layout models, real or made up. It
  is a thing in the layout with its own ID, name, herald, paperwork, region
  and era. A train's or a car's paperwork carries the herald of the railroad
  it belongs to. Places, the shop and the dispatcher's desk can belong to one
  railroad or be shared (UI-15). A shared one follows a region and era chosen
  for it, the layout's first railroad's until someone changes it. The layout
  has one fast clock and one model date, shared by every railroad (UI-20).
- **IDs are unique within the layout,** and the layout's own ID makes them
  unique in the world. An ID that arrives from another layout is always read
  together with the ID of the layout it came from.
- **The layout has a scale, and an item may carry its own,** because many
  people own equipment in more than one scale. An item's scale, or the
  layout's where the item has none, turns scale feet into real inches or
  centimeters and fills in usual lengths (INV-22). Gauges are as INV-42 says.

### What it replaces in 0001

- **"What this record is for",** the word **Railroad**. It is replaced by the
  two words above.
- **Every passage that uses "railroad" for the folder or what is kept in
  it** now reads "layout": the railroad folder, the railroad's ID, the
  railroad as one of the three kinds of state in section 4, the railroad in
  memory, a railroad checked out, a thing that belongs to another railroad,
  and the install's owner as the one in charge of the railroad an install
  runs. Wherever section 5 puts the railroad's ID beside a thing's ID to make
  it unique (in Home Assistant, in AT Protocol records, in a visiting thing's
  pair of IDs, in a check-out), it is the layout's ID. "Railroad practice"
  keeps its meaning.
- **"The decisions, in one page", decision 10, and section 14, "One server
  runs one railroad".** One server runs one layout. A second layout on the
  same computer is a second copy of the program with its own two folders. The
  railroads one layout models share its server.
- **Section 8, "Translation, from the first screen",** where region belongs.
  Region belongs to each railroad the layout models, so one layout can follow
  more than one region; era is the same (UI-21). Language still belongs to
  the person or the device.

0001 says nothing about scale; this record places it.

## 3. The LocoNet license question

### Why

LocoNet is written from Digitrax's published LocoNet Personal Edition and
other public descriptions of the protocol. Digitrax provides the Personal
Edition for private, non-commercial use, not for products intended for
distribution to others, and grants no open-source license.
Other open-source LocoNet projects publish their code under open licenses
all the same, and Dispatch-R does as they do (HW-8). LocoNet lives in crates
of its own that nothing else depends on (0001, section 6), so if Digitrax
asks for it to be withdrawn, taking its line out of the program's list
removes it and the rest builds and runs as before.

### How it works

- The LocoNet crates are written, published and released under the
  project's license like the rest.
- The license question has been put to Digitrax. If Digitrax offers terms, the
  LocoNet crates take them on. If Digitrax asks for LocoNet to be
  withdrawn, only those crates are removed.
- "LocoNet" is credited as Digitrax's registered trademark in the
  documentation and on the about and licensing screen.

### What it replaces in 0001

- **"What this record leaves to later records",** the hardware record's row:
  how LocoNet is written, licensed and credited is as this section and HW-8
  state. This replaces the row's words from
  "and how the open projects that already speak LocoNet" to the end of its
  Decision cell; the
  rest of the row stands.

## 4. JMRI's decoder and signal definitions

### Why

JMRI's maintainers have said, on the public jmriusers list
(<https://groups.io/g/jmriusers/topic/licensing_question_using/122466233>),
that its decoder definitions and signal system definitions may be converted
into Dispatch-R's own formats and shipped under this project's license, with
credit. Shipping a converted set means decoder programming works at a show
with no internet and no JMRI installed (JMRI-6).

### How it works

- The definitions are converted into Dispatch-R's own formats and shipped
  with the program, under the project's license.
- Every converted file starts with a short comment, in that file's own
  comment form, saying that the original content comes from JMRI (jmri.org).
  The documentation credits JMRI® next to the licensing information.
- JMRI's original files are never copied into the repository.
- A newer set can be fetched and converted on demand, an online feature that
  is off until someone switches it on, or imported from a JMRI installation or
  a downloaded archive. Dispatch-R shows how old its set is and keeps the
  shipped set as the fallback (JMRI-6).

### What it replaces in 0001

- **Section 6, "How a module's data is saved and what it may touch",** "the
  decoder library's data pack". The files the decoder module reads outside the
  layout's folder are its definitions: the set shipped with the program and
  any newer set fetched or imported.
- **"What this record leaves to later records",** the decoder record's row:
  whether JMRI's decoder data may be shipped beside Dispatch-R, and the
  license question before the first installer, are settled by this record.
  The decoder record designs the decoder definitions' format and their
  conversion; the dispatching record does the same for signal definitions.
