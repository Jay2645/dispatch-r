# railroad-names

Lists the reporting marks and names of over 1,000 real railroads. Many freight
cars show only a reporting mark, such as "ATSF". With this list, a person can
type "Santa Fe" to find those cars. The crate has no dependencies and never uses
the network.

This example uses the [alias-search](../alias-search/README.md) crate to find
cars:

```rust
use alias_search::{OtherNames, SearchList};

let names = OtherNames::new(railroad_names::groups());
let cars = [["ATSF", "boxcar"], ["PRR", "boxcar"], ["SP", "flatcar"]];
let list = SearchList::new(cars.map(|[mark, car_type]| {
    let mut texts = names.of(mark);
    texts.extend([mark, car_type]);
    texts
}));
assert_eq!(list.find("santa fe"), [0]);
assert_eq!(list.find("pennsy boxcar"), [1]);
assert_eq!(list.find("espee"), [2]);
```

Pass only the reporting mark of a car to `names.of`. Some marks are also the
names of towns. If you also pass the town "Erie", a search for "Erie Railroad"
finds every car in that town.

## The names

The names in [names.txt](names.txt) come from
[Wikidata](https://www.wikidata.org/), property
[P1471](https://www.wikidata.org/wiki/Property:P1471). They are under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), so anyone may use
them for any purpose. The code is licensed like the rest of this repository.

If a name is wrong or missing, correct it on Wikidata. Then run the script
`update-names.py` with [Python](https://www.python.org/) 3.10 or later. The
first command shows what would change in `names.txt`. The second command saves
the changes:

```sh
python3 crates/railroad-names/update-names.py --dry-run
python3 crates/railroad-names/update-names.py
```

## Other crates

We searched [crates.io](https://crates.io/) for reporting marks, railroads, and
railways. These two crates are the closest to what we need:

- [italian-railway-stations](https://crates.io/crates/italian-railway-stations)
  also gets its data from Wikidata, but it lists stations in Italy.
- [freight_car_forwarder](https://crates.io/crates/freight_car_forwarder) plans
  the trips of model freight cars. It has reporting marks for the cars of its
  sample railroad, but we found no list of real railroads in it.
