# model-railroad-records

Finds where a [JMRI](https://www.jmri.org/) profile keeps its Operations files
and roster by reading its `profile.properties` files, and reads the locations,
tracks, and cars in Operations. It will grow to read the locomotives in
Operations, and the roster. It takes the contents of each file, not its path.

The rules it follows are in
["The folder"](../../docs/reference/jmri-inventory-files.md#the-folder),
["Locations and tracks"](../../docs/reference/jmri-inventory-files.md#locations-and-tracks-operationsoperationslocationrosterxml),
and ["Cars"](../../docs/reference/jmri-inventory-files.md#cars-operationsoperationscarrosterxml).

[java-properties](https://crates.io/crates/java-properties) reads the properties
files, and [roxmltree](https://crates.io/crates/roxmltree) reads the XML files.
The other XML crates compared were
[quick-xml](https://crates.io/crates/quick-xml), which reads a file as a stream
of events, and [xmltree](https://crates.io/crates/xmltree), which loses the
file's formatting when it writes. roxmltree reads the whole file into a tree and
gives the position of each attribute's value, so a writer can replace one value
and keep the rest of the file as JMRI wrote it.
