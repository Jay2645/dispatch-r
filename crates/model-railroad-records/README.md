# model-railroad-records

Finds where a [JMRI](https://www.jmri.org/) profile keeps its Operations files
and its roster by reading its `profile.properties` files. It will grow to read
the locations, cars and locomotives in Operations, and the roster. It takes the
contents of each file, not its path. The rules it follows are in
["The folder"](../../docs/reference/jmri-inventory-files.md#the-folder).

## Existing crates

No published crate reads JMRI profiles. This crate reads the properties files
with [java-properties](https://crates.io/crates/java-properties).
