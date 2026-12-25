//! A made-up car file, and two ways to look through one. The tests of adding,
//! changing, and deleting cars share them.

pub(crate) const FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE operations-config SYSTEM "/xml/DTD/operations-cars.dtd">
<operations-config>
  <roads>
    <road name="ATSF" />
    <road name="UP" />
  </roads>
  <types>
    <type name="Boxcar" />
  </types>
  <colors />
  <lengths>
    <length value="40" />
    <length value="100" />
  </lengths>
  <owners>
    <owner name="Sam" />
  </owners>
  <loads>
    <defaults empty="MT" load="L" />
  </loads>
  <cars>
    <car id="ATSF1" roadName="ATSF" roadNumber="1" type="Boxcar" length="40" kernel="Pair" leadKernel="true" load="MT" />
    <car id="ATSF2" roadName="ATSF" roadNumber="2" type="Boxcar" length="40" locationId="1" secLocationId="1s1" locUnknown="true" comment="Old" kernel="Pair" load="MT" />
    <car id="UP7" roadName="UP" roadNumber="7" type="Boxcar" length="40" outOfService="true" load="MT" />
  </cars>
</operations-config>
"#;

/// The line of the car that has this ID.
pub(crate) fn line<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    let start = format!("<car id=\"{id}\"");
    text.lines()
        .map(str::trim_start)
        .find(|line| line.starts_with(&start))
}

/// The ID of each car, in the order of the file.
pub(crate) fn car_ids(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.trim_start().strip_prefix("<car id=\""))
        .filter_map(|rest| rest.split('"').next())
        .collect()
}
