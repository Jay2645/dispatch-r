# 0003. Label codes, layouts, and licenses

**Status:** Accepted

## The decision

1. **A label code belongs to an item or a set, never to its box.** The code is
   kept in the item's or set's record. If a label shows a label code, the code
   comes from that record. People choose what their labels show. They can use
   label codes everywhere on the layout, only in some places, or nowhere. Using
   no labels at all is a complete, supported way of working. Whether a model
   itself carries a label is its owner's choice. A storage container (a tote, a
   tub, a drawer, a carry case) may carry a container code, in a scheme of its
   own.
2. **A layout is one folder, and it may model several railroads.** A layout kept
   for [JMRI](https://www.jmri.org/) is laid out as JMRI lays out a profile
   ([0006](0006-reading-and-saving-a-layout.md)). Each railroad the layout
   models has its own name, herald, paperwork, region, and era. IDs are unique
   within the layout. Together with the ID of the layout, they are unique in the
   world. The scale belongs to the layout, and an item may carry its own.
3. **[LocoNet](https://www.digitrax.com/support/loconet/home/) is published
   under the project's license, as other open-source LocoNet projects are.** The
   license question has been put to [Digitrax](https://www.digitrax.com/).
   Digitrax's answer could change only the LocoNet crates.
4. **JMRI's decoder and signal definitions are converted into formats made for
   Dispatch-R and shipped under the project's license, with credit to JMRI.**

The project's owner has decided each point, and these requirements record the
decisions:

- Point 1: INV-6, INV-8, INV-10, INV-14, INV-23, INV-25, and INV-36
- Point 2: UI-15, UI-21, INV-22, and INV-42
- Point 3: HW-8
- Point 4: JMRI-6 and section 17

## 1. Label codes

### Why

A box is packaging (N scale calls it a jewel case), and models move between
boxes. Many boxes look alike, and a model put back in the wrong one is still the
same model (INV-36). What a person looks for is the item, so its code stays with
it, whichever box it is in. A code that belonged to the box would turn a model
in a swapped box into a different model.

### Rules

- **The short code on a label ("0042") is a unique code that the user gives an
  item or a set** (repeats that arrive from a spreadsheet or a JMRI folder are
  kept and pointed out, INV-44). The code is kept in that item's or set's
  record. People read and type the code, and search by it. The permanent ID
  works behind the scenes (0001).
- **A box may carry a label.** A code on a box's label is the code of the
  item or set it belongs to. A set and its box share the set's code, and an
  item in a set may carry an item number after it, as in `12345-0042-1`.
- **A box is a place in the tree of places,** with its own permanent ID. It
  sits inside a container or on a shelf, and a model in its box is at that
  place. A model out of its box (in the go bag, on the layout, in the shop)
  has its own place, and its box stays where it is (INV-36). A model sitting
  in another box is still the same model, and the box is marked as mismatched
  until the two are swapped back.
- **Scanning a box's label and then a place moves the box** (INV-33). The
  models move with it only if they are recorded as in it. If a model is
  recorded elsewhere, the scan asks whether the model moved too.
- **A box never gets a code of its own.** A storage container (a tote, a tub, a
  drawer, a carry case) may have a container code. Container codes follow a
  different scheme from item codes. For example, container codes can use letters
  if item codes use numbers.
- **The next code offered is one past the highest in use** in the same
  scheme, anywhere in the layout, counting any that have been set aside for a
  device working offline. A lower one that happens to be unused is handed out
  only if the user says it may be, because it may already be written on a
  label. Item codes and container codes each count on their own.
- **An item with no label code is an ordinary state.** For someone who uses
  label codes it has not been found or coded yet, or has just been bought and
  waits in intake. A person can also leave label codes out of the whole layout,
  or out of some places only (INV-14). The items there are never shown as
  waiting for a code.
- **Copies that share a road and number in JMRI's files** are kept apart
  there as INV-14 sets out, whether they are coded or not.

## 2. Layouts and railroads

### Why

One layout often models more than one railroad: two railroads side by side,
or a railroad and the line it interchanges with. The name, the herald, the
paperwork, and the region and era of the Realistic screens belong to the
railroad a person is looking at. The folder, the IDs, the scale, the people,
and the collection and where it is kept belong to the whole layout. Label
codes run across the whole layout, because the railroads it models share the
same boxes and shelves (INV-10).

### Rules

- **The layout** is one model railroad, or a collection kept without track. A
  layout includes any track it has and everything that goes with it (the
  equipment, where it is stored, the people). Dispatch-R keeps a layout as one
  folder, laid out as its home program expects
  ([0006](0006-reading-and-saving-a-layout.md)). The layout has a name and a
  permanent ID of its own. One server runs one layout.
- **A railroad** is one of the real or made-up railroads a layout models. A
  railroad is a thing in the layout with its own ID, name, herald, paperwork,
  region, and era. A train's or a car's paperwork carries the herald of the
  railroad it belongs to. Places, the shop, and the dispatcher's desk can belong
  to one railroad or be shared (UI-15). A shared place, shop, or desk follows
  the region and era of the layout's first railroad until someone chooses
  another region or era for it. The layout has one fast clock and one model
  date, shared by every railroad (UI-20).
- **IDs are unique within the layout.** Together with the ID of the layout, they
  are unique in the world. An ID that arrives from another layout is always read
  together with the ID of the layout it came from.
- **The layout has a scale, and an item may carry its own,** because many
  people own equipment in more than one scale. Dispatch-R uses the item's scale
  to turn scale feet into real inches or centimeters, and to fill in usual
  lengths (INV-22). An item with no scale of its own takes the layout's scale.
  See INV-42 for gauges.

## 3. The LocoNet license question

### Why

LocoNet is written from Digitrax's published LocoNet Personal Edition and
other public descriptions of the protocol. Digitrax provides the Personal
Edition for private, non-commercial use, not for products intended for
distribution to others, and grants no open-source license.
Other open-source LocoNet projects publish their code under open licenses
all the same, and Dispatch-R does as they do (HW-8). LocoNet lives in crates
of its own that nothing else depends on (0001, section 6). If Digitrax
asks for LocoNet to be withdrawn, taking its line out of the program's
list removes it, and the rest builds and runs as before.

### Details

- The LocoNet crates are written, published, and released under the
  project's license like the rest.
- The license question has been put to Digitrax. If Digitrax offers license
  terms, the LocoNet crates adopt them. If Digitrax asks for LocoNet to be
  withdrawn, only those crates are removed.
- "LocoNet" is credited as Digitrax's registered trademark in the
  documentation and on the about and licensing screen.

## 4. JMRI's decoder and signal definitions

### Why

JMRI's maintainers have said, on the public jmriusers list
(<https://groups.io/g/jmriusers/topic/licensing_question_using/122466233>),
that its decoder definitions and signal system definitions may be converted
into formats made for Dispatch-R and shipped under this project's license, with
credit. Shipping a converted set means decoder programming works at a show
with no internet and no JMRI installed (JMRI-6).

### Rules

- The definitions are converted into formats made for Dispatch-R and shipped
  with the program, under the project's license.
- Every converted file starts with a short comment, in the form that file uses
  for comments, saying that the original content comes from JMRI (jmri.org).
  The documentation credits JMRI® next to the licensing information.
- JMRI's original files are never copied into the repository.
- A person can get a newer set in two ways. Dispatch-R can download and convert
  the set when someone asks for it. That online feature is off until someone
  switches it on. A person can also import the set from a JMRI installation or a
  downloaded archive. Dispatch-R shows how old its set is and keeps the shipped
  set as the fallback (JMRI-6).
