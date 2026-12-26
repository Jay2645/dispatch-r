# 0007. Saving changes to a layout

**Status:** Accepted

## The decision

1. **One part of Dispatch-R reads and writes the layout's folder:** the storage
   service in the server shell. A storage module only turns the contents of
   files into records, and changes to those records into new contents. The
   safety rules below are built once, and every home program gets them.
2. **A save that stops partway is finished or taken back.** Before Dispatch-R
   replaces a file, every new file is on the disk. Every old file is copied
   before it is replaced.
3. **A person decides when two programs change the same file.** If another
   program changes a file that Dispatch-R was about to save, Dispatch-R does not
   write any of that program's files until that program has stopped using the
   files and a person confirms which version is accurate. If a save has moved
   one of those files aside, Dispatch-R puts the file back under its own name
   before it stops writing (section 2).
4. **One Dispatch-R at a time writes to a layout.** A second one opens the
   layout read-only.
5. **Old versions of files are kept for 30 days.** A full copy is made before
   the first save to a folder that already existed.
6. **A person can undo a saved change.** The undo is a new change with the old
   values.
7. **Handing a layout to its home program stops all writing** in the layout's
   folder until a person takes the layout back.
8. **If the home program's files cannot take a change now, Dispatch-R saves the
   change in files that only Dispatch-R uses.** When the home program's files
   can take the change, Dispatch-R writes it there (section 7).

The requirements this answers are JMRI-2 to JMRI-5, JMRI-8, INV-48, INV-57,
ARCH-8, ARCH-9, and the folder and backup rules in section 17 of
[REQUIREMENTS.md](../REQUIREMENTS.md). Sections 1 to 8 hold for every home
program, within the frame in [0004](0004-architecture-outline-continued.md),
section 12. Section 9 is only about [JMRI](https://www.jmri.org/).

## 1. What a storage module does

- **The module never opens a file.** The storage service reads each file the
  module asks for and hands over the contents, or answers that the file is
  missing. The module can also ask for the names in a folder. The service then
  has a list of every file and folder that the module used, with a fingerprint
  of each file's contents.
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
    stays unreadable, the change waits (section 7).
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

1. The service checks every file and folder that the module used for its answer.
   A file must have the same contents, a missing file must still be missing, and
   a folder must hold the same names. The service ignores its own temporary
   files when it compares the names. If a file is suddenly missing or
   incomplete, the other program may be saving it. The service then keeps
   checking the file for a few seconds. If something has changed, section 3
   applies.
2. The service writes a note in the extras. The note has the changes in the
   save. The note also lists every file in the save, extras included, with the
   fingerprints of the old and new contents.
3. Each new file is written in full under a temporary name, in the same folder
   as the file it replaces, and flushed to the disk.
4. When every new file is written, the service goes through the save in order.
   It copies the old file as it is at that moment, and checks the copy against
   the old fingerprint. If the copy does not match the old fingerprint, another
   program has just changed the file. The service then leaves that file in
   place, and section 3 applies. If the copy matches, the new file takes the old
   file's name, and the old file stays in the same folder under a temporary
   name. If the operating system can swap the two files in one step, the service
   swaps them. If the operating system cannot, the service takes two steps. It
   gives the old file a temporary name. Then it gives the new file the name that
   is now free. To remove a file, the service gives that file a temporary name.
   A file to be created must still be missing.
5. The service reads the files back and compares them with the new fingerprints.
   A step that gives a new file its name can leave the file with its temporary
   name too. The service first removes the temporary name. A network share can
   refuse a read for a moment after a file gets its name. If a read fails, the
   service tries the read again for a few seconds.
6. The copies become backups (section 6), and the note moves to the change log
   (section 5). People get the message that their changes are saved only after
   this step.

- Changes that arrive during a save go together in the next save.
- **After a save that stopped partway,** the install that holds the in-use mark
  (section 4) deals with the note before anything else. First, the install puts
  back each file that the save left missing. The fingerprints then show which
  files are old and which are new. If every new file is complete, the save is
  finished. If one is incomplete or cannot be put in place, the old files are
  put back from the copies. If a file has contents that are not in the note,
  another program has changed it. The write guard then trips (section 3), and
  the service ends the save as described below. If the save can be neither
  finished nor put back, the person sees which parts were saved. The note stays,
  and the service tries again regularly. Until the save has ended, new changes
  wait in the install's data folder. If the old files are put back, the layout
  becomes read-only (0004, section 12). Steps 3 to 5 below then turn the changes
  in that save into waiting changes.
- **If another program changed a file of an unfinished save, Dispatch-R ends
  that save by itself.** Nobody has to clear the note. The service uses these
  steps while Dispatch-R is running and after a restart:
  1. The service leaves the home program's files as they are. Some of them may
     already have the new contents. The rules below for a missing file and for an
     old file still apply.
  2. If this save has already written its entry in the change log, the extras
     stay as they are. Otherwise the service puts the extras back as they were
     before the save. It restores each changed file from its copy, and removes
     each file that the save created. A change that was waiting before the save
     then waits again. If a file in the extras has contents that are not in the
     note, someone has changed the file by hand. That file stays, and the person
     sees its name.
  3. The service gives the note a new name. If something interrupted the service
     before this step was done, the service starts again at step 1.
  4. The service makes a save that changes only the extras. The save records
     that the home program's files are read-only until a person ends that state
     (section 3). The changes in the renamed note become waiting changes
     (section 7), with the IDs of their requests. If the change log already has
     a change, the save leaves that change out. A request to issue or release a
     track warrant never waits. If the change log does not have such a request,
     Dispatch-R refuses the request (0001, section 1). If the service stops
     before this save is done, the service makes the save first after a restart.
  5. When a later save starts, the service goes through the files that still
     have a temporary name. If the name marks a file as old, the rules below for
     old files apply. If the name marks a file as new, the service compares the
     contents with the note:
     - The service deletes a file that has the new contents.
     - If a file has the old contents, a swap left an old file there. The rules
       for old files apply.
     - If a file has any other contents, the file stays, and the person sees its
       name. Dispatch-R may have stopped in the middle of writing that file, or
       another program may have written to it.

     At the end, the service deletes the renamed note. The copies stay as
     backups.
- **To replace a file, the service swaps the new file with the old file. If the
  service cannot swap the two files, the service moves the old file aside and
  then gives the new file the old file's name.** The rule covers every file that
  Dispatch-R writes in a layout's folder. A file written outside a save follows
  the rule too. A network share can refuse to rename a new file onto an old file
  while another program has the old file open. If the share refuses, the
  computer that asked for the rename can end up deleting the old file. For that
  reason, Dispatch-R never renames a new file onto an old file. Because an
  ordinary rename replaces any file that already has the new name, the service
  gives a file a new name by a step that the operating system carries out only
  if the new name is free. On a network share, the file server has to make that
  check, because the asking computer may not know of a file that another
  computer has just saved. If the folder allows no such step, the service first
  checks that the new name is free, and only then uses an ordinary rename. If
  another program saves a file under the new name between the check and the
  rename, that program's file is lost. A network share can report an error for a
  step that it has carried out. After an error, the service reads the files to
  see what happened. Then the service decides what to do next. If the share
  refuses a step, the service keeps trying for a few seconds. Then the service
  gives up.
- **If the service can swap the new file with the old file, a layout's file is
  never missing during a save.** Under Linux, the service tries the swap first
  for every file. A network share can refuse the swap. On Windows, the service
  has no swap. If the service cannot swap the two files, it first moves the old
  file out of the way. Then the service moves the new file into the old file's
  place. The file is missing for the moment between the two moves. A program
  that has the old file open keeps reading the old contents to the end. If the
  home program opens the layout during that moment, the home program does not
  find the file. A computer may look for the file during that moment. If so,
  that computer may take about a second longer to find the file. If Dispatch-R
  cannot find a file that should be there, Dispatch-R keeps looking for a few
  seconds before it treats the file as missing. If the server or the connection
  to the share stops between the two moves, the file stays missing until the
  service can reach the folder again.
  TODO: compare the two moves with the step that Windows has for replacing a
  file (`ReplaceFileW`). That step may keep a file from being missing on a local
  disk under Windows.
- **After a file is created, renamed, or removed, the service flushes its folder
  too.** If the disk is in the computer that runs the service, the change then
  survives a power cut. Microsoft does not document whether this is also true
  for a folder on Windows. If a flush fails, the service tries again for a few
  seconds. If the service has changed a file of the layout and still cannot
  flush the folder, the save stops. The save's note stays. A recovery flushes
  the folders again before it removes the note. If a new file is not in place
  yet, the recovery first writes and flushes its contents again. Some network
  shares have no way to flush a folder. A share can also report that the folder
  is flushed although the file server has not written it to its disk. The
  service saves in each of these cases, and it flushes the contents of each
  file. If the power fails shortly after a save in such a case, a created or
  removed file can be back in its earlier state, and a renamed file can have its
  old name again. If the note and the files in the note are still there, the
  recovery repairs the save. The recovery cannot repair these cases:
  - The save was finished, and people got the message that their changes are
    saved. Some files can then have their old contents again. If the change log
    has its old contents too, nobody can see that a change was lost.
  - The save was not finished, and its note is lost. Some files can then have the
    new contents while others have the old contents.
  - A backup is lost. If the server also lost the new file and kept the removal
    of the old file, the folder has no copy of that file.
- **Each time an install starts on a layout or gets a lost connection back, the
  install first puts back each file that an interrupted write left missing.** An
  install does this only if no other install holds the in-use mark (section 4),
  and before it reads `layout.json` or writes anything else. If the install
  cannot find the mark, the install keeps looking for a few seconds. If the mark
  does not appear, the install treats the layout as free. An interrupted write
  leaves the old file under a temporary name. If the missing file is in the
  extras and only one old file is left, the install gives the old file the name
  of the missing file. The install does this even if no new file is beside the
  old file. If several old files are left, the install looks beside each one for
  a new file from the same write. If exactly one old file has such a new file,
  the install gives that old file the name. Otherwise the install moves none of
  them. The install reports the missing file. The report lists each old or new
  temporary name of that file. The install never puts back a file that is marked
  as removed. If the note of an unfinished save lists a file, the install leaves
  that file to the recovery from the note. If the missing file belongs to the
  home program, the install gives the old file its name back only if the note of
  an unfinished save lists the file. If the file has more than one old file, the
  fingerprints in the note show which one belongs under the name. With no such
  note, a finished save removed the file, or another program did.
- **The service keeps each old file of the home program in the folder until the
  next save.** Another program can save a file after the service has copied it
  and before the service swaps or renames it. Another program can also write to
  a file during the save. In both cases, that program's work is in the old file.
  A file of the home program that a save removed is kept as an old file too.
  Only Dispatch-R writes the extras, so the service deletes an old file in the
  extras right after the new file is in place. A temporary name is the name of
  the file with an ending that is new for each write. The ending also marks the
  file as old, new, or removed. If a save removes a file of the extras, that
  file gets the mark for a removed file. The ending comes last in the name. A
  home program can take a file for one of its own files by the end of the file's
  name. See section 9 for JMRI's rule. Before a handover or a check-out (section
  8), and before Dispatch-R quits, the service checks the old files once more
  and deletes them.
- **Before a save removes a file of the extras, the service deletes the old
  files that earlier writes of that file left.** If one of those old files
  stayed, Dispatch-R would bring the removed file back the next time it starts.
  The service looks for these old files for a few seconds, because a network
  share can list a file late. If the share lists an old file only after those
  seconds, that file stays. A later start can then bring the removed file back.
  The service deletes these old files before it moves the first file of the
  save. If the service cannot delete one of them, the save stops before it moves
  any file. The error names that old file. Before a recovery finishes removing a
  file, the service also deletes that file's old files. The service does not
  check what these old files hold, because only Dispatch-R writes the extras. In
  a recovery, the file that the save removes may already be gone. The service
  then deletes the old files only if the save's copy of the removed file is
  complete. If a save replaces or creates a file, old files from earlier writes
  stay.
- **The service checks each old file against the old fingerprint twice.** The
  first check comes right after the new file is in place. The second check comes
  just before the service deletes the old file. The service deletes an old file
  only after a check that could read it. The old files that are deleted before a
  removal are the one exception. If a check finds that the old file does not
  match the old fingerprint, another program changed the file after the service
  copied it. Before section 3 applies, the service gives that program's file its
  name back. If the save is already finished, the service first writes a note,
  as for a save. If no file has the original name, the changed old file gets the
  name. If the new file that the service wrote still has the original name, the
  changed old file gets the name, and the new file becomes the old file of that
  name. If any other file has the original name, the service leaves every file
  as it is. If another program writes to the old file after the second check,
  that write is lost. A write from another computer can also reach the file
  server tens of seconds late. If the second check comes before such a write
  arrives, that write is lost too. TODO: decide whether the service waits a
  while before the second check. A late write would then have time to arrive.

## 3. When another program changes the files

- **The service looks at the files regularly** and again before each save. The
  service compares only the contents, so a file saved again with the same
  contents has not changed.
- **A changed file that Dispatch-R only reads is loaded again.** If the module
  used the old contents to prepare a change, the service asks the module again.
- **A changed file that Dispatch-R writes trips the write guard.** Every area
  becomes read-only. The changes in the save that was under way wait (section
  7). New changes wait too. The write guard compares files. The check in 0001,
  section 1 compares the thing being changed, such as a car, and refuses a late
  request to move a car that has moved since. That check still applies when
  every file is unchanged.
- A storage module can also list signs that the home program has just opened
  files that Dispatch-R writes. Such a sign trips the guard too, because the
  home program may later save an old copy from its memory.
- **To end the read-only state, a person first confirms that the other program
  is closed.** In a layout shared by area (0004, section 12), the person instead
  confirms that the other program is not using the areas that Dispatch-R writes.
  Dispatch-R then catches up. Restarting Dispatch-R keeps the read-only state
  and the changes that wait.
- **Catching up means reading everything again.** Dispatch-R takes the home
  program's values, compares them with the values it last read or wrote, matches
  the entries by the rules in [0005](0005-inventory.md), section 8, and enters
  each difference in the history. Dispatch-R also catches up each time it
  starts.
- **After the write guard trips, a person confirms which version is accurate.**
  When Dispatch-R has caught up, it lists each value for which the home program
  and Dispatch-R have different versions. The person picks one version for each
  value, or accepts every value from the home program with one button. The
  layout stays read-only until every value in the list has been settled. A
  version picked from Dispatch-R is saved as an ordinary new change.
- **A value has two versions in any of three cases.** In the first, the home
  program has changed a value that a waiting change also changes. In the second,
  the home program has changed a value that Dispatch-R saved after it last
  caught up. In the third, the home program has gone back to a value from before
  a change in the log, so that change and every later change to the same value
  were undone. Dispatch-R offers the newest of its own values. If the home
  program now has the same value as the waiting change, there is only one
  version. The value no longer waits, and Dispatch-R does not list the value. If
  the home program already has an item that a waiting change adds, the item
  keeps the ID that the change gave it.
- **When Dispatch-R catches up at an ordinary start, or when a person takes the
  layout back,** it uses the home program's values and stays writable. Changes
  that were undone are listed, and the person can apply them again. Dispatch-R
  then goes through the waiting changes (section 7).

## 4. One Dispatch-R at a time

- **The extras hold an in-use mark that names the install using the layout.**
  The running program refreshes the mark regularly and looks at it before each
  save.
- **A second install that finds a fresh mark opens the layout read-only** and
  names the install that has it. A mark is fresh if it changes while the second
  install watches. The clocks of the two computers do not matter. If a second
  install finds no mark or cannot read the mark, that install keeps looking for
  a few seconds before it treats the layout as free. The first install may be
  writing the mark at that moment. If a computer looks for the mark at that
  moment, that computer may not see the mark for a second or two.
- A person can move the layout to the second install. The first install finds
  the new mark before its next save and becomes read-only.
- Quitting and handing over remove the mark.

## 5. The change log and undo

- **The change log keeps each saved change:** who asked, the request (0001,
  section 1), the old values, the new values, and the save mark (section 8).
  Dispatch-R keeps each change in the log for at least 30 days. A phone can send
  a request that is 30 days old (0001, section 1).
- **To undo a change, a person asks for the old values back.** The request goes
  through the permission check like any other. If someone has since
  changed a value that the undo depends on, the person who asked for the undo is
  shown the conflict ([0012](0012-the-public-interface.md), section 3). If the
  home program will act on the undo, the person has to agree to that effect
  first.
- **A value that was written to a decoder cannot be undone,** because the file
  and the decoder would then disagree. A person writes the old value to the
  decoder instead (0001, section 1). Emptying the trash cannot be undone either.
- The log is never replayed to rebuild the layout. The files are the record
  (0001, section 2).

## 6. Backups

- **Each file always has a backup of the version before.** The version replaced
  by the first save of each hour is kept too. When these hourly versions are
  more than a day old, Dispatch-R keeps only one for each day, and deletes that
  one after 30 days.
- **Before its first save to a folder that already existed, Dispatch-R copies
  the whole folder.** An outside folder (section 7) is copied before the first
  save there. If there is no room for that copy, Dispatch-R writes nothing in
  the folder. The copy stays until a person deletes it.
- **Restoring is a save like any other.** The person sees the difference first,
  and the versions being replaced are kept.
- Backups are ordinary files in the extras, so a person can restore them without
  Dispatch-R.
- **If the folder is lost, the backups in it are lost too.** Dispatch-R offers
  the copy of everything (INV-57) as one ZIP file, so that a person can keep a
  copy somewhere else.

## 7. The folder and the extras

The extras are always in the layout's folder, in a subfolder named `dispatch-r`:

| Name | Contents |
|---|---|
| `layout.json` | the layout's ID, the version of the extras' format, the save mark (section 8), and whether the layout is handed over, checked out, or read-only (section 3) |
| `in-use.json` | the in-use mark (section 4) |
| `settings.toml` | the layout's settings |
| `records/` | one file for each type of record, such as cars or people, with the values last read from the home program or written to it, and the facts that only Dispatch-R keeps |
| `history/` and `changes/` | the history and the change log, with one file for each day |
| `saving/` | the note for the save that is under way, and the renamed note of a save that ended early (section 2) |
| `waiting/` | the changes that wait for the home program's files |
| `trash/`, `documents/`, and `backups/` | deleted records, documents kept with a record (INV-55), and old versions of files |

- With one file for each type of record, 18,000 cars and locomotives load
  quickly from a few files. With one history file for each day, a save rewrites
  only today's file. A new day starts at midnight UTC. Modules add folders of
  their own, such as one for scripts.
- **An older Dispatch-R opens newer extras read-only.** A value it cannot read
  is never dropped.
- **A home program may keep files in folders outside the layout's folder.**
  Several layouts can share such a folder, and a layout from someone else could
  name any folder on the computer. Someone with the permission sees the path and
  agrees that the folder belongs to the layout. Until then, Dispatch-R never
  writes in the folder or copies it, and reads only the files that the storage
  module asks for. If the path changes, Dispatch-R asks again. If Dispatch-R
  cannot find the folder, it asks where the folder is on this computer. Both
  answers are kept with the install. Dispatch-R does not read a folder on another
  computer before someone approves it
  ([0006](0006-reading-and-saving-a-layout.md), section 2).
- An observation that cannot be saved waits in the install's data folder (0001,
  section 4) and goes into the history with the next save. Its ID keeps it from
  being added twice.

### Changes that wait

- **A change waits if the home program's files cannot take it now.** For
  example, another program owns the roster, the layout is handed over, the write
  guard has tripped, or the folder's drive is not connected. The change is
  saved, and every screen shows the new value. The office lists every waiting
  change.
- **Only the areas that cannot be written wait** (0004, section 12). For
  example, a new locomotive belongs in JMRI's Operations and in its roster. If
  only Operations can be written, Dispatch-R writes the locomotive there, and
  the roster entry waits. All files of one area are written together.
- **Waiting changes are kept in `waiting/`.** Dispatch-R also writes there after
  the write guard has tripped, because only Dispatch-R uses the extras. If
  Dispatch-R cannot write in the layout's folder, Dispatch-R keeps the change in
  the install's data folder (0001, section 4). While the layout is handed over
  or checked out, Dispatch-R keeps the change in the install's data folder too.
  If the server's disk fails before the change is written to the layout's
  folder, the change is lost.
- **The changes in `waiting/` belong to the layout's folder.** A check-out takes
  them along, and they come back when the layout is checked in. A change in the
  install's data folder stays with the install. When that install can write in
  the folder again, it writes the change. If another install has the layout by
  then, the office of the first install still lists the change, and nobody can
  write it from there. A person can then make the change again in the other
  install.
- **When the home program's files can be written again, Dispatch-R writes the
  waiting changes,** oldest first. Dispatch-R checks the permission for a change
  once, when it accepts the change. If the person who made the change loses the
  permission while the change waits, Dispatch-R still writes the change. The
  rule is the same for a program whose token was revoked or has run out. Before
  Dispatch-R writes a change, Dispatch-R runs all its other checks on the change
  again. If a change fails one of those checks, the change keeps waiting.
  Dispatch-R then shows the reason to the person who made it. If the home
  program would now act on the change in a new way, a person has to agree first
  (section 1).
- **If the home program has changed the same value in the meantime,** the person
  picks one of the two versions. Until then, the item shows both versions, and
  the change waits. If the write guard has not tripped (section 3), every other
  change is saved as usual.
- **Anyone with the permission for a change can cancel it while it waits.** If
  no other change to the same value waits, the item then has the home program's
  value again. If other changes to that value wait, they keep waiting, and the
  item has the value from the newest one. If the canceled change added an item
  that the home program does not have yet, the item goes to the trash. If the
  home program already has a part of the item, the item stays. For example, a
  new locomotive stays if it is already in JMRI's operations files and only its
  roster entry waits. If the canceled change deleted an item, the item comes
  back from the trash.
- **If a person deletes an item, the item's other waiting changes end.** The
  trash keeps the item with the values that the screen showed. If the item comes
  back from the trash, each of its values that the home program does not have
  waits again.
- **A person can cancel a change or pick a version while the layout's folder
  cannot be written.** Dispatch-R keeps that decision in the install's data
  folder. When the folder can be written again, Dispatch-R carries out the
  decision before it writes any waiting change.
- **The install keeps a copy of the layout's records in its data folder.**
  Dispatch-R updates the copy each time it reads or saves the layout. If
  Dispatch-R starts while the layout's folder cannot be reached, Dispatch-R
  shows the copy and its age. A person can still make changes, and those changes
  wait. The copy also holds the changes from `waiting/`. A person can cancel
  those changes too.
- **A planned move in the home program is not a reason to wait.** Suppose that a
  car is on one of JMRI's trains. The screen shows what the train will do. If
  JMRI's files can be written, Dispatch-R writes the change when the person
  agrees ([0005](0005-inventory.md), section 2). If JMRI's files cannot be
  written, the change waits like any other change. The person then agrees before
  Dispatch-R writes the change.
- **In these cases, Dispatch-R refuses changes to the layout:**
  - Nobody has set the folder up in Dispatch-R yet.
  - Another install has the layout (section 4).
  - A newer Dispatch-R wrote the extras.
  - Nobody has answered yet whether the folder is a copy (section 8).

## 8. Handing over, checking out, and copies

- **Handing over:** Dispatch-R finishes the save under way. It writes each
  waiting change that the home program's files can take, and shows the changes
  that still wait. Then it deletes the old files that it kept (section 2),
  records in `layout.json` that the layout is handed over, and removes the
  in-use mark. After that, Dispatch-R writes nothing at all in the layout's
  folder, not even in the extras. The layout stays handed over after a restart.
  When a person takes it back, Dispatch-R catches up. Quitting Dispatch-R also
  leaves the folder ready for the home program, and starting it again needs no
  extra step.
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
  to keep. The replaced files are kept for 30 days. If Dispatch-R may not write
  the roster at home, the person also sees the changes that someone made to the
  roster on the other computer. Dispatch-R keeps the returned roster files until
  a person deletes them.
- **Taking a check-out back** cancels its ID and makes the home copy writable.
  If that copy is brought back later, Dispatch-R does not check it in. The copy
  can still be opened as a separate layout.
- **A copy is told apart from the original by its save mark.** Each save puts a
  new random save mark in the extras. The install keeps the newest one and the
  folder's location. If either differs, or if the install has never opened the
  layout, Dispatch-R asks whether the folder is a separate layout or the same
  layout after it was moved or restored. If the location is the same and the
  change log holds the save mark that the install kept, another install has
  saved the same layout, and Dispatch-R does not ask. Until someone answers that
  question, the layout is read-only and nothing about it is sent to other
  programs. A separate layout gets new IDs throughout, in one save.
- Ending the read-only state, moving a layout to another install, restoring,
  handing over, checking out, checking in, and taking a layout back each need a
  permission. The first sign-in has it from the start, as it has every
  permission.

## 9. JMRI

What JMRI's files hold is described in
[jmri-inventory-files](../reference/jmri-inventory-files.md).

- **The areas.** Operations is the `operations/` folder. The roster is
  `roster.xml` and the `roster/` folder. JMRI keeps the layout tables and the
  panels in the same file, so those two areas are read-only together. The
  settings in `profile/` are in no area and follow the rules below.
- **Adding a locomotive** writes its own file before `roster.xml`, so the list
  never names a missing file. To remove a locomotive, Dispatch-R saves
  `roster.xml` first and then deletes the file for that locomotive.
- **A temporary name never ends in `.xml`.** The ending of a temporary name
  comes last (section 2). If JMRI rebuilds the roster's index, JMRI can take a
  file in `roster/` whose name ends in `.xml` for a roster entry.
- **JMRI's `.bak` files are kept up.** When Dispatch-R replaces a file, the old
  version also becomes the `.bak` file, where JMRI users look for it.
- **The sign that JMRI has opened Operations** is a new folder in
  `operations/autoBackups/`. JMRI makes one when someone opens Operations,
  before it saves any file there, if its [automatic
  backups](https://www.jmri.org/help/en/package/jmri/jmrit/operations/Operations.shtml)
  are on. Starting JMRI without opening Operations makes no folder (see the
  reference description).
- **JMRI can hold the cars in memory without that sign.** For example, a program
  can ask JMRI's web server for the cars, or automatic backups can be off. If
  JMRI then saves an old copy, the changed file trips the write guard. A person
  confirms which version is accurate (section 3), and the values that JMRI
  replaced are still in the change log. JMRI's [help
  pages](https://www.jmri.org/help/en/html/setup/Dropbox.shtml) warn that its
  files are not made for two programs to change at once.
- **A profile can keep its user files outside the profile folder.** Each
  computer can then have a different folder for them. Dispatch-R uses the shared
  setting unless a person picks one of the others. The install keeps that
  choice.
- **A checked-out copy has its own user-files and roster folders.** The
  check-out places both folders inside the copy, and changes the copy's settings
  to use them. JMRI on the other computer then [leaves the originals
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
  step. A test then changes a car without a restart. The new change waits, and
  the other program's file still has that program's contents.
- The same tests stop Dispatch-R after each step that ends an unfinished save.
  After a restart, each change in the note is carried out at most once. Each
  value in those changes is in the home program's files, waits, or is in the
  list of values with two versions. The tests also cover a save that writes
  waiting changes, and a save of a new locomotive whose roster entry waits.
- A test stops a save that releases a track warrant before the save writes its
  entry in the change log. After a restart, the warrant is still in force, and
  nothing about the warrant waits.
- A test stops a save in the middle of writing a new roster file, starts
  Dispatch-R again, and makes another save. The folder has no roster file with
  partial contents under its real name.
- A test starts Dispatch-R while the layout's folder cannot be reached, and
  changes a car. When the folder is back, the test checks that the change was
  written to the home program's files exactly once.
- A test changes a car while the layout's folder cannot be written. Then the
  person who made the change loses the permission and tries to cancel the
  change. Dispatch-R refuses to cancel it. When the folder is back, the home
  program's files have the change. The same test runs with a program whose token
  is revoked. In one more run, a person who has the permission cancels the
  change, and it never reaches the home program's files.
- Real JMRI opens a folder that Dispatch-R has saved, saves the folder again,
  and keeps every change. JMRI leaves the extras alone. The test runs for every
  change to the code that writes JMRI's files.
- A layout of the size in ARCH-8 is saved in the speed test.
