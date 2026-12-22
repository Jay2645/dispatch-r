# Sample railroad

A made-up railroad saved by [JMRI](https://www.jmri.org/) 5.18, for the tests to
read. The XML files stay exactly as JMRI wrote them.

To save the railroad again with another version of JMRI, you need Java and that
version's folder, which is in the `.tgz` file on
[JMRI's releases page](https://github.com/JMRI/JMRI/releases). In the folder that
holds Dispatch-R, run:

```sh
sh scripts/save-sample-railroad.sh <the JMRI folder>
cargo test -p model-railroad-records
```

The script has JMRI run `make_railroad.py`, which enters the railroad. The script
also saves [the railroad with a train](../sample_train.jmri/README.md) and
[the mega railroad](../mega.jmri/README.md).
