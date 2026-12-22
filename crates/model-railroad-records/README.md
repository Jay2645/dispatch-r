# model-railroad-records

Reads the locations, tracks, cars, and locomotives in the Operations files of a
[JMRI](https://www.jmri.org/) profile. The `profile.properties` files say which
folders hold the Operations files and the roster. Open the files yourself and
pass in their contents.

Not done yet: reading the roster.

The rules this crate follows are in
["The folder"](../../docs/reference/jmri-inventory-files.md#the-folder),
["Locations and tracks"](../../docs/reference/jmri-inventory-files.md#locations-and-tracks-operationsoperationslocationrosterxml),
["Cars"](../../docs/reference/jmri-inventory-files.md#cars-operationsoperationscarrosterxml),
and ["Locomotives in Operations"](../../docs/reference/jmri-inventory-files.md#locomotives-in-operations-operationsoperationsenginerosterxml).

[java-properties](https://crates.io/crates/java-properties) reads the properties
files, and [roxmltree](https://crates.io/crates/roxmltree) reads the XML files.
The other XML crates compared were
[quick-xml](https://crates.io/crates/quick-xml), which reads a file as a stream
of events, and [xmltree](https://crates.io/crates/xmltree), which loses the
file's formatting when it writes. roxmltree reads the whole file into a tree and
gives the position of each attribute's value, so a writer can replace one value
and keep the rest of the file as JMRI wrote it.
