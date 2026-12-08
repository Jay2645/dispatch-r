# model-railroad-records

Works out where a [JMRI](https://www.jmri.org/) profile keeps its Operations
files and its roster, from its `profile.properties` files. It will grow to read
the locations, cars and locomotives in Operations, and the roster. It does not
open files: you read each file and pass in its contents.
The rules it follows are in
["The folder"](../../docs/reference/jmri-inventory-files.md#the-folder).

## Existing crates

A search of [crates.io](https://crates.io/) for "jmri" and "jmri profile"
found no crate that reads JMRI profiles: the only result for "jmri" is a
WiThrottle client, which speaks JMRI's network protocol and knows nothing
about profiles. So this crate is new. It reads the properties files with
[java-properties](https://crates.io/crates/java-properties), the most widely
used crate for that format.
