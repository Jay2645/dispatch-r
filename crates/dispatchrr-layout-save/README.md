# dispatchrr-layout-save

This crate saves several files of a layout as one change. Another program can
change the files after Dispatch-R reads them. The crate finds such a change and
leaves the other program's work alone. See
[record 0007](../../docs/architecture/0007-saving-changes-to-a-layout.md) for the
rules of a save.

A save checks the files, writes a note that lists them, and writes every new file
under a temporary name. Then it copies each old file and puts the new file in its
place. At the end, the save removes the note. The old files of a home program
stay in the folder under temporary names.

The crate never opens a file. The caller hands over the functions that read and
write files. An automatic check refuses code that opens a file in this crate. See
`.ast-grep/rules/crate-does-io.yml` for the check.

TODO: Finish a save that stopped partway, or put the old files back. Until then,
the note of such a save blocks every later save.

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
