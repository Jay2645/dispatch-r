# dispatchrr-layout-save

This crate saves several files of a layout as one change. Another program can
change the files after Dispatch-R reads them. The crate finds such a change and
leaves the other program's work alone. See
[record 0007](../../docs/architecture/0007-saving-changes-to-a-layout.md) for the
rules of a save.

Each save has a note. The note lists the files and records the changes that are
being saved. A save checks the files, writes the note, and writes every new file
under a temporary name. Then it copies each old file and puts the new file in its
place. At the end, the save removes the note. The old files of a home program
stay in the folder under temporary names.

The crate never opens a file. The caller hands over the functions that read and
write files. An automatic check refuses code that opens a file in this crate. See
`.ast-grep/rules/crate-does-io.yml` for the check.

The `write_file` function writes one file of the extras without a note. Use it
for a file such as `layout.json` when there is nothing else to save. The function
first copies the old file to the backup path that the caller gives.

If a write stops partway, a file of the extras can be missing. The
`put_extras_back` function finds the old file under its temporary name and
renames the old file to the real name. The function also reports each file that
was missing. It leaves every file in the note of an unfinished save to
`recover`. Read `layout.json` only after both functions. If a save removes a
file of the extras, the file's temporary name ends in `.dispatch-r-removed`. The
`put_extras_back` function never puts back a file with that ending. A network
share can list a file late. If an old file shows up only after the save has
removed the file, a later call can put that old file back.

If a save stops partway, the note and the temporary files stay. The `recover`
function reads the note and puts back each file that the save left missing. If
another program changed a file, the function reports the change and stops.
Otherwise, if every new file is complete, the function finishes the save.

If `recover` reports an incomplete new file or a change by another program, call
`end_save`. If `recover` fails in another way, call it again before you call
`end_save`. Call `end_save` only if no other install holds the in-use mark. The
function ends a save that changes only files of the extras. If the save has
already written its entry in the change log, the files stay as they are.
Otherwise the function puts each old file back. It also removes each file that
the save created, by giving it the temporary name of a removed file. If someone
else changed a file, the function leaves that file alone and reports it. At the
end, the function renames the note. The new name ends in `.dispatch-r-ended`,
and the next save can start.

If `recover` finds no note, call `end_save` too. Dispatch-R may have stopped
right after it renamed a note. The function returns the changes of every renamed
note that is still in the folder. It also lists each renamed note that it cannot
read.

Write the changes of a renamed note to disk first, for example as waiting
changes. Then call `clean_up_ended_save` with the path of the note. Call
`clean_up_ended_save` only if no other install holds the in-use mark. The
function deletes each temporary file whose contents match a fingerprint in the
note. The rest of the temporary files stay in place, and the function returns
their names. If a matching file cannot be removed, the function keeps the
renamed note. Otherwise the function deletes the note. Every call of `end_save`
returns the changes of a renamed note until that note is deleted. The caller has
to remember the path of each note whose changes it has stored, and skip that
note from then on. If the renamed note is already gone, `clean_up_ended_save`
does nothing.

TODO: If a save of the home program's files cannot be finished, put the old
files back from their copies. The changes of that save also have to be kept.
Until then, such a save keeps the note and the temporary files. That note also
blocks every later save.

TODO: Another program can change an old file of a home program after a save has
stopped. Give that old file its name back. Until then, the file keeps its
temporary name.

TODO: If another program changed a file of a stopped save that has files of the
home program, end that save. Keep both the other program's version and the
save's version. Until then, that save's note blocks every later save.

TODO: When a later save starts, the storage service has to call
`clean_up_ended_save`. Until it does, the renamed notes and temporary files of
ended saves pile up.

TODO: If a crash left a temporary note behind, remove that file. A recovery gets
every temporary name from the note. If the note was never completed, that file
stays.

TODO: Delete the `.dispatch-r-new` files that a stopped write leaves behind.
Until then, they stay in the folder.

TODO: Delete a `.dispatch-r-removed` file that a save could not delete. Until
then, the file stays in the folder.

TODO: Hand the note's contents to the change log. If a recovery finishes a save,
the log has to show what that save changed.

TODO: When a save starts, remove the old files that the last save kept. Check
each file against its old fingerprint first. Another program may have written to
the file. The change log has to keep the fingerprints for this check. Until the
TODO is done, the old files pile up in the folder.

## Crates we compared

We looked for a published crate that saves several files and can recover if the
save stops partway.

- [fs-transaction](https://github.com/diaryx-org/fs-transaction) 0.4.3 saves
  several files as one change. Before a save starts, it checks whether another
  program changed the files. If a power cut stops a save, fs-transaction can
  finish it later. It does not check the files again first. If another program
  saved a file after the power cut, that program's work is lost. Under record
  0007, Dispatch-R leaves such a file alone until a person confirms which version
  is accurate.
- [fstx](https://github.com/neptro/fstx) 0.1.1 also saves several files as one
  change. It runs only on Linux.
- [tempfile](https://github.com/Stebalien/tempfile) 3.27.0,
  [atomic-write-file](https://github.com/andreacorbellini/rust-atomic-write-file)
  0.3.1, and [etag-write](https://github.com/osdlc/osdlc) 0.3.2 each replace one
  file at a time. If a save of several files stops partway, they cannot tell
  which files were already replaced.

fs-transaction and etag-write can tell if a file has changed. They do not notice
if a file was added to a folder. Another program can add a file to a folder, so
record 0007 asks Dispatch-R to look for that.
