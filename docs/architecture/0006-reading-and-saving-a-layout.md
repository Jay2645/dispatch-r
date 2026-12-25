# 0006. Reading and saving a layout

**Status:** Accepted

## The decision

1. **Dispatch-R works with its own records of a layout:** cars, locomotives,
   places, faults, and so on.
2. **A storage module connects Dispatch-R to one other model railroad program.**
   It turns that program's data into Dispatch-R's records, and turns changes into
   files in the way that makes the most sense to that program.
3. **Dispatch-R comes with a storage module for [JMRI](https://www.jmri.org/).**
   A new layout is kept in a JMRI folder unless someone picks another program.
   Anyone can write a storage module for another program without changing the
   crates that this project publishes.
4. **Each layout has one home program.** The layout's data is kept in the form
   that this program uses. The home program has the last word on everything it
   has a place for. What it has no place for goes in Dispatch-R's extras. If the
   write guard was tripped, a person confirms which version is accurate
   ([0007](0007-saving-changes-to-a-layout.md), section 3).
5. **Everything about JMRI stays in the crates made for it,** along with the
   libraries that read XML and Java properties. The rest of Dispatch-R builds
   without them.

The requirements this answers are ARCH-9, JMRI-1 to JMRI-4, and JMRI-8. Records
0001 to 0005 describe a layout whose home program is JMRI. A storage module for
another program follows the files and behavior of that program instead.

## 1. The records

- **Each shared-model module defines the records and changes for its own part of
  the model** (0001, section 6). They are in its shared crate and use
  Dispatch-R's terms. A storage module depends on the shared crates of the
  modules whose data its program keeps. If a program has no signals, its storage
  module leaves signals out, and Dispatch-R keeps them in the extras.
- **Every record carries the key that the home program gives the thing.** The
  key is text, and no two things of the same type in a layout share one.
  Dispatch-R compares keys and never takes one apart. If a program gives a place
  no key, the storage module can use the names of the place and of the places
  that contain it. Renaming the place then looks like one place gone and a new
  one, and a person pairs them (0005, section 8). The extras hold the permanent
  ID that belongs to each key (0001, section 5).
- **The key is separate from the road number.** JMRI makes the key from the road
  name and the road number. Another program can make its keys in a different
  way.
- **Places have any number of levels.** The record of a place names the place
  that contains it. The record of a place at the top of the tree leaves that
  name out. If the program has types of track, such as a spur or a yard track,
  the record gives the type.
- **A locomotive has an equipment side and a DCC side** (0001, section 5). A car
  with a decoder has both sides too. The storage module hands over whichever
  sides the program keeps. A program that keeps the two in separate lists, as
  JMRI does, hands over separate records, each with its own key. If the program
  itself ties the two sides together, the equipment record also gives the key of
  the DCC side, and that key decides the pair. Without that key, the rules in
  [0005](0005-inventory.md) pair them. The roster module gives the equipment
  module what it needs from each DCC record. If a program keeps the decoder
  address inside the record of the car or locomotive, the storage module makes a
  DCC record from it, and the equipment record names that DCC record. The module
  gives each of these DCC records a key that no other DCC record has, even if a
  car and a locomotive share a key.
- **Sometimes the key of the DCC side does not lead to one pair.** If the DCC
  records were read and none has the key, the rules in 0005 apply. If the DCC
  records cannot be read now, Dispatch-R looks for the key in the last good copy
  (section 2). If that copy has no such key, the screen shows that the DCC
  record of that car or locomotive cannot be read now. The person is not asked
  to pair it. If several equipment records give the key of the same DCC record,
  none of these records is paired with any other until the person says which one
  is right.
- **Text is handed over as the person typed it.** Finding a label code in a road
  number or a comment is the equipment module's job, and works the same for
  every program.

## 2. Reading

- **Each type of record is read separately.** For now, a storage module reads
  four types of records: places, cars, the equipment records of locomotives, and
  the DCC records of cars and locomotives. For each type, the storage module
  gives the records or the reason it cannot read them now. If the DCC records
  are on a drive that is not connected, Dispatch-R still updates the cars. If
  the module cannot read the places, each car's record still has the key that
  the program saved for the car's place.
- **The module reports each file that it cannot read.** If a program does not
  save DCC records, its storage module gives an empty list. Other programs save
  DCC records in a file. If that file is missing, the storage module reports
  that there is no file. If a program is saving the file when the module tries
  to read it, the module reports that the file is being saved. If Dispatch-R
  cannot find a layout's folder, Dispatch-R reports an error. The drive that
  holds the folder may not be connected. Some programs save one type of record
  in several files. If the module can read only some of those files, it reports
  an error for the whole type. If the module left out the cars it could not
  read, Dispatch-R would treat those cars as deleted.
- **Dispatch-R keeps the last good copy of each type.** The storage module keeps
  no copy. Dispatch-R also saves a list of the types that the layout has had
  records of. If a drive is not connected after a restart, that list keeps the
  layout from looking empty.
- **A folder on another computer needs a person's approval.** The files of a
  layout can name any folder, and a layout can come from a stranger. Opening a
  network folder can send the person's sign-in to the computer that holds the
  folder. Dispatch-R does not open a network folder before someone approves it.
  Until then, Dispatch-R treats the folder like a drive that is not connected.
  If the person opens a layout by a path that names a share, that share needs no
  approval. Dispatch-R checks a path and every link in the path before opening
  anything. The rule is the same on every operating system. A mapped drive or a
  mounted share counts as a folder on this computer, because a person set it up.
- **An approval covers one share on one server.** At first, only the install's
  owner can approve a share. The owner can let other people approve shares.
  Dispatch-R saves approvals with the install. A layout from a stranger cannot
  bring an approval with it.
- When the home program changes something, the storage module gives the new
  records. Dispatch-R works out what changed (0005, section 8).

TODO: have the server program ask for the approval and save it.

## 3. Saving

- **A change is saved whole, or the person is told what was not saved.** One
  change can touch records from several modules, such as a new locomotive's
  equipment and roster records. If the home program has changed one of the files
  to be written, none of the home program's files is written, and the change
  waits (0007, section 3). The parts of a change that waits can reach the home
  program's files at different times (0007, section 7).
- **The home program may act on a change.** For example, moving a car can change
  what JMRI's trains do with it. The person is told about such an effect and
  agrees before anything is saved.
- **Nothing is dropped silently.** Dispatch-R saves in the extras every fact
  that the home program has no place for, as part of the same change. If the
  program holds only a simpler version of a fact, the extras keep the full one.
- **The extras have the same form for every home program.** The server shell
  reads and writes them.
- The rules in 0004, section 12 apply to every storage module.

## 4. The layout's folder

A layout is one folder, whatever its home program is. The folder holds the home
program's files, laid out as that program expects, and the extras. The extras go
where the home program ignores them. If a program keeps its data in a database
or on a server, write a decision record before you add support for that program.
A copy or a check-out of the folder would leave that data behind.

## 5. Crates

| Crate | Contents | Used by |
|---|---|---|
| `jmri-records` | Reads JMRI's files and changes values in them. Stands alone, with nothing about Dispatch-R in it. | the storage module for JMRI |
| `dispatchrr-jmri-storage` | The storage module for JMRI. It names the files of a JMRI profile that Dispatch-R has to read, and turns what they hold into Dispatch-R's records. | the program's list of modules |
| `dispatchrr-equipment` | The equipment records, and the interface that a storage module for them fulfills | the server, the browser, and every storage module |

- **JMRI has two crates so that the reader can be used alone.** Any
  [Rust](https://www.rust-lang.org/) program can read JMRI's files with
  `jmri-records`, without taking in Dispatch-R's records.
  `dispatchrr-jmri-storage` connects that reader to Dispatch-R.
- **Only those two crates and the server program are meant to need an XML
  library.** The server program needs one because it includes the storage module
  for JMRI. The other crates, such as `dispatchrr-core`, `dispatchrr-equipment`,
  and `dispatchrr-equipment-server`, build without one.
- The interface is experimental until a storage module for a second real program
  has been built on it. Until then it can change in any release.

TODO: `dispatchrr-server` still has the code that reads JMRI's records. Move
that code to `dispatchrr-jmri-storage`. The code must then ask the server shell
for the contents of JMRI's files. Only the server shell should open a layout's
files.

TODO: `dispatchrr-server-shell` checks if JMRI is saving a file. Move that check
to `dispatchrr-jmri-storage`.

TODO: have [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) refuse the
two JMRI crates, the XML library, and the properties library in any crate that
the table above does not allow to use them. Otherwise a later change could bring
one back unnoticed.

TODO: run the server's tests with a second storage module as well. The module
reads a made-up program with one level of places and one entry for each
locomotive. If the interface fits only JMRI, those tests fail.

The first version of the interface only reads. Record
[0007](0007-saving-changes-to-a-layout.md) covers saving.
