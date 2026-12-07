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
