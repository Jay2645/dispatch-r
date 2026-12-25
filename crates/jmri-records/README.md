# jmri-records

Reads the files of a [JMRI](https://www.jmri.org/) profile. It can also change
parts of them. Operations is the part of JMRI that plans trains, and its files
list the locations, tracks, cars, and locomotives. JMRI also keeps a roster,
where each locomotive is listed with its address and the type of decoder in it.
The profile's `profile.properties` files tell you where to find the Operations
files and the roster. Open each file in your program, then call the function for
that file with its contents.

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
For reading, we also compared
[quick-xml](https://crates.io/crates/quick-xml), which reads a file as a stream
of events, and [xmltree](https://crates.io/crates/xmltree), which loses the
file's formatting when it writes. roxmltree reads the whole file into a tree and
gives the position of each attribute's value.

`Edits` puts new text at those positions. The rest of the file stays the same.
You give it a file's text, and it returns the new text. It can set the value of
an attribute. It can also add or remove a whole element, such as the element for
one car. These crates did not fit as writers.
[edit-xml](https://crates.io/crates/edit-xml),
[uppsala](https://crates.io/crates/uppsala), and
[xmlem](https://crates.io/crates/xmlem) rewrite parts of the files in
`tests/layouts` that nobody changed. [xot](https://crates.io/crates/xot) refuses
a file with a document type line. quick-xml writes an unchanged file back byte
for byte. It does not give the position of an attribute's value.

`add_cars` takes the text of the car file and returns new text with your cars
added. It formats each car the way JMRI does. If a car has a road, type,
color, length, or owner that JMRI's list does not have, it is added to the
list. `change_cars` and `delete_cars` edit the cars that are already in the file.

`add_locomotives` adds new locomotives. It takes the text of the engine file and
the car file. It returns new text for both files. JMRI keeps the lists of roads, colors, and
owners in the car file. JMRI keeps one type, length, weight, horsepower, and
B-unit setting for each model. If a new locomotive would change one of these for
the locomotives already in the file, `add_locomotives` returns an error.

JMRI's `roster.xml` writes each line break in a comment as `<?p?>`. If you set
a comment in that file, make that change to the value before you pass it to
`set_attribute`.
