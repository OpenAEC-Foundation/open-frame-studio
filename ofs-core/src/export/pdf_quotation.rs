use printpdf::*;
use crate::kozijn::Project;
use crate::pricing::QuotationPrice;

pub struct CompanyInfo {
    pub name: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub kvk: String,
    pub btw_id: String,
}

fn font() -> PdfFontHandle { super::pdf_font::regular() }
fn font_bold() -> PdfFontHandle { super::pdf_font::bold() }

fn black() -> Color {
    Color::Rgb(Rgb { r: 0.0, g: 0.0, b: 0.0, icc_profile: None })
}

fn text(s: &str, size: f32, x: f32, y: f32, f: PdfFontHandle) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: black() },
        Op::StartTextSection,
        Op::SetFont { font: f, size: Pt(size) },
        Op::SetTextCursor { pos: Point { x: Mm(x).into(), y: Mm(y).into() } },
        Op::ShowText { items: vec![TextItem::Text(super::pdf_font::shown(s))] },
        Op::EndTextSection,
    ]
}

/// A line of the quotation: a mark, what it is, how many and the price of one.
pub struct QuotationLine {
    pub mark: String,
    pub description: String,
    pub quantity: usize,
    pub unit_price: f64,
}

/// The lines of a project at the given rates, one per mark.
pub fn quotation_lines(project: &Project, prices: &crate::calculation::PriceTable) -> Vec<QuotationLine> {
    crate::calculation::estimate_project(project, prices).into_iter().zip(&project.kozijnen)
        .map(|((estimate, quantity), k)| QuotationLine {
            mark: k.mark.clone(),
            description: format!("{}, {} x {} mm, {}", k.name, k.frame.outer_width.round(), k.frame.outer_height.round(),
                super::pdf::mat_label(&k.frame.material)),
            quantity,
            // whole cents, so that the amounts on the sheet add up
            unit_price: (estimate.total_cost * 100.0).round() / 100.0,
        })
        .collect()
}

/// An amount as it is written in Dutch: `€ 12.319,72`.
fn euro(amount: f64) -> String {
    let cents = (amount.abs() * 100.0).round() as u64;
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    let sign = if amount < 0.0 && cents > 0 { "-" } else { "" };
    format!("\u{20AC} {sign}{grouped},{:02}", cents % 100)
}

fn text_right(s: &str, size: f32, right: f32, y: f32, bold: bool) -> Vec<Op> {
    text(s, size, right - super::pdf_font::width_mm(s, size, bold), y, if bold { font_bold() } else { font() })
}

fn fitted(s: &str, width: f32) -> String {
    let fits = |t: &str| super::pdf_font::width_mm(t, 9.0, false) <= width;
    if fits(s) {
        return s.to_string();
    }
    let mut kept: Vec<char> = s.chars().collect();
    while kept.pop().is_some() {
        let short = kept.iter().collect::<String>() + "…";
        if fits(&short) {
            return short;
        }
    }
    String::new()
}

const LEFT: f32 = 20.0;
const RIGHT: f32 = 190.0;
const BOTTOM: f32 = 25.0;

pub fn generate_quotation_pdf(
    project: &Project,
    company: &CompanyInfo,
    lines: &[QuotationLine],
    quotation_price: &QuotationPrice,
    date: &str,
    terms: &str,
) -> Result<Vec<u8>, String> {
    let mut pages: Vec<Vec<Op>> = Vec::new();
    let mut ops: Vec<Op> = Vec::new();

    // Company header: only what is known
    let joined = |parts: &[(&str, &str)]| parts.iter().filter(|(_, v)| !v.trim().is_empty())
        .map(|(label, v)| format!("{label}{}", v.trim())).collect::<Vec<_>>().join(" | ");
    ops.extend(text(&company.name, 16.0, LEFT, 275.0, font_bold()));
    let mut y: f32 = 268.0;
    for line in [
        joined(&[("", &company.address)]),
        joined(&[("Tel: ", &company.phone), ("E-mail: ", &company.email)]),
        joined(&[("KvK: ", &company.kvk), ("BTW: ", &company.btw_id)]),
    ].iter().filter(|l| !l.is_empty()) {
        ops.extend(text(line, 8.5, LEFT, y, font()));
        y -= 5.0;
    }

    ops.extend(text("OFFERTE", 14.0, LEFT, 245.0, font_bold()));
    let info = &project.project_info;
    let number = if info.number.trim().is_empty() { String::new() } else { format!(" ({})", info.number) };
    y = 238.0;
    for line in [
        format!("Project: {}{number}", info.name),
        if info.client.trim().is_empty() { String::new() } else { format!("Klant: {}", info.client) },
        format!("Datum: {date}"),
    ].iter().filter(|l| !l.is_empty()) {
        ops.extend(text(line, 10.0, LEFT, y, font()));
        y -= 6.0;
    }

    let head = |ops: &mut Vec<Op>, y: f32| {
        ops.extend(text("Merk", 9.0, LEFT, y, font_bold()));
        ops.extend(text("Omschrijving", 9.0, 42.0, y, font_bold()));
        ops.extend(text_right("Aantal", 9.0, 142.0, y, true));
        ops.extend(text_right("Per stuk", 9.0, 166.0, y, true));
        ops.extend(text_right("Bedrag", 9.0, RIGHT, y, true));
    };
    y = 215.0;
    head(&mut ops, y);
    y -= 6.0;
    for line in lines {
        if y < BOTTOM {
            pages.push(std::mem::take(&mut ops));
            y = 275.0;
            head(&mut ops, y);
            y -= 6.0;
        }
        ops.extend(text(&fitted(&line.mark, 21.0), 9.0, LEFT, y, font()));
        ops.extend(text(&fitted(&line.description, 85.0), 9.0, 42.0, y, font()));
        ops.extend(text_right(&line.quantity.to_string(), 9.0, 142.0, y, false));
        ops.extend(text_right(&euro(line.unit_price), 9.0, 166.0, y, false));
        ops.extend(text_right(&euro(line.unit_price * line.quantity as f64), 9.0, RIGHT, y, false));
        y -= 5.0;
    }

    // The totals and the terms stay together
    let reversed = project.pricing_config.as_ref().is_some_and(|p| p.btw_verlegd);
    let mut totals = vec![("Subtotaal".to_string(), euro(quotation_price.subtotal))];
    for (label, amount) in [("Korting", -quotation_price.discount_amount), ("Transport", quotation_price.transport), ("Montage", quotation_price.montage)] {
        if amount != 0.0 {
            totals.push((label.into(), euro(amount)));
        }
    }
    totals.push(("Btw".into(), if reversed { "verlegd".into() } else { euro(quotation_price.btw_amount) }));
    let terms: Vec<&str> = terms.lines().collect();
    if y - 5.0 - 5.0 * totals.len() as f32 - 26.0 - 4.0 * (terms.len() as f32) < BOTTOM - 8.0 {
        pages.push(std::mem::take(&mut ops));
        y = 280.0;
    }
    y -= 5.0;
    for (label, amount) in &totals {
        ops.extend(text(label, 9.0, 130.0, y, font()));
        ops.extend(text_right(amount, 9.0, RIGHT, y, false));
        y -= 5.0;
    }
    y -= 1.0;
    ops.extend(text(if reversed { "TOTAAL" } else { "TOTAAL INCL. BTW" }, 11.0, 115.0, y, font_bold()));
    ops.extend(text_right(&euro(quotation_price.total_incl_btw), 11.0, RIGHT, y, true));
    y -= 15.0;
    ops.extend(text("Voorwaarden:", 9.0, LEFT, y, font_bold()));
    y -= 5.0;
    for line in terms {
        ops.extend(text(line, 8.0, LEFT, y, font()));
        y -= 4.0;
    }
    pages.push(ops);

    let mut doc = super::pdf_font::document(&format!("Offerte - {}", info.name));
    let count = pages.len();
    for (i, mut ops) in pages.into_iter().enumerate() {
        if count > 1 {
            ops.extend(text_right(&format!("blad {} van {count}", i + 1), 8.0, RIGHT, 12.0, false));
        }
        doc.pages.push(PdfPage::new(Mm(210.0), Mm(297.0), ops));
    }
    Ok(doc.save(&PdfSaveOptions::default(), &mut Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;

    #[test]
    fn every_frame_of_a_mark_counts_and_long_lists_go_on_a_next_sheet() {
        assert_eq!(euro(12319.72), "€ 12.319,72");
        assert_eq!(euro(-0.5), "€ -0,50");
        assert_eq!(euro(999.999), "€ 1.000,00");
        let mut project = Project::new("Offerte", "O1");
        for i in 0..70 {
            project.kozijnen.push(Kozijn::new("Kozijn", &format!("K{i:02}"), 900., 1400.));
        }
        project.kozijnen[0].studio["ifcInstances"] = serde_json::json!([{}, {}, {}]);
        let lines = quotation_lines(&project, &Default::default());
        assert_eq!((lines[0].quantity, lines[1].quantity), (3, 1));
        let subtotal: f64 = lines.iter().map(|l| l.unit_price * l.quantity as f64).sum();
        assert!((subtotal - 72. * lines[1].unit_price).abs() < 1e-6);
        let price = crate::pricing::PricingConfig { btw_percentage: 21., ..Default::default() }.calculate(subtotal);
        let company = CompanyInfo { name: "Proef".into(), address: String::new(), phone: String::new(), email: String::new(), kvk: String::new(), btw_id: String::new() };
        let bytes = generate_quotation_pdf(&project, &company, &lines, &price, "22-12-2026", "Een\nTwee").unwrap();
        let pdf = lopdf_pages(&bytes);
        assert!((2..=3).contains(&pdf), "{pdf}");
    }

    fn lopdf_pages(bytes: &[u8]) -> usize {
        String::from_utf8_lossy(bytes).matches("/MediaBox").count()
    }
}
