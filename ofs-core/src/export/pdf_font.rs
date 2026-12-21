//! The typeface of the PDF sheets: Inter, embedded in every PDF.
//!
//! The fonts that are built into PDF show only ASCII whole: the PDF library
//! writes any other character as the bytes of its UTF-8, so "38 × 100" came on
//! the sheet as "38 Ã— 100". An embedded TrueType font is written by glyph, and
//! shows every character it has: Dutch accents, German umlauts, the Turkish
//! letters, ×, –, €, ° and ².
//!
//! printpdf 0.9.1 embeds a font whole and uncompressed (its subsetting is
//! switched off), so the two files in `assets/fonts` are themselves cut down to
//! what a sheet can need. They were made from `extras/ttf/Inter-Regular.ttf`
//! and `Inter-Bold.ttf` of Inter 4.1 (github.com/rsms/inter, SIL Open Font
//! License, see `assets/fonts/Inter-OFL.txt`) with fontTools:
//!
//! ```text
//! pyftsubset Inter-Regular.ttf --output-file=Inter-Regular.ttf \
//!   --unicodes="U+0020-007E,U+00A0-00FF,U+0100-017F,U+0218-021B,U+0391-03A9,U+03B1-03C9,U+2010-2015,U+2018-201E,U+2020-2022,U+2026,U+2030,U+2032,U+2033,U+2039,U+203A,U+2070,U+2074-2079,U+2080-2089,U+20AC,U+2122,U+2190-2193,U+2212,U+2215,U+221A,U+221E,U+2248,U+2260,U+2264,U+2265,U+2300,U+2713" \
//!   --layout-features='' --no-hinting --notdef-outline --name-IDs='*' \
//!   --drop-tables+=DSIG,GDEF,GSUB,GPOS,STAT,meta
//! ```
//!
//! That is Latin with Latin-1 and Latin Extended-A (all of western and central
//! Europe, and Turkish), Greek, and the signs of a drawing. Each file is about
//! 29 kB, and a PDF carries only the weights it uses.

use std::sync::OnceLock;

use printpdf::{FontId, ParsedFont, PdfDocument, PdfFont, PdfFontHandle};

static REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
static BOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-Bold.ttf");

// The first six letters become the tag before the font name in the PDF.
const REGULAR_ID: &str = "OFSINR";
const BOLD_ID: &str = "OFSINB";

fn parsed(bold: bool) -> &'static ParsedFont {
    static REGULAR: OnceLock<ParsedFont> = OnceLock::new();
    static BOLD: OnceLock<ParsedFont> = OnceLock::new();
    let (cell, bytes) = if bold { (&BOLD, BOLD_BYTES) } else { (&REGULAR, REGULAR_BYTES) };
    cell.get_or_init(|| ParsedFont::from_bytes(bytes, 0, &mut Vec::new()).expect("the embedded font is a valid TrueType font"))
}

/// The regular weight, for a document made by [`document`].
pub(crate) fn regular() -> PdfFontHandle {
    PdfFontHandle::External(FontId(REGULAR_ID.to_string()))
}

/// The bold weight, for a document made by [`document`].
pub(crate) fn bold() -> PdfFontHandle {
    PdfFontHandle::External(FontId(BOLD_ID.to_string()))
}

/// A new PDF document that knows both weights. A weight no text uses is left
/// out of the file when it is saved.
pub(crate) fn document(title: &str) -> PdfDocument {
    let mut doc = PdfDocument::new(title);
    doc.resources.fonts.map.insert(FontId(REGULAR_ID.to_string()), PdfFont::new(parsed(false).clone()));
    doc.resources.fonts.map.insert(FontId(BOLD_ID.to_string()), PdfFont::new(parsed(true).clone()));
    doc
}

/// A text as the sheet shows it: itself, as long as the font has its
/// characters. A character the font lacks would come out as an empty box, so
/// it is written as a question mark; a tab or a line end as a space.
pub(crate) fn shown(s: &str) -> String {
    let font = parsed(false);
    s.chars()
        .map(|c| match c {
            '\t' | '\n' | '\r' => ' ',
            c if font.lookup_glyph_index(c as u32).is_some_and(|glyph| glyph != 0) => c,
            _ => '?',
        })
        .collect()
}

/// The width in mm of a text at `size` points, as [`shown`] sets it.
pub(crate) fn width_mm(s: &str, size: f32, bold: bool) -> f32 {
    let font = parsed(bold);
    let units: u32 = shown(s)
        .chars()
        .filter_map(|c| font.lookup_glyph_index(c as u32))
        .map(|glyph| u32::from(font.get_horizontal_advance(glyph)))
        .sum();
    units as f32 / f32::from(font.pdf_font_metrics.units_per_em) * size * 25.4 / 72.0
}

/// The text of pages of a saved PDF, a line for each text. (lopdf's own
/// `extract_text` does not read the table of characters as printpdf writes it.)
#[cfg(test)]
pub(crate) fn page_text(doc: &lopdf::Document, page_numbers: &[u32]) -> String {
    page_numbers.iter().flat_map(|number| texts_at(doc, *number)).map(|(text, _)| text + "\n").collect()
}

/// The texts of a page of a saved PDF, each with the point in pt where it
/// starts, read the way a PDF reader does: every glyph of the embedded font
/// through the table in the file that says which character it is.
#[cfg(test)]
pub(crate) fn texts_at(doc: &lopdf::Document, page_number: u32) -> Vec<(String, [f64; 2])> {
    use std::collections::BTreeMap;
    let mut texts = Vec::new();
    {
        let page = doc.get_pages()[&page_number];
        let fonts: BTreeMap<Vec<u8>, BTreeMap<u16, char>> = doc.get_page_fonts(page).unwrap().into_iter()
            .map(|(name, font)| {
                let table = font.get_deref(b"ToUnicode", doc).unwrap().as_stream().unwrap();
                let table = table.decompressed_content().unwrap_or_else(|_| table.content.clone());
                let mut characters = BTreeMap::new();
                let mut listing = false;
                for line in String::from_utf8_lossy(&table).lines() {
                    if line.ends_with("beginbfchar") || line == "endbfchar" {
                        listing = line != "endbfchar";
                    } else if listing {
                        let mut codes = line.split_whitespace().map(|code| u32::from_str_radix(code.trim_matches(['<', '>']), 16).unwrap());
                        let (glyph, character) = (codes.next().unwrap(), codes.next().unwrap());
                        characters.insert(glyph as u16, char::from_u32(character).unwrap());
                    }
                }
                (name, characters)
            })
            .collect();
        let content = lopdf::content::Content::decode(&doc.get_page_content(page).unwrap()).unwrap();
        let mut font = None;
        let mut cursor = [0.; 2];
        for operation in &content.operations {
            match operation.operator.as_str() {
                "Tf" => font = fonts.get(operation.operands[0].as_name().unwrap()),
                "Td" => cursor = [0, 1].map(|i| f64::from(operation.operands[i].as_float().unwrap())),
                "Tj" => {
                    let font = font.expect("a text in a font of the page");
                    let lopdf::Object::String(glyphs, _) = &operation.operands[0] else { panic!("a text is a string") };
                    texts.push((glyphs.chunks(2).map(|pair| font[&u16::from_be_bytes([pair[0], pair[1]])]).collect(), cursor));
                }
                "TJ" => panic!("the sheets write a text whole"),
                _ => {}
            }
        }
    }
    texts
}

#[cfg(test)]
mod tests {
    use super::*;
    use printpdf::{Mm, Op, PdfPage, PdfSaveOptions, Point, Pt, TextItem};

    #[test]
    fn the_font_has_the_letters_and_signs_of_every_language() {
        for text in [
            "Spouwlat 38 × 100, René – geïsoleerd, € 12,50 m², 45°",
            "Dämmung außen, Türblatt Öl, Größe",
            "iç çıta üstte, Şekil ığ İ, Boşluk çıtası, ÇĞİÖŞÜ çğıöşü",
            "Määttä, señal ¿cómo? niño, Łódź, Ø 12 ≤ 14 ≥ 10 ± 0,5 → λ ψ Δ",
        ] {
            assert_eq!(shown(text), text);
        }
        // what the font lacks is said, not shown as an empty box
        assert_eq!(shown("a\tb 漢"), "a b ?");
        assert!(!REGULAR_BYTES.is_empty() && REGULAR_BYTES.len() < 40_000 && BOLD_BYTES.len() < 40_000, "the PDFs carry these whole");
    }

    #[test]
    fn a_text_is_measured_by_the_font() {
        // Inter: a zero is 1292 of 2048 units wide in regular, and wider in bold
        let zero = width_mm("0", 10., false);
        assert!((zero - 1292. / 2048. * 10. * 25.4 / 72.).abs() < 0.001, "{zero}");
        assert!((width_mm("1000", 7., false) - width_mm("1", 7., false) - 3. * width_mm("0", 7., false)).abs() < 0.001);
        assert!(width_mm("K11", 8., true) > width_mm("K11", 8., false));
        assert_eq!(width_mm("", 8., false), 0.);
    }

    /// The saved PDF carries the font, and its text reads back as it was
    /// written: no character is folded to ASCII or split in two.
    #[test]
    fn a_saved_pdf_reads_back_with_its_accents_and_signs() {
        let line = "Dämmung 38 × 100 – çıta İğş € 45° m²";
        let mut doc = document("Proef");
        doc.with_pages(vec![PdfPage::new(Mm(210.), Mm(297.), vec![
            Op::StartTextSection,
            Op::SetFont { font: regular(), size: Pt(10.) },
            Op::SetTextCursor { pos: Point { x: Mm(20.).into(), y: Mm(200.).into() } },
            Op::ShowText { items: vec![TextItem::Text(shown(line))] },
            Op::EndTextSection,
        ])]);
        let bytes = doc.save(&PdfSaveOptions::default(), &mut Vec::new());
        // only the weight that is used is in the file
        assert!(bytes.len() < REGULAR_BYTES.len() + 8_000, "{}", bytes.len());
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let text = page_text(&pdf, &[1]);
        assert_eq!(text, format!("{line}\n"));
        // and the file says how wide each glyph is, so a reader spaces the text as it was measured
        assert!(String::from_utf8_lossy(&bytes).contains("/FontFile2"));
    }
}
