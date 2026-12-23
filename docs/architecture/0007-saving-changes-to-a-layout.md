# 0007. Saving changes to a layout

**Status:** Accepted

## The decision

1. **One part of Dispatch-R reads and writes the layout's folder:** the storage
   service in the server shell. A storage module only works out what the files
   should hold. The safety rules below are built once, and every home program
   gets them.
2. **A save that stops partway is finished or taken back.** Before Dispatch-R
   replaces a file, every new file is on the disk. Every old file is copied
   before it is replaced.
3. **Dispatch-R looks before each save.** If another program has changed a file
   that Dispatch-R writes, Dispatch-R stops writing and shows a warning.
4. **One Dispatch-R at a time writes to a layout.** A second one opens the
   layout read-only.
5. **Old versions of files are kept for 30 days.** A full copy is made before
   the first save to a folder that already existed.
6. **A person can undo a saved change.** The undo is a new change with the old
   values.
7. **Handing a layout to its home program stops all writing** until a person
   takes the layout back.

The requirements this answers are JMRI-2 to JMRI-5, JMRI-8, INV-48, INV-57,
ARCH-8, ARCH-9, and the folder and backup rules in section 17 of
[REQUIREMENTS.md](../REQUIREMENTS.md). Sections 1 to 8 hold for every home
program, within the frame in [0004](0004-architecture-outline-continued.md),
section 12. Section 9 is only about [JMRI](https://www.jmri.org/).

## 1. What a storage module does

- **The module never opens a file.** The storage service reads each file the
  module asks for and hands over the contents, or answers that the file is
  missing. The module can also ask for the names in a folder. The service then
  has a list of everything that a read rested on, with a fingerprint of each
  file's contents.
- **To save, the service hands the module a change.** The module gives one of
  three answers:
  - **The files.** The answer lists each file to create, replace, or delete, in
    order, with the new contents. The answer also lists the files that the
    module checked and left alone, the facts that the home program has no place
    for, and any effects that a person has to agree to
    ([0006](0006-reading-and-saving-a-layout.md), section 3).
  - **A refusal, with the reason.** For example, a road and number are already
    in use.
  - **A file cannot be read now.** The service waits and asks again. If the file
    stays unreadable, the change is not saved, and the person is told.
- **A person agrees to exactly what is saved.** After the person agrees to the
  effects, the service asks the module again. If the effects are now different,
  the service shows the new ones and asks the person again.
- **The service refuses a path outside the layout's places.** Those places are
  the layout's folder and any other folder that the home program's settings name
  (section 7).
- **The module gives the areas that each file belongs to.** The areas are those
  in 0004, section 12. A file is written only when every area in it can be
  written.

## 2. How a save works

1. The service looks again at everything the answer rests on. A file must have
   the same contents, a missing file must still be missing, and a folder must
   hold the same names. If a file is suddenly missing or incomplete, the service
   waits a moment and looks again, because the other program may be saving it.
   If something has changed, section 3 applies.
2. The service writes a note in the extras. The note lists every file in the
   save, extras included, with the fingerprints of the old and new contents.
3. Each new file is written in full under a temporary name, in the same folder
   as the file it replaces, and flushed to the disk.
4. When every new file is written, the service goes through the save in order.
   It copies the old file as it is at that moment, checks the copy against the
   old fingerprint, and puts the new file in its place with one rename. A file
   to be deleted is copied and checked first too. A file to be created must
   still be missing. If the old file has changed after all, it stays, and
   section 3 applies.
5. The service reads the files back and compares them with the new fingerprints.
6. The copies become backups (section 6), and the note moves to the change log
   (section 5). Only now are the people who asked told that their changes are
   saved.

- Changes that arrive during a save go together in the next save.
- **After a save that stopped partway,** the install that holds the in-use mark
  (section 4) deals with the note before anything else. The fingerprints show
  which files are old and which are new. If every new file is complete, the save
  is finished. If one is incomplete or cannot be put in place, the old files are
  put back from the copies. If a file has contents that are not in the note,
  another program has changed it. Nothing more is finished or put back, and
  section 3 applies. If the save can be neither finished nor put back, the
  person sees which parts were saved.
- **A network share can refuse a rename while another program has the file
  open.** The service repeats step 4 for that file, check included, for a few
  seconds before it gives up.
- **A layout's file is never missing during a save.** The home program could be
  the next to open the layout after a crash or a power cut, and must not find it
  without a list of cars. The price is the instant between the copy and the
  rename in step 4: a save by another program in that instant is lost.

## 3. When another program changes the files

- **The service looks at the files regularly** and again before each save. Only
  the contents count. A file saved again with the same contents has not changed.
- **A changed file that Dispatch-R only reads is loaded again.** If a change was
  worked out from the old contents, the service asks the module again.
- **A changed file that Dispatch-R writes trips the write guard.** Every area
  becomes read-only. Changes that were waiting are not saved, and the people who
  asked are told. The guard goes by files. The check in 0001, section 1 goes by
  things, and still applies when nobody else has touched the files: it refuses a
  late request to move a car that has moved since.
- A storage module can also list signs that the home program has just opened
  files that Dispatch-R writes. Such a sign trips the guard too, because the
  home program may later save an old copy from its memory.
- **A person ends the read-only state** by confirming that the other program is
  closed. In a layout shared by area (0004, section 12), the person instead
  confirms that the other program is not using the areas that Dispatch-R writes.
  Dispatch-R then catches up. A restart does not end the read-only state.
- **Catching up means reading everything again.** The home program's values win.
  Dispatch-R compares them with the values it last read or wrote, matches the
  entries by the rules in [0005](0005-inventory.md), section 8, and enters each
  difference in the history. Dispatch-R also catches up each time it starts.
- **Changes that were undone are listed.** If the home program is back to a
  value from before a change in the log, that change and every later change to
  the same value were undone. The person can apply the newest value again, as an
  ordinary new change.

## 4. One Dispatch-R at a time

- **The extras hold an in-use mark that names the install using the layout.**
  The running program refreshes the mark regularly and looks at it before each
  save.
- **A second install that finds a fresh mark opens the layout read-only** and
  names the install that has it. A mark is fresh if it changes while the second
  install watches. The clocks of the two computers do not matter.
- A person can move the layout to the second install. The first install finds
  the new mark before its next save and becomes read-only.
- Quitting and handing over remove the mark.

## 5. The change log and undo

- **The change log keeps each saved change:** who asked, the request (0001,
  section 1), the old values, the new values, and the save mark (section 8).
  Changes are kept for 30 days, or for as long as a phone's queue may wait if
  that is longer.
- **To undo a change, a person asks for the old values back.** The request goes
  through the permission check like any other. If the thing has changed since,
  the person is shown the conflict. If the home program will act on the undo,
  the person has to agree first.
- **A value that was written to a decoder cannot be undone,** because the file
  and the decoder would then disagree. A person writes the old value to the
  decoder instead (0001, section 1). Emptying the trash cannot be undone either.
- The log is never replayed to rebuild the layout. The files are the record
  (0001, section 2).

## 6. Backups

- **Each file always has a backup of the version before.** The version replaced
  by the first save of each hour is kept too. After a day, one version for each
  day is left. After 30 days, that one is deleted.
- **Before its first save to a folder that already existed, Dispatch-R copies
  the whole folder.** An outside folder (section 7) is copied before the first
  save there. If there is no room for that copy, nothing is saved. The copy
  stays until a person deletes it.
- **Restoring is a save like any other.** The person sees the difference first,
  and the versions being replaced are kept.
- Backups are ordinary files in the extras, so a person can restore them without
  Dispatch-R.
- **These backups are lost with the folder.** For that case, Dispatch-R offers
  the copy of everything (INV-57) as one ZIP file.

## 7. The folder and the extras

The extras are always in the layout's folder, in a subfolder named `dispatch-r`:

| Name | Contents |
|---|---|
| `layout.json` | the layout's ID, the version of the extras' format, the save mark (section 8), and whether the layout is handed over, checked out, or read-only (section 3) |
| `in-use.json` | the in-use mark (section 4) |
| `settings.toml` | the layout's settings |
| `records/` | one file for each type of record, with the values last read from the home program or written to it |
| `history/` and `changes/` | the history and the change log, with one file for each day |
| `saving/` | the note for the save that is under way |
| `waiting/` | held requests |
| `trash/`, `documents/`, and `backups/` | deleted records, documents kept with a record (INV-55), and old versions of files |

- One file for each type keeps loading quick: 18,000 cars and locomotives are a
  few files instead of 18,000. One file for each day means that a save rewrites
  only today's history. Modules add folders of their own, such as one for
  scripts.
- **An older Dispatch-R opens newer extras read-only.** A value it cannot read
  is never dropped.
- **A home program may keep files in folders outside the layout's folder.**
  Several layouts can share such a folder, and a layout from someone else could
  name any folder on the computer. Someone with the permission sees the path and
  agrees that the folder belongs to the layout. Until then, Dispatch-R never
  writes in the folder or copies it, and reads only the files that the storage
  module asks for. If the path changes, Dispatch-R asks again. If Dispatch-R
  cannot find the folder, it asks where the folder is on this computer. Both
  answers are kept with the install.
- **Held requests** (0004, section 12) are the ones that only add something: a
  new item, a bad order, a note, or a photo link. The item shows that the
  request is waiting, and the office lists every one. The sender can cancel a
  request that waits. When the area can be written again, each request goes
  through every check again, in the order they arrived. If one fails, the person
  is shown the reason.
- An observation that cannot be saved waits in the install's data folder (0001,
  section 4) and goes into the history with the next save. Its ID keeps it from
  being added twice.

## 8. Handing over, checking out, and copies

- **Handing over:** Dispatch-R finishes the save under way, records in
  `layout.json` that the layout is handed over, removes the in-use mark, and
  then writes nothing at all, not even in the extras. The layout stays handed
  over after a restart. When a person takes it back, Dispatch-R catches up.
  Quitting Dispatch-R also leaves the folder ready for the home program, and
  starting it again needs no extra step.
- **Checking out** makes a full copy for another computer and gives the
  check-out an ID. The home copy keeps that ID with a fingerprint of every file
  except `layout.json` and `in-use.json`. Files from outside the layout's folder
  are placed inside the copy, which then works by itself. The copy has the ID
  too, so the other computer recognizes it as a check-out.
- **Checking in** compares the home copy with those fingerprints. In a layout
  shared by area, only the files that Dispatch-R may write at home are compared
  and replaced. If nothing has changed, the returned files replace the home copy
  in one save, and the outside files go back to where they came from. If
  something has changed, the person sees the differences and chooses which copy
  to keep. The replaced files are kept for 30 days.
- **Taking a check-out back** cancels its ID and makes the home copy writable.
  If that copy is brought back later, Dispatch-R does not check it in. The copy
  can still be opened as a separate layout.
- **A copy is told apart from the original by its save mark.** Each save puts a
  new random save mark in the extras. The install keeps the newest one and the
  folder's location. If either differs, or if the install has never opened the
  layout, Dispatch-R asks whether the folder is a separate layout or the same
  layout after it was moved or restored. If the location is the same and the
  change log holds the save mark that the install kept, another install has
  saved the same layout, and Dispatch-R does not ask. Until someone answers, the
  layout is read-only and nothing about it is sent to other programs. A separate
  layout gets new IDs throughout, in one save.
- Ending the read-only state, moving a layout to another install, restoring,
  handing over, checking out, checking in, and taking a layout back each need a
  permission. The install's owner has it from the start.

## 9. JMRI

What JMRI's files hold is described in
[jmri-inventory-files](../reference/jmri-inventory-files.md).

- **The areas.** Operations is the `operations/` folder. The roster is
  `roster.xml` and the `roster/` folder. JMRI keeps the layout tables and the
  panels in the same file, so those two areas are read-only together. The
  settings in `profile/` are in no area and follow the rules below.
- **Adding a locomotive** writes its own file before `roster.xml`, so the list
  never names a missing file. Removing one goes the other way round.
- **JMRI's `.bak` files are kept up.** When Dispatch-R replaces a file, the old
  version also becomes the `.bak` file, where JMRI users look for it.
- **The sign that JMRI has opened Operations** is a new folder in
  `operations/autoBackups/`. JMRI makes one each time it starts, if its
  [automatic
  backups](https://www.jmri.org/help/en/package/jmri/jmrit/operations/Operations.shtml)
  are on. TODO: start real JMRI without opening Operations and see whether the
  folder appears. If it does, the folder is no sign in a layout shared by area,
  because JMRI is open there anyway. JMRI's [help
  pages](https://www.jmri.org/help/en/html/setup/Dropbox.shtml) warn that its
  files are not made for two programs to change at once.
- **Which user-files folder.** If a profile keeps its user files outside the
  profile folder, each computer can have a different folder for them. Dispatch-R
  uses the shared setting unless a person picks one of the others. The install
  keeps that choice.
- **A check-out sets the copy's user-files and roster folders** to the ones
  placed inside it. JMRI on the other computer then [leaves the originals
  alone](https://www.jmri.org/help/en/html/doc/Technical/ProfileFileStructure.shtml).
  Checking in brings the original settings back.
- **Connection settings in an existing profile are never changed.** Dispatch-R
  can suggest a connection from them. In a profile that Dispatch-R created, each
  hardware connection that JMRI also supports is added to JMRI's settings, so
  that JMRI finds the layout's hardware. A password is never added.
- **JMRI's passwords** can be in its connection settings. They stay there and
  are part of every full copy. The person sees a warning before a check-out or a
  copy of everything is made. No screen shows the passwords.
- **JMRI's startup list is left as it is.** Dispatch-R reads the list to find
  the panel file in use and to warn about scripts that it will not run.
- **A new layout is a complete JMRI profile.** The files JMRI needs are written
  down in the reference description before the code is written.

## 10. How this is tested

- Tests stop a save after every step, start the program again, and check that
  the layout is either as it was or fully saved.
- The same tests run on a local disk and on a network share.
- Another program is made to change, hold open, empty, and remove a file at each
  step.
- Real JMRI opens a folder that Dispatch-R has saved, saves the folder again,
  and keeps every change. JMRI leaves the extras alone. The test runs for every
  change to the code that writes JMRI's files.
- A layout of the size in ARCH-8 is saved in the speed test.
