use serde::Serialize;
use std::io::Write;

use crate::documents::BuildXML;
use crate::xml_builder::XMLBuilder;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MathXml(pub String);

impl MathXml {
    pub fn new(xml: impl Into<String>) -> Self {
        MathXml(xml.into())
    }
}

impl BuildXML for MathXml {
    fn build_to<W: Write>(
        &self,
        stream: crate::xml::writer::EventWriter<W>,
    ) -> crate::xml::writer::Result<crate::xml::writer::EventWriter<W>> {
        let mut b = XMLBuilder::from(stream);
        write!(b.inner_mut()?, "{}", self.0)?;
        b.into_inner()
    }
}
