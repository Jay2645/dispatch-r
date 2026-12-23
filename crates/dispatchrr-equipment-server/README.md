# dispatchrr-equipment-server

This crate gives the Dispatch-R server a list of the cars and locomotives in a
[JMRI](https://www.jmri.org/) profile. It also reads the settings that a person
confirmed when they installed Dispatch-R. See
[record 0005](../../docs/architecture/0005-inventory.md) for the design and an
example of the settings file.

[toml](https://crates.io/crates/toml) reads the settings file. We also looked at
two other crates. [basic-toml](https://crates.io/crates/basic-toml) is no longer
maintained. [toml_edit](https://crates.io/crates/toml_edit) is for programs that
change a TOML file and want to keep its formatting. Dispatch-R only reads the
settings file, so toml is enough.
