# dispatchrr-model-lookup

Looks up the length of a model. A person who adds a car can use that length and
does not need a ruler. Some models are based on a real car, and others are made
up. The table has models, real cars, and types of cars. The crate finds the real
car that has the same road name and road number as the model. The crate never uses
the network.

TODO: Find a car by its type. The rows about models have no road number yet, and
most models have a number that is not in the table.

## The table

The lengths are in [lengths.toml](data/lengths.toml). Each row names the web page
that gives the length. The comment at the top of the file explains the values.
If a row has a mistake, such as a missing page, the table is refused.

The table is under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), so anyone may use
it for any purpose. The code is licensed like the rest of this repository.

## Other crates

The closest crate on [crates.io](https://crates.io/) is
[freight_car_forwarder](https://crates.io/crates/freight_car_forwarder), which
plans the trips of model freight cars. It has the lengths of the cars of its
sample railroad, but no list of real cars or of models. The crate is also under
the GPL.
