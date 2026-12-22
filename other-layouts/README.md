# Railroads from other modelers

The tests can read railroads that other modelers saved with
[JMRI](https://www.jmri.org/) and published on [GitHub](https://github.com/).
Most of the railroads have no license, so this repository only links to them,
with [Git submodules](https://git-scm.com/book/en/v2/Git-Tools-Submodules).
Never copy anything from them into the repository.

## Download the railroads

Git skips the railroads when you clone Dispatch-R, and the tests show each
missing one as ignored. To download them all, about 500 MB, run this from the
root of the repository:

```sh
git submodule update --init --checkout
```

To download one railroad, add its folder to the end of the command. The Pasadena
museum's railroad is by far the largest, and the other seven together take about
65 MB.

Then run the tests:

```sh
cargo test -p model-railroad-records --test other_layouts
```

## The railroads

| Folder | What the tests read | JMRI version |
|---|---|---|
| [basement](https://github.com/mdean77a/JMRI) | A home railroad with 44 roster entries and a small Operations setup | 5.14 |
| [harbor-terminals](https://github.com/gar-codespace/JMRI-Current) | Railroads run with Operations, most of them small freight terminals in 1915. The largest has 389 cars. | 4.18 to 5.10 |
| [my-railway](https://github.com/szx1202/MyRailWay) | 11 roster entries | 5.4 |
| [operations-pro](https://github.com/lnevo/model-railroad-skills) | Sample railroads for a set of Operations tools, with up to 118 cars | 5.16 |
| [pasadena-museum](https://github.com/bobjacobsen/PMRRM) | A museum's roster of 1,217 locomotives | 5.19 |
| [pemberton-branch](https://github.com/lphughes11/PGEPembertonBranch) | 37 roster entries | 4.20 |
| [roster-browser](https://github.com/fouldsy/jmri-roster-browser) | 40 roster entries | 5.12 |
| [sensys](https://github.com/pabender/Sensys2014) | A small railroad with five cars, and its old backups | 4.5 to 4.15 |

## Update a railroad

Each submodule stays at the commit we chose, so the tests read the same files
every time. [Dependabot](https://docs.github.com/en/code-security/dependabot)
does not update the submodules.
To read a newer version, fetch and check out the commit you want in the
railroad's folder, then commit the change here.

## Add a railroad

1. Check that the railroad has an Operations car, engine, or location file, or a
   `roster.xml`.
2. Add the submodule. Use your own address and folder name:

   ```sh
   git submodule add --depth 1 https://github.com/someone/railroad other-layouts/railroad
   ```

3. In `.gitmodules`, add `update = none` and `shallow = true` to the new entry.
4. Add the railroad to the table above.
5. Run the tests. They find the files by name, so the new railroad needs no code.
