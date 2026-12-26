# 0007. Saving changes to a layout

**Status:** Accepted

## The decision

1. **One part of Dispatch-R reads and writes the layout's folder:** the storage
   service in the server shell. A storage module only turns the contents of
   files into records, and changes to those records into new contents. The
   safety rules below are built once, and every home program gets them.
2. **Dispatch-R saves each change in its own database first.** The database is a
   file in the data folder of Dispatch-R. Dispatch-R then puts a copy of the
   database in the layout's folder and saves the home program's files. If
   Dispatch-R stops partway, it finishes that work at the next start. Every old
   file is copied before it is replaced.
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
   change in its database.** When the home program's files can take the change,
   Dispatch-R writes it there (section 7).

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

Dispatch-R keeps a database for each layout in its data folder. The database is
an [SQLite](https://sqlite.org/) file. It holds the facts that the home program
has no place for. Section 7 lists its contents.

1. The service saves the change in the database in one transaction. The
   transaction saves the new values, the history, the entry in the change log
   with the ID of the request, and a new save mark (section 8). If the home
   program's files need the change, the same transaction notes that those files
   do not have the change yet. The database saves a transaction whole or not at
   all, even if the power fails. People get the message that their changes are
   saved after this step.
2. If the home program's files can be written, the service gives those changes
   to the storage module and gets the new files back. The service checks every
   file and folder that the module used for its answer. A file must have the
   same contents, a missing file must still be missing, and a folder must hold
   the same names. The service ignores its own temporary files when it compares
   the names. If a file is suddenly missing or incomplete, the other program may
   be saving it. The service then keeps checking the file for a few seconds. If
   something has changed, section 3 applies.
3. The service saves a file list in the database. The list has the save mark of
   the newest change in the save. For each file, the list has a fingerprint of
   the old contents. The list also has the new contents in full.
4. The service writes a copy of the database into the layout's folder (section
   7). If someone moves the folder to another computer before the save is done,
   Dispatch-R finds the list in the copy there and finishes the save.
5. The service goes through the list in order, and does these steps for each
   file:
   1. It compares the file with the fingerprint of the old contents.
   2. It copies the old contents to the backup folder of this save (section 6).
   3. It writes the new contents under a temporary name in the same folder, and
      flushes them to the disk.
   4. It compares the file with the fingerprint again, right before the
      replacement.
   5. It puts the new file in the old file's place, in the way described below.
   6. It reads the file back and compares it with the new contents.
6. When every file is in place, one transaction ends the save. The transaction
   removes the list and notes that the home program's files have the changes. A
   file server can still lose the save. For that case, the service first puts
   the new files and the old fingerprints in its data folder (see below). The
   service then writes a new copy of the database.

- Changes that arrive while a file list is under way wait for the next list.
  They go into that list together.
- **After a save that stopped partway,** the install that holds the in-use mark
  (section 4) goes through the file list again before it starts another save. A
  file that already has the new contents is skipped. A file that still has the
  old contents is replaced. A save can stop after the old file was moved aside.
  The file is then missing, and its old version is still there under a temporary
  name. In that case, the service puts the new file where the missing file
  belongs. If a file has other contents, or is missing with no old version
  beside it, another program has changed it. The next point applies to that
  file.
- **If another program changed a file in the list, Dispatch-R ends that save.**
  The service leaves the home program's files as they are. Some of them may
  already have the new contents. One transaction removes the list, records that
  the home program's files are read-only (section 3), and leaves the changes
  waiting. A value that the home program's files already have no longer waits.
- **Dispatch-R saves each file as raw bytes.** It can then also replace a file
  that is not in UTF-8.
- **To replace a file, the service swaps the new file with the old file. If the
  service cannot swap the two files, the service moves the old file aside and
  then gives the new file the old file's name.** A network share can refuse to
  rename a new file onto an old file while another program has the old file
  open. If the share refuses, the computer that asked for the rename can end up
  deleting the old file. For that reason, Dispatch-R never renames a new file
  onto an old file. Because an ordinary rename replaces any file that already
  has the new name, the service gives a file a new name by a step that the
  operating system carries out only if the new name is free. If the folder
  allows no such step, the service first checks that the new name is free, and
  only then uses an ordinary rename. If another program saves a file under the
  new name between the check and the rename, that program's file is lost.
- **The service checks the old file once more after the swap or the move.** If
  the old file no longer matches the old fingerprint, another program saved it
  in the last moment. The service gives that program's file its name back, and
  ends the save. To remove a file, the service moves the file aside and compares
  it with the old fingerprint. A file to be created must still be missing.
- **The service keeps each old file under its temporary name until the next
  save.** Another program can still have the old file open and write to it. A
  write from another computer can also reach the file server tens of seconds
  late. Before the next save, before a hand-over or a check-out, and before
  Dispatch-R quits, the service checks the old files again. If an old file still
  matches the old fingerprint, the service deletes it, because the backup folder
  has a copy. If it does not match, another program changed the file. The
  service then moves its own new file to the backups and gives the other
  program's file its name back. After that, section 3 applies. If the file under
  the real name is not the file that the service wrote, the service leaves both
  files as they are, and the person sees their names. If another program writes
  to the old file after that check, that write is lost.
- **If the service can swap the two files, a layout's file is never missing
  during a save.** Under Linux, the service tries the swap first for every file.
  A network share can refuse the swap. On Windows, the service has no swap.
  Without a swap, the file is missing for the moment between the two moves. If
  the home program opens the layout during that moment, the home program does
  not find the file. If the server or the connection to the share stops between
  the two moves, the file stays missing until the service can reach the folder
  again. TODO: compare the two moves with the step that Windows has for
  replacing a file (`ReplaceFileW`). That step may keep a file from being
  missing on a local disk under Windows.
- **A temporary name is the name of the file with an ending that is new for each
  write.** The ending also marks the file as old or new. The ending comes last
  in the name. A home program can take a file for one of its own files by the
  end of the file's name. See section 9 for JMRI's rule.
- **The service deletes a new file that was left under a temporary name only if
  its contents match the list.** Any other new file stays, and the person sees
  its name. Dispatch-R may have stopped in the middle of writing that file, or
  another program may have written to it.
- **The service tries a step again only if the error can pass by itself.** For
  example, another program has the file open, or the connection to the share was
  lost. The service tries for a few seconds. Then the save stops, and the
  service goes through the list again later. If the disk is full or a permission
  is missing, the person sees the reason at once, and the changes wait. A
  network share can report an error for a step that it has carried out. After an
  error, the service reads the files to see what happened before it decides what
  to do next. If Dispatch-R cannot find a file that should be there, Dispatch-R
  keeps looking for a few seconds before it treats the file as missing.
- **After a file is created, renamed, or removed, the service flushes its folder
  too.** Some network shares have no way to flush a folder. A share can also
  report that the folder is flushed although the file server has not written it
  to its disk. In each of these cases, the service still saves the files. It
  flushes the contents of each file too.
- **If a file server loses a save, Dispatch-R saves the change again.** A file
  server that loses its power shortly after a save can bring back the old
  contents of a file. Dispatch-R keeps what it needs for that case in its data
  folder, and never in the layout's folder. For each file saved in the last 10
  minutes before Dispatch-R lost touch with the folder, it keeps the newest
  contents. It also keeps the fingerprint of each version that those saves
  replaced. When Dispatch-R starts or gets a lost connection back, it compares
  the files with those fingerprints. If a file is exactly as it was before one
  of those saves, Dispatch-R puts the newest contents there again. If the file
  has any other contents, section 3 applies. Ten minutes is a guess. Nobody has
  measured how long file servers take to write a save to their disks. The limit
  is there because a person can put back an old file on purpose.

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
  Every change stays in the log, because Dispatch-R needs the changes to join
  two databases (section 8).
- **To undo a change, a person asks for the old values back.** The request goes
  through the permission check like any other. If someone has since
  changed a value that the undo depends on, the person who asked for the undo is
  shown the conflict ([0012](0012-the-public-interface.md), section 3). If the
  home program will act on the undo, the person has to agree to that effect
  first.
- **A value that was written to a decoder cannot be undone,** because the file
  and the decoder would then disagree. A person writes the old value to the
  decoder instead (0001, section 1). Emptying the trash cannot be undone either.
- The log is never replayed to rebuild the layout. The database holds today's
  values.

## 6. Backups

- **Each save puts the old files in a new backup folder of its own.** The name
  of the folder has the time and the ID of the save. Each file in it keeps its
  path from the layout's folder. Dispatch-R never writes over a backup.
- **Each file always has a backup of the version before.** The version replaced
  by the first save of each hour is kept too. When these hourly versions are
  more than a day old, Dispatch-R keeps only one for each day, and deletes that
  one after 30 days.
- **The database has backups too.** When Dispatch-R replaces the copy of the
  database in the folder, the old copy becomes a backup. The rule above for old
  versions covers it too. Before a new version of Dispatch-R changes the format
  of the database, it makes a backup of the database.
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

## 7. The database, the folder, and the extras

| Place | Contents |
|---|---|
| `layouts/<layout ID>/layout.sqlite3` in the install's data folder | the database that Dispatch-R works with |
| `layouts/<layout ID>/files/` in the install's data folder | a second copy of the documents and of the files that modules keep |
| `layouts/<layout ID>/recent/` in the install's data folder | the files saved in the last 10 minutes (section 2) |
| `dispatch-r/layout-<number>.sqlite3` in the layout's folder | the copy of the database |
| `dispatch-r/in-use.json` | the in-use mark (section 4) |
| `dispatch-r/backups/` | the full copy from before the first save, and old versions of files (section 6) |
| `dispatch-r/documents/` | documents kept with a record (INV-55) |
| other folders in `dispatch-r/` | files that a module keeps, such as scripts |

- **The database holds the facts that the home program has no place for.** It
  has the layout's ID, settings, history, trash, and change log. It also has the
  waiting changes and the file list of the save under way. It records whether
  the layout is handed over, checked out, or read-only (section 3). For each
  record, it has the values last read from the home program or written to it.
- **Documents and the files of modules are saved like the home program's
  files.** Dispatch-R first saves the new file in its data folder. It then
  writes the file to the layout's folder through the file list (section 2). If
  the layout's folder cannot be reached, the file waits like any other change.
  The database has the name and the fingerprint of each of these files.
- **The database never holds a secret of the install,** because its copy travels
  with the layout's folder. Passwords, sessions, and tokens are kept apart from
  it (0001, section 4).
- **Dispatch-R writes a new copy of the database into the layout's folder a few
  seconds after a change.** Several changes can go into the same copy.
  Dispatch-R also writes a copy before it saves the home program's files
  (section 2), before a hand-over or a check-out, and when it quits. If the
  folder cannot be written, Dispatch-R writes the copy when the folder can be
  written again.
- **Dispatch-R never writes over a copy.** It writes the new copy under a
  temporary name, flushes it, and gives it a name with the next number. That
  number is higher than every number in the folder and in the database, so the
  number always goes up. Dispatch-R opens the new copy and checks it. Then it
  moves the older copies to the backups. If Dispatch-R stops in the middle, the
  next start deletes each file that still has a temporary name. If several
  copies are left, the copy with the highest number is the newest.
- **Dispatch-R does not trust a copy that it did not write.** A layout can come
  from a stranger. Dispatch-R reads such a copy with the settings that SQLite
  has for [files from an unknown source](https://sqlite.org/security.html), and
  checks the whole file and its tables before it uses any of it.
- **Dispatch-R never works in the copy.** It only writes the copy as a whole new
  file and reads it. The copy then needs no lock on a network share.
- **The data folder belongs on a disk of the computer that runs Dispatch-R,**
  because SQLite cannot keep a database safe on a network share. A USB stick in
  that computer is fine too. If the data folder is on a network share,
  Dispatch-R still runs. Dispatch-R then warns at every start. If the operating
  system does not show whether the folder is on another computer, Dispatch-R
  writes a warning in its log.
- **If the database is damaged, Dispatch-R goes back to the last copy.**
  Dispatch-R does not work with a damaged database. It asks a person first. If
  the person agrees, Dispatch-R moves the damaged database, and the files that
  SQLite keeps beside it, to a backup folder in its data folder. Dispatch-R then
  starts with the newest whole copy from the layout's folder (section 8). The
  changes after that copy are lost, and Dispatch-R shows the time of the copy.
  Dispatch-R writes a copy into the layout's folder a few seconds after a
  change. While the layout's folder is out of reach or the layout is handed
  over, Dispatch-R writes no copy. The changes made during that time are then
  lost too.
- **A person can open a copy without Dispatch-R.** Free programs, such as [DB
  Browser for SQLite](https://sqlitebrowser.org/), show the tables in it.
- **An older Dispatch-R cannot open the database of a newer one.** It shows what
  the home program's files hold, writes nothing, and asks the person to install
  the newer version.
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
- **Waiting changes are kept in the database.** Dispatch-R can save a change
  there while the layout's folder cannot be reached, and while the layout is
  handed over or checked out. If the disk of the computer that runs Dispatch-R
  fails before a new copy of the database is in the layout's folder, the changes
  since the last copy are lost.
- **The waiting changes travel with the copy of the database.** A check-out
  takes them along. If another install has the layout, the changes that are only
  in the first install's database stay there. The office of the first install
  lists them, and nobody can write them from there. When the first install has
  the layout again, Dispatch-R joins the two databases (section 8).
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
  cannot be written.** Dispatch-R keeps that decision in the database. When the
  folder can be written again, Dispatch-R carries out the decision before it
  writes any waiting change.
- **If the layout's folder cannot be reached, Dispatch-R works from the
  database.** It shows the last values that it read, with their age. A person
  can still make changes, and cancel changes that wait.
- **A planned move in the home program is not a reason to wait.** Suppose that a
  car is on one of JMRI's trains. The screen shows what the train will do. If
  JMRI's files can be written, Dispatch-R writes the change when the person
  agrees ([0005](0005-inventory.md), section 2). If JMRI's files cannot be
  written, the change waits like any other change. The person then agrees before
  Dispatch-R writes the change.
- **In these cases, Dispatch-R refuses changes to the layout:**
  - Nobody has set the folder up in Dispatch-R yet.
  - Another install has the layout (section 4).
  - A newer Dispatch-R wrote the database.
  - Nobody has answered yet whether the folder is a copy (section 8).

## 8. Handing over, checking out, and copies

- **Handing over:** Dispatch-R finishes the save under way. It writes each
  waiting change that the home program's files can take, and shows the changes
  that still wait. Then it records in the database that the layout is handed
  over, writes a last copy of the database into the folder, and removes the
  in-use mark. After that, Dispatch-R writes nothing at all in the layout's
  folder, not even in the extras. The layout stays handed over after a restart.
  When a person takes it back, Dispatch-R catches up. Quitting Dispatch-R also
  leaves the folder ready for the home program, and starting it again needs no
  extra step.
- **Checking out** makes a full copy for another computer and gives the
  check-out an ID. The home copy keeps that ID with a fingerprint of every file
  except the extras. Files from outside the layout's folder are placed inside
  the copy, which then works by itself. The copy has the ID too, so the other
  computer recognizes it as a check-out.
- **Checking in** compares the home copy with those fingerprints. In a layout
  shared by area, only the files that Dispatch-R may write at home are compared
  and replaced. If nothing has changed, the returned files replace the home copy
  in one save, and the outside files go back to where they came from. Dispatch-R
  joins the returned database with the home database, as described below. If
  something has changed, the person sees the differences and chooses which copy
  to keep. The replaced files are kept for 30 days. If Dispatch-R may not write
  the roster at home, the person also sees the changes that someone made to the
  roster on the other computer. Dispatch-R keeps the returned roster files until
  a person deletes them.
- **Taking a check-out back** cancels its ID and makes the home copy writable.
  If that copy is brought back later, Dispatch-R does not check it in. The copy
  can still be opened as a separate layout.
- **A copy is told apart from the original by its save mark.** Each change puts
  a new random save mark in the change log. The install keeps a note of the
  folder's location and of the save mark in the last copy of the database that
  it wrote there. In each of these cases, Dispatch-R asks the person to pick one
  of three answers. The folder is a separate layout, the same layout in a new
  place, or an older version that someone put back:
  - The location is new to this install.
  - This install has never opened the layout.
  - The change log in the folder does not have the save mark in that note.

  In one case, the save mark is missing and Dispatch-R still does not ask. A
  file server that loses its power can bring back an older copy. Dispatch-R then
  checks two things in its own change log. The log has every change that is in
  the folder's copy. The log also shows that the copy lacks only changes from
  the last 10 minutes before Dispatch-R lost touch with the folder. If both are
  true, Dispatch-R writes a new copy without asking. If the location is the same
  and the change log in the folder has the save mark in the note, any newer
  changes came from another install. Dispatch-R does not ask in that case. Until
  someone answers that question, the layout is read-only and nothing about it is
  sent to other programs. A separate layout gets new IDs throughout, in one
  save.
- **If the folder is the same layout and nobody put an older version back,
  Dispatch-R compares the change log in the folder with the change log in its
  own database:**
  - If this computer has no database for the layout, Dispatch-R starts with a
    copy of the folder's database.
  - If the two logs have the same changes, Dispatch-R uses the database that
    made the copy with the higher number. For example, only the newer database
    shows that the layout was handed over.
  - If only one of them has changes that the other lacks, Dispatch-R goes on
    with the database that has more changes.
  - If each has changes that the other lacks, Dispatch-R joins the two
    databases.
- **A layout that is handed over or checked out stays that way.** An install can
  be out of touch while another install hands the layout over. A file server
  that loses its power can also bring back a copy from before the hand-over. For
  that reason, the database with the higher copy number decides whether the
  layout is handed over or checked out, whichever database Dispatch-R goes on
  with. If the numbers are the same, the database on this computer decides. The
  layout is read-only (section 3) if either database has it marked as read-only.
- **Dispatch-R joins two databases change by change.** Each change has a
  permanent ID, so no change is added twice. If only one side changed a value,
  the joined database has that value. If both sides changed the same value in
  different ways, the value from the folder stays. The office lists both
  versions, and a person picks the version to keep. Before it joins them,
  Dispatch-R makes a backup of both databases.
- **If the folder is an older version that someone put back,** the folder's
  database replaces the database on this computer. Dispatch-R first makes a
  backup of its own database. It then lists the changes that were undone. The
  person can apply them again.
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
- **A person closes JMRI before Dispatch-R writes.** JMRI holds the cars in
  memory while it runs. If JMRI then saves an old copy, the changed file trips
  the write guard. A person confirms which version is accurate (section 3), and
  the values that JMRI replaced are still in the change log. JMRI's [help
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
  the change is either absent or fully saved.
- The same tests run on a local disk and on a network share.
- Another program is made to change, hold open, empty, and remove a file at each
  step. A test then changes a car without a restart. The new change waits, and
  the other program's file still has that program's contents.
- After each of these stops, each change is in the database exactly once or not
  at all. Each value in a saved change is in the home program's files, is still
  waiting, or is in the list of values with two versions. The tests also cover a
  save of a new locomotive whose roster entry waits.
- The same tests open the folder on a second install after each stop. The folder
  has the file list whenever one of the home program's files has been replaced,
  so the second install can finish the save.
- A test puts back the old contents of a file, as a file server that lost its
  power would. Dispatch-R saves the file again. If the file has any other
  contents, Dispatch-R leaves it alone.
- A test changes the same layout on two installs, and then joins the two
  databases. Every change is there once. If both installs changed the same
  value, the office lists both versions.
- A test starts Dispatch-R with a data folder on a network share. Dispatch-R
  starts and writes the warning.
- A test damages the database. Dispatch-R asks, and then starts with the newest
  copy. The damaged database is still there.
- A test issues a track warrant while the layout's folder cannot be written.
  Dispatch-R refuses it. After each warrant that Dispatch-R does issue, a second
  install that opens the folder finds the warrant.
- Another program writes to an old file that it opened before the save. Before
  the next save, that program's file gets its name back, and the office lists
  its values.
- A test adds a document and stops Dispatch-R at every step. After a restart,
  the record and the document are both there or both missing. The test then
  removes the document from the folder, as a file server that lost its power
  would. Dispatch-R writes the document again.
- A test makes two copies of the database with no change between them. A second
  install uses the newer one.
- One install loses the share and saves a change. A second install then hands
  the layout over. When the first install is back, it writes nothing in the
  folder and shows the layout as handed over.
- A test hands a layout over while a change waits. It then puts back the copy of
  the database from before the hand-over. Dispatch-R writes nothing in the
  folder and still shows the layout as handed over.
- One install writes several copies. Another install then writes a copy and is
  stopped before it moves the older copies. A third install opens the newest
  copy.
- A test saves 60 times in 10 minutes in a layout of the size in ARCH-8. The
  copy in the folder is no larger than after the first save, apart from the
  changes in the log.
- A test puts an older folder back and picks that answer. A fact that only
  Dispatch-R keeps has its older value again.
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
