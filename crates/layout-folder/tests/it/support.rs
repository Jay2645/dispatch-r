//! Made-up files in the shapes the reference gives, and helpers shared by the tests.
//!
//! Nothing here comes from a real layout folder.

use layout_folder::Document;

/// Parses `text` as a document called "test.xml".
pub fn doc(text: &str) -> Document {
    Document::parse("test.xml", text.as_bytes().to_vec()).expect("test document is well-formed")
}

/// A places file with comments, HTML in a comment, an older track type, single quotes
/// and a part JMRI's inventory does not use.
pub const LOCATIONS: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<?xml-stylesheet type=\"text/xsl\" href=\"../xml/XSLT/operations-locations.xsl\"?>\r\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/operations-locations.dtd\">\r\n\
<operations-config>\r\n\
  <!-- Written by JMRI version 5.2 on Mon Jan 01 00:00:00 UTC 2024 -->\r\n\
  <locations>\r\n\
    <location id=\"1\" name=\"Shelf &amp; Box Room\" comment=\"&lt;html&gt;&lt;b&gt;Top&lt;/b&gt; shelf &amp;amp; more&lt;/html&gt;\" ops=\"0\" dir=\"15\" switchList=\"true\" futureSetting=\"keep\">\r\n\
      <types>\r\n        <carType name=\"Boxcar\" />\r\n        <locoType name=\"Diesel\" />\r\n      </types>\r\n\
      <track id=\"1s1\" name=\"Box A\" trackType=\"Spur\" length=\"100\" moves=\"0\">\r\n        <types><carType name=\"Boxcar\" /></types>\r\n      </track>\r\n\
      <track id=\"1s2\" name=\"Old Siding\" locType=\"Siding\" length=\"10000\" moves=\"3\" />\r\n\
      <track id='1s3' name='Roundhouse &apos;3&apos;' trackType='Yard' length='5' />\r\n\
      <futureThing someAttribute=\"1\" />\r\n\
    </location>\r\n\
    <location id=\"2\" name=\"Staging\" comment=\"\">\r\n\
      <track id=\"2s1\" name=\"Hidden\" trackType=\"Staging\" length=\"0\" />\r\n\
      <track id=\"2s2\" name=\"Swap\" trackType=\"Interchange\" />\r\n\
    </location>\r\n\
  </locations>\r\n\
  <schedules />\r\n\
</operations-config>\r\n";

/// The lines every Operations file starts with.
pub const OPS_HEAD: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<?xml-stylesheet type=\"text/xsl\" href=\"../xml/XSLT/operations-cars.xsl\"?>\r\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/operations-cars.dtd\">\r\n\
<operations-config>\r\n  <!-- Written by JMRI version 5.2 on Mon Jan 01 00:00:00 UTC 2024 -->\r\n";

/// An Operations file around `body`.
pub fn ops(body: &str) -> String {
    format!("{OPS_HEAD}{body}\r\n</operations-config>\r\n")
}

/// A cars file holding `cars` inside `<cars>`.
pub fn cars_doc(cars: &str) -> Document {
    doc(&ops(&format!("  <cars>\r\n{cars}\r\n  </cars>")))
}

/// An engines file holding `engines` inside `<engines>`.
pub fn engines_doc(engines: &str) -> Document {
    doc(&ops(&format!("  <engines>\r\n{engines}\r\n  </engines>")))
}

/// A locations file holding `locations` inside `<locations>`.
pub fn locations_doc(locations: &str) -> Document {
    doc(&ops(&format!(
        "  <locations>\r\n{locations}\r\n  </locations>"
    )))
}

/// An Operations.xml with the given settings attributes.
pub fn settings_doc(attributes: &str) -> Document {
    doc(&ops(&format!(
        "  <operations>\r\n    <settings {attributes}/>\r\n  </operations>"
    )))
}

/// A cars file: a car with a place, one on no track, one with no place, a stored car out of
/// service, a car on a train, a clone and its original.
pub const CARS: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<?xml-stylesheet type=\"text/xsl\" href=\"../xml/XSLT/operations-cars.xsl\"?>\r\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/operations-cars.dtd\">\r\n\
<operations-config>\r\n\
  <!-- Written by JMRI version 5.2 on Mon Jan 01 00:00:00 UTC 2024 -->\r\n\
  <roads><road name=\"ATSF\" /><road name=\"CN\" /></roads>\r\n\
  <types><type name=\"Boxcar\" /></types>\r\n\
  <lengths><length value=\"40\" /></lengths>\r\n\
  <cars>\r\n\
    <car id=\"ATSF12345-7\" roadName=\"ATSF\" roadNumber=\"12345-7\" type=\"Boxcar\" length=\"40\" color=\"Red\" weight=\"4.5\" weightTons=\"30\" built=\"6-1952\" owner=\"Me\" comment=\"Needs &lt;b&gt;new&lt;/b&gt; trucks &amp; paint\" load=\"Tools\" kernel=\"Pair\" leadKernel=\"ATSF12345-7\" locationId=\"1\" secLocationId=\"1s1\" />\r\n\
    <car id=\"CN55\" roadName=\"CN\" roadNumber=\"55\" type=\"Boxcar\" length=\"40\" locationId=\"1\" outOfService=\"true\" />\r\n\
    <car id=\"CN56\" roadName=\"CN\" roadNumber=\"56\" type=\"Boxcar\" locUnknown=\"true\" />\r\n\
    <car id=\"CN57\" roadName=\"CN\" roadNumber=\"57\" type=\"Boxcar\" />\r\n\
    <car id=\"CN58\" roadName=\"CN\" roadNumber=\"58\" type=\"Boxcar\" locationId=\"2\" secLocationId=\"2s1\" train=\"Local\" />\r\n\
    <car id=\"CN59\" roadName=\"CN\" roadNumber=\"59\" type=\"Boxcar\" locationId=\"2\" secLocationId=\"2s2\" />\r\n\
    <car id=\"CN59-(Clone)0001\" roadName=\"CN\" roadNumber=\"59-(Clone)0001\" clone=\"true\" locationId=\"1\" secLocationId=\"1s3\" />\r\n\
  </cars>\r\n\
</operations-config>\r\n";

/// An engines file with two engines of one model and one with no model.
pub const ENGINES: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
<?xml-stylesheet type=\"text/xsl\" href=\"../xml/XSLT/operations-engines.xsl\"?>\r\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/operations-engines.dtd\">\r\n\
<operations-config>\r\n\
  <models><model name=\"GP38\" /></models>\r\n\
  <engines>\r\n\
    <engine id=\"UP100\" roadName=\"UP\" roadNumber=\"100\" model=\"GP38\" type=\"Diesel\" length=\"55\" hp=\"2000\" weightTons=\"120\" bUnit=\"false\" owner=\"Me\" locationId=\"2\" secLocationId=\"2s1\" />\r\n\
    <engine id=\"UP101\" roadName=\"UP\" roadNumber=\"101\" model=\"GP38\" type=\"Diesel\" length=\"56\" hp=\"2000\" weightTons=\"121\" bUnit=\"false\" consist=\"Pair\" leadConsist=\"UP100\" />\r\n\
    <engine id=\"BN7\" roadName=\"BN\" roadNumber=\"7\" model=\"\" type=\"Steam\" length=\"60\" hp=\"900\" weightTons=\"80\" bUnit=\"true\" />\r\n\
  </engines>\r\n\
</operations-config>\r\n";

/// A roster index around `body`.
pub fn roster_index(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<?xml-stylesheet type=\"text/xsl\" href=\"XSLT/roster-config.xsl\"?>\n\
<roster-config xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
xsi:noNamespaceSchemaLocation=\"http://jmri.org/xml/schema/roster-config.xsd\">\n{body}\n</roster-config>\n"
    )
}

/// A roster index with two listed locomotives.
pub const ROSTER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<?xml-stylesheet type=\"text/xsl\" href=\"XSLT/roster-config.xsl\"?>\n\
<roster-config xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:noNamespaceSchemaLocation=\"http://jmri.org/xml/schema/roster-config.xsd\">\n\
  <roster>\n\
    <locomotive id=\"ATSF 3751\" fileName=\"ATSF 3751.xml\" roadName=\"ATSF\" roadNumber=\"3751\" mfg=\"Bachmann\" model=\"4-8-4\" owner=\"Me\" comment=\"Sound &amp; smoke\" dccAddress=\"3751\" maxSpeed=\"100\">\n\
      <decoder model=\"TCS WOW\" family=\"WOW Sound\" comment=\"\" maxFnNum=\"28\" />\n\
      <locoaddress><dcclocoaddress number=\"3751\" longaddress=\"yes\" /><number>3751</number><protocol>dcc_long</protocol></locoaddress>\n\
      <functionlabels>\n\
        <functionlabel num=\"0\" lockable=\"true\">Headlight</functionlabel>\n\
        <functionlabel num=\"1\" lockable=\"false\">Bell</functionlabel>\n\
      </functionlabels>\n\
      <attributepairs>\n\
        <keyvaluepair><key>RosterGroup:Steam</key><value>yes</value></keyvaluepair>\n\
        <keyvaluepair><key>OperatingDuration</key><value>7200</value></keyvaluepair>\n\
      </attributepairs>\n\
    </locomotive>\n\
    <locomotive id=\"Index only\" fileName=\"Index only.xml\" roadName=\"\" roadNumber=\"\" dccAddress=\"3\" />\n\
  </roster>\n\
  <rosterGroup><group name=\"Steam\" /></rosterGroup>\n\
</roster-config>\n";

/// A locomotive whose address is kept only in `dcclocoaddress`, the form older files have.
pub const DCCLOCOADDRESS_ONLY_LOCOMOTIVE: &str = "<locomotive id=\"Old form\" fileName=\"Old form.xml\" dccAddress=\"3751\">\
<locoaddress><dcclocoaddress number=\"3751\" longaddress=\"yes\" /></locoaddress></locomotive>";
