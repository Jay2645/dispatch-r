//! The files that Dispatch-R keeps in a layout's `dispatch-r` folder. See
//! section 7 of `docs/architecture/0007-saving-changes-to-a-layout.md` for the
//! list. The caller opens each file and passes its contents to these modules.

use serde::Serialize;

pub mod backups;
pub mod change_log;
pub mod layout_file;
pub mod record_file;

/// Returns the contents of a JSON file that a person can read and edit.
fn json_file(value: &impl Serialize) -> Result<Vec<u8>, serde_json::Error> {
    let mut json = serde_json::to_vec_pretty(value)?;
    json.push(b'\n');
    Ok(json)
}
