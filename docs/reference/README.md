# Reference descriptions

This folder holds descriptions of what [JMRI](https://www.jmri.org/) and the
protocols do, in our own words. Code that has to match them is written from
these descriptions, with JMRI's source closed. To write a description,
follow the steps under "JMRI: match it, never copy it" in
[CONTRIBUTING.md](../../CONTRIBUTING.md).

Describe how the program behaves, and leave out how its classes are arranged.
Each description is reviewed like any other change.

To consult JMRI for a description, clone it somewhere outside this repository:

```sh
git clone --depth 1 https://github.com/JMRI/JMRI.git
```

These folders matter most:

- `java/src/jmri/jmrix/dccpp`: [DCC-EX](https://dcc-ex.com/)
- `java/src/jmri/jmrix/loconet`: [Digitrax](https://www.digitrax.com/)
- `java/src/jmri/jmrit/operations`: cars, trains, and paperwork
- `java/src/jmri/jmrit/roster`: the roster
- `java/src/jmri/jmrit/symbolicprog`: decoder programming
- `java/src/jmri/jmrit/dispatcher`: dispatching
- `xml/decoders`: decoder definitions
