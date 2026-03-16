use std::io::Read;

use super::*;

/// Read all XML events from the current position until the matching end element,
/// reconstructing the raw XML string including the opening tag.
/// This is used for math elements (`m:oMath`, `m:oMathPara`) which are stored
/// as raw XML and passed through without structural parsing.
pub(crate) fn read_math_raw_xml<R: Read>(
    r: &mut EventReader<R>,
    start_name: &OwnedName,
    start_attrs: &[OwnedAttribute],
) -> Result<MathXml, ReaderError> {
    let mut xml = String::new();

    // Reconstruct the opening tag
    push_open_tag(&mut xml, start_name, start_attrs);

    let mut depth: u32 = 1;
    loop {
        match r.next() {
            Ok(XmlEvent::StartElement {
                name, attributes, ..
            }) => {
                push_open_tag(&mut xml, &name, &attributes);
                depth += 1;
            }
            Ok(XmlEvent::EndElement { name, .. }) => {
                depth -= 1;
                push_close_tag(&mut xml, &name);
                if depth == 0 {
                    return Ok(MathXml::new(xml));
                }
            }
            Ok(XmlEvent::Characters(text)) => {
                xml.push_str(&escape_xml_text(&text));
            }
            Ok(XmlEvent::Whitespace(text)) => {
                xml.push_str(&text);
            }
            Ok(XmlEvent::EndDocument) => {
                return Err(ReaderError::XMLReadError);
            }
            Err(_) => return Err(ReaderError::XMLReadError),
        }
    }
}

fn push_qualified_name(xml: &mut String, name: &OwnedName) {
    if let Some(prefix) = &name.prefix {
        xml.push_str(prefix);
        xml.push(':');
    }
    xml.push_str(&name.local_name);
}

fn push_open_tag(xml: &mut String, name: &OwnedName, attrs: &[OwnedAttribute]) {
    xml.push('<');
    push_qualified_name(xml, name);
    for attr in attrs {
        xml.push(' ');
        push_qualified_name(xml, &attr.name);
        xml.push_str("=\"");
        xml.push_str(&escape_xml_attr(&attr.value));
        xml.push('"');
    }
    xml.push('>');
}

fn push_close_tag(xml: &mut String, name: &OwnedName) {
    xml.push_str("</");
    push_qualified_name(xml, name);
    xml.push('>');
}

fn escape_xml_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_xml_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    use pretty_assertions::assert_eq;

    #[test]
    fn test_read_math() {
        let xml = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
    <w:p>
        <m:oMath><m:r><m:t>x</m:t></m:r></m:oMath>
    </w:p>
</w:document>"#;
        let mut parser = EventReader::new(xml.as_bytes());
        let p = Paragraph::read(&mut parser, &[]).unwrap();

        assert_eq!(p.children.len(), 1);
        match &p.children[0] {
            ParagraphChild::Math(m) => {
                assert_eq!(
                    m.0,
                    "<m:oMath><m:r><m:t>x</m:t></m:r></m:oMath>"
                );
            }
            other => panic!("expected Math, got {:?}", other),
        }
    }

    #[test]
    fn test_read_math_para() {
        let xml = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
    <w:p>
        <m:oMathPara>
            <m:oMath>
                <m:r><m:t>y</m:t></m:r>
            </m:oMath>
        </m:oMathPara>
    </w:p>
</w:document>"#;
        let mut parser = EventReader::new(xml.as_bytes());
        let p = Paragraph::read(&mut parser, &[]).unwrap();

        assert_eq!(p.children.len(), 1);
        match &p.children[0] {
            ParagraphChild::Math(m) => {
                assert!(m.0.starts_with("<m:oMathPara>"));
                assert!(m.0.ends_with("</m:oMathPara>"));
                assert!(m.0.contains("<m:oMath>"));
            }
            other => panic!("expected Math, got {:?}", other),
        }
    }

    #[test]
    fn test_read_math_with_attributes() {
        let xml = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
    <w:p>
        <m:oMath>
            <m:r><m:rPr><m:sty m:val="p" /></m:rPr><m:t>sin</m:t></m:r>
        </m:oMath>
    </w:p>
</w:document>"#;
        let mut parser = EventReader::new(xml.as_bytes());
        let p = Paragraph::read(&mut parser, &[]).unwrap();

        assert_eq!(p.children.len(), 1);
        match &p.children[0] {
            ParagraphChild::Math(m) => {
                assert!(m.0.contains("m:val=\"p\""));
                assert!(m.0.contains("<m:t>sin</m:t>"));
            }
            other => panic!("expected Math, got {:?}", other),
        }
    }
}
