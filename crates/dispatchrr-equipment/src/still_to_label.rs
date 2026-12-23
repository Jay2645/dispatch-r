//! Finds out if a car or locomotive still needs a label code, and suggests the
//! next code. The rules for codes are in
//! `docs/architecture/0003-label-codes-layouts-and-licenses.md`. The rules for
//! the items still to label are in section 1 of
//! `docs/architecture/0005-inventory.md`.

use crate::{ItemEntry, ItemReading, LabelCodes, LayoutSettings};

impl ItemReading {
    /// Returns true if the item should have a label code but has none. Whether
    /// it should have one depends on the settings of the track, the location,
    /// and the layout.
    pub fn needs_label_code(&self) -> bool {
        self.label_codes != LabelCodes::Unused && self.label_code.is_none()
    }
}

impl LayoutSettings {
    /// Returns the next label code for the layout, such as `0043` if the
    /// highest is `0042`. Pass every item on the layout. Returns `None` for
    /// `Unused`, or if there are no codes left.
    pub fn next_label_code(
        &self,
        items: &[ItemEntry<'_>],
        label_codes: LabelCodes,
    ) -> Option<String> {
        let (LabelCodes::AfterRoadNumber(digits) | LabelCodes::InComment(digits)) = label_codes
        else {
            return None;
        };

        let readings = self.read_items(items).into_iter();
        let mut codes: Vec<_> = readings.filter_map(|item| item.label_code).collect();

        // Some cars have a code in the comment and a different code after the
        // road number. Count both codes.
        let after_number = LabelCodes::AfterRoadNumber(digits);

        if self.settings_in_use().contains(&after_number) {
            let items = items.iter();
            codes.extend(items.filter_map(|item| self.read_moved_code(item, after_number)?.1));
        }

        // If the setting has four digits, skip codes with any other length.
        let digits = usize::from(digits.get());
        codes.retain(|code| code.len() == digits);
        let highest = codes.iter().max().map_or("0", String::as_str);
        let next = highest.parse::<u64>().ok()?.checked_add(1)?;
        let code = format!("{next:0digits$}");
        (code.len() == digits).then_some(code)
    }
}
