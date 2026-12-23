# jmri-records

Reads the files of a [JMRI](https://www.jmri.org/) profile. Operations is the
part of JMRI that plans trains, and its files list the locations, tracks, cars,
and locomotives. JMRI also keeps a roster, where each locomotive is listed with
its address and the type of decoder in it. The profile's `profile.properties`
files tell you where to find the Operations files and the roster. Open each file
in your program, then call the function for that file with its contents.

The JMRI project did not make this crate. JMRI® is a registered trademark of the
JMRI project.

The rules this crate follows are in
["The folder"](../../docs/reference/jmri-inventory-files.md#the-folder),
["Locations and tracks"](../../docs/reference/jmri-inventory-files.md#locations-and-tracks-operationsoperationslocationrosterxml),
["Cars"](../../docs/reference/jmri-inventory-files.md#cars-operationsoperationscarrosterxml),
["Locomotives in Operations"](../../docs/reference/jmri-inventory-files.md#locomotives-in-operations-operationsoperationsenginerosterxml),
and ["The roster"](../../docs/reference/jmri-inventory-files.md#the-roster-rosterxml-and-the-files-it-lists).

[java-properties](https://crates.io/crates/java-properties) reads the properties
files, and [roxmltree](https://crates.io/crates/roxmltree) reads the XML files.
The other XML crates compared were
[quick-xml](https://crates.io/crates/quick-xml), which reads a file as a stream
of events, and [xmltree](https://crates.io/crates/xmltree), which loses the
file's formatting when it writes. roxmltree reads the whole file into a tree and
gives the position of each attribute's value, so a writer can replace one value
and keep the rest of the file as JMRI wrote it.
