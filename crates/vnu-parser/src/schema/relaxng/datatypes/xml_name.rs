//! `nu.validator.datatype.XmlName`: an XML 1.0 (fourth edition) `Name`.
//! Uses Jing's `Naming.isName` tables from vnu-relaxng: they are BMP-only like
//! Java's UTF-16 walk, so a supplementary character is never a name character.

use super::{Html5Datatype, bad};
use vnu_relaxng::DatatypeException;

pub struct XmlName;

impl Html5Datatype for XmlName {
    fn name(&self) -> &'static str {
        "XML name"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if !vnu_relaxng::is_xml_name(s) {
            return Err(bad(self.name(), "Not a valid XML 1.0 name."));
        }
        Ok(())
    }
}
