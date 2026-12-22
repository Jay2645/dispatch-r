# Sample railroad

A made-up railroad saved by [JMRI](https://www.jmri.org/) 5.18, for the tests to
read. The XML files stay exactly as JMRI wrote them.

To save the railroad again with another version of JMRI:

1. Start PanelPro with a new, empty settings folder, so that your own railroad
   is left alone. On Linux, in the folder that holds JMRI:

   ```sh
   ./PanelPro --settingsdir=/tmp/sample-settings
   ```

2. PanelPro opens its Preferences window because no connection is set. Leave the
   window as it is.
3. In the PanelPro window, choose Scripting, then Run Script, and open
   `make_railroad.py` from this folder.
4. Quit PanelPro. If it asks about saving the preferences, choose No.
5. JMRI made a folder ending in `.jmri` inside `/tmp/sample-settings`. Copy
   `roster.xml` and the files in that folder's `operations` and `roster` folders
   to the same places here.
6. Run `cargo test -p model-railroad-records`.
