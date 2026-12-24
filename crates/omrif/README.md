# omrif

Reads model railroad track plans in the [Open Model Railroad Interchange
Format](https://www.omrif.com/) (OMRIF). An OMRIF file is a JSON file.
[AnyRail](https://www.anyrail.com/) 7.24 and later can export OMRIF files.

The file lists the pieces of track in a plan. Each end of a piece has a number
and a position. If two pieces connect, the file gives the numbers of the ends
that touch. The file also divides the track into electrical sections.

The crate is written for OMRIF 1.0. The crate can also read a file from
another version if the file has every field that the crate needs.

Open the file in your program, then pass the contents to `read_plan`. This crate
opens no files.

DRail Software designed the format and did not make this crate. The format has an
[MIT license](https://www.omrif.com/license/).

[serde_json](https://crates.io/crates/serde_json) reads the JSON, and
[serde](https://crates.io/crates/serde) turns the JSON into the crate's types.

This crate's structs are written by hand. They use `EndpointId` for the ID of an
end and `SectionId` for the ID of a section. If a program mixes up the two IDs,
the compiler reports an error. [typify](https://crates.io/crates/typify) can
write structs from the format's
[JSON Schema](https://www.omrif.com/spec/schema/). The generated structs use
`u64` for both IDs. If a program mixes up the two IDs, the program still
compiles.

TODO: read the shapes that a program needs to draw the plan. They are the lines,
arcs, and curves of each piece and each route.

TODO: read the stretches of track without a switch and the clearance where one
track crosses over another.

TODO: refuse a plan that names an end or a section it does not list. A program
could otherwise join track to a piece that is missing.
