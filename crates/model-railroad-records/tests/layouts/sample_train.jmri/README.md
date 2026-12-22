# Sample railroad with a train

The railroad in [sample.jmri](../sample.jmri/README.md), saved by
[JMRI](https://www.jmri.org/) 5.18 after building a train. The train serves a
quick-service track, so JMRI added clones: stand-ins for two cars in a kernel,
a car on its own, and two locomotives in a consist. The files in `operations/`
stay exactly as JMRI wrote them.

To save the files again with another version of JMRI:

1. Follow the steps for `sample.jmri` up to running `make_railroad.py`, and
   leave PanelPro open.
2. Choose Scripting, then Run Script, and open `build_train.py` from this
   folder.
3. Quit PanelPro. If it asks about saving the preferences, choose No.
4. JMRI made a folder ending in `.jmri` inside `/tmp/sample-settings`. From that
   folder's `operations` folder, copy the locations, cars, and engines files
   that are here to `operations/` here.
