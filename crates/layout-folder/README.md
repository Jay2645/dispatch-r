# layout-folder

Keeps an XML file as a whole document, so that one value can be changed later and every other byte left as it was, and works out where a [JMRI](https://www.jmri.org/) layout folder keeps its Operations files and its roster.

The crate does no I/O: the caller reads the files and hands over their bytes, and writes what
the crate gives back. Its one change is `Document::set_attributes`, which takes a list of (element, name,
value) changes and returns the file's new bytes with those attribute values replaced in one
pass. An element id belongs to the document it came from, and another document refuses it. What each file holds is described in
`docs/reference/jmri-inventory-files.md` of the Dispatch-R repository, which the code is written
from.

## What it gives you

- `find_locations` takes the contents of the shared `profile/profile.properties`, of one
  computer's own file when there is one, and whether the folder is an older profile (used only
  when there are no shared settings), and says
  where the folder keeps its user files (the Operations files) and its roster. Each location is a
  `FolderLocation`: `Profile`, `Preference`, `Settings`, `Home`, `Program` or `Absolute` (Unix or
  Windows style), with the path after the prefix as written. A prefix followed by a full path
  (`home:/srv/x`, `profile:C:\x`) is that full path, `Absolute`, kept as the text written:
  whether it is a full path on the system the caller runs on (`D:\x` is not one on Linux) is
  for the caller to decide. A location outside the folder is returned, not refused: the caller
  decides. Only a `profile:` or `preference:` path that climbs out with `..` is an error. An
  empty roster value reads as `preference:`.
- `Document` keeps a file's original bytes, an index of its elements and the byte range of every
  attribute value. Unknown elements and attributes stay in it and can be listed.

## Where it does not reach

- It never writes a file: it returns the new bytes of a changed file.

## Looking for an existing crate (Dispatch-R's rule before a new crate)

Searched crates.io on 2026-12-07 with these queries: `jmri`, `jmri roster`, `decoderpro`,
`locomotive roster xml`, `model railroad`, `railroad operations`, `byte-preserving xml`,
`lossless xml`, `xml round trip preserve`, `xml edit preserving formatting`, `xml source ranges`,
`xml span preserving`, `xml in-place edit`, `xml cst concrete syntax tree` and `roxmltree`.

- Nothing reads JMRI's files. `jmri` finds only a WiThrottle protocol crate, which is a different
  job. The other railroad crates (`xtrakcad_parser`, `freight_car_forwarder`, `locodrive`,
  `time_table`) read other programs' formats or speak other protocols.
- Byte-preserving XML editing:
  - `monochromatic-xml-edit` 0.1.1 does what this crate needs from XML, but it is licensed
    LGPL-3.0-or-later, which `deny.toml` does not allow, and it was published on 2026-10-31 with
    62 downloads.
  - `uast-xml` 0.1.4 (MIT) keeps every byte in a tree of tokens, but it belongs to a larger
    framework, has 5 versions since 2026-11-30 and 122 downloads, and has no edit by attribute.
  - `bpmnkit-xml` 0.9.1 is lossless but made for BPMN files.
  - `roxmltree` 0.21.2 (MIT OR Apache-2.0, `forbid(unsafe_code)`, 125 million downloads) is read
    only, and its attributes give `range_value()`, the byte range of a value. It could replace the
    tokenizer and index in `src/document.rs`. It was not used for two reasons. It resolves every
    entity while parsing, so one undefined entity in one attribute value or one text would make
    the whole file unreadable, where this crate refuses only the reading of that value. And the
    documentation of `range_value()` says that a name longer than `u16::MAX` bytes, or more than
    `u8::MAX` spaces around an equals sign, makes the start of the returned range incorrect; a
    change made at the wrong bytes would damage the file. The choice stands to be reconsidered.
- What is used: `xmlparser` 0.13.6 (MIT OR Apache-2.0, `forbid(unsafe_code)`, 188 million
  downloads, written for Rust 1.31, far below the workspace's 1.86). It is a tokenizer that
  allocates nothing, and its tokens carry the byte span of every name and every attribute value
  with the quote marks left out, which is exactly what a change at one value needs; it also
  refuses the malformed tags the crate's tests list. The index is built from its tokens, with a
  stack to match closing tags, a check for repeated attributes and a check that there is a root
  element; `xmlparser` itself refuses a second root element and text outside the root.
  `quick-xml` 0.42 is used only for `escape::unescape`, which resolves the predefined and
  numeric references in a value: its `attributes()` gives no positions, so it could not tell
  where a value is. For the profile settings, `java-properties` 2.0.0 (MIT), because they are
  Java properties files. It brings `encoding_rs` ((Apache-2.0 OR MIT) AND BSD-3-Clause),
  `lazy_static` and `regex` (both MIT OR Apache-2.0), and what those use (`cfg-if`,
  `aho-corasick`, `memchr`, `regex-automata`, `regex-syntax`); `cargo deny` passes with all of
  them.

## Tests

`cargo test -p layout-folder`. The made-up file in `tests/it/support.rs` has a shape a layout
folder's files have and nothing from a real folder. No test writes to the disk. The tests check
that reading then serializing is byte-identical (also for generated documents), that malformed
tags and text are refused, that changes made in one call alter exactly the bytes of those values
(also for generated changes), every rule for finding the locations, and that
`tests/splice_size.rs` changes all 13,000 elements of a file of the largest size the project aims
at (ARCH-8) in one call within a stated time.
