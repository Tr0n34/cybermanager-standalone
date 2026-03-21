use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::application::views::invoices::{InvoiceDetailView, InvoiceLineView};

const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;
const PAGE_MARGIN: f32 = 48.0;

pub fn render_invoice_pdf(invoice: &InvoiceDetailView) -> Result<PathBuf, String> {
    let output_dir = std::env::temp_dir().join("cybermanager").join("invoices");
    fs::create_dir_all(&output_dir)
        .map_err(|error| format!("Creation du dossier PDF facture impossible: {error}"))?;

    let file_path = output_dir.join(format!("{}.pdf", sanitize_file_name(&invoice.number)));
    let pdf_bytes = build_invoice_pdf(invoice);

    fs::write(&file_path, pdf_bytes)
        .map_err(|error| format!("Ecriture du PDF facture impossible: {error}"))?;

    Ok(file_path)
}

pub fn open_pdf(path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", path.to_string_lossy().as_ref()])
            .spawn()
            .map_err(|error| format!("Ouverture du PDF facture impossible: {error}"))?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|error| format!("Ouverture du PDF facture impossible: {error}"))?;
        return Ok(());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|error| format!("Ouverture du PDF facture impossible: {error}"))?;
        return Ok(());
    }

    #[allow(unreachable_code)]
    Err("Ouverture du PDF facture non supportee sur cette plateforme.".to_string())
}

fn build_invoice_pdf(invoice: &InvoiceDetailView) -> Vec<u8> {
    let mut content = PdfContent::new();

    draw_header(&mut content, invoice);
    draw_parties(&mut content, invoice);
    draw_lines_table(&mut content, invoice);
    draw_totals(&mut content, invoice);
    draw_footer(&mut content);

    build_pdf_document(content.finish())
}

fn draw_header(content: &mut PdfContent, invoice: &InvoiceDetailView) {
    content.set_fill_rgb(0.18, 0.18, 0.20);
    content.rectangle_fill(0.0, 770.0, PAGE_WIDTH, 72.0);

    content.text(56.0, 720.0, 34.0, Font::Bold, "FACTURE");
    content.text(56.0, 698.0, 10.0, Font::Regular, "Document fiscal");

    let header_right_x = 380.0;
    content.text(
        header_right_x,
        726.0,
        10.0,
        Font::Bold,
        &format!("DATE : {}", invoice.issued_at),
    );
    content.text(
        header_right_x,
        706.0,
        10.0,
        Font::Bold,
        &format!("FACTURE No : {}", invoice.number),
    );
    content.text(
        header_right_x,
        686.0,
        10.0,
        Font::Regular,
        &format!("STATUT : {}", invoice.status),
    );

    content.set_stroke_rgb(0.75, 0.77, 0.80);
    content.line(PAGE_MARGIN, 668.0, PAGE_WIDTH - PAGE_MARGIN, 668.0);
}

fn draw_parties(content: &mut PdfContent, invoice: &InvoiceDetailView) {
    let issuer_x = PAGE_MARGIN;
    let recipient_x = 360.0;
    let title_y = 646.0;

    content.text(issuer_x, title_y, 10.0, Font::Bold, "EMETTEUR :");
    content.text(recipient_x, title_y, 10.0, Font::Bold, "DESTINATAIRE :");

    let issuer_lines = vec![
        invoice.issuer.legal_name.clone(),
        format!("RCCM / SIRET : {}", invoice.issuer.registration_number),
        format!("Identifiant fiscal : {}", invoice.issuer.tax_identifier),
        format!("Telephone : {}", invoice.issuer.phone),
        format!("Email : {}", invoice.issuer.email),
        format!("Adresse : {}", invoice.issuer.address),
    ];
    let recipient_lines = vec![
        invoice.recipient.name.clone(),
        format!("Email : {}", invoice.recipient.email),
        format!("Adresse : {}", invoice.recipient.address),
    ];

    draw_multiline_text(content, issuer_x, 626.0, 10.0, &issuer_lines);
    draw_multiline_text(content, recipient_x, 626.0, 10.0, &recipient_lines);
}

fn draw_lines_table(content: &mut PdfContent, invoice: &InvoiceDetailView) {
    let table_top = 514.0;
    let row_height = 28.0;
    let x_description = PAGE_MARGIN;
    let x_unit_ht = 285.0;
    let x_quantity = 375.0;
    let x_vat = 445.0;
    let x_total = 515.0;

    content.text(x_description, table_top, 10.0, Font::Bold, "Description");
    content.text(x_unit_ht, table_top, 10.0, Font::Bold, "Prix HT");
    content.text(x_quantity, table_top, 10.0, Font::Bold, "Quantite");
    content.text(x_vat, table_top, 10.0, Font::Bold, "TVA");
    content.text(x_total, table_top, 10.0, Font::Bold, "Total");
    content.set_stroke_rgb(0.68, 0.71, 0.75);
    content.line(PAGE_MARGIN, table_top - 10.0, PAGE_WIDTH - PAGE_MARGIN, table_top - 10.0);

    let max_rows = invoice.lines.len().min(9);
    for (index, line) in invoice.lines.iter().take(max_rows).enumerate() {
        let row_top = table_top - 26.0 - (index as f32 * row_height);
        draw_invoice_line(content, line, row_top, x_description, x_unit_ht, x_quantity, x_vat, x_total);
        content.line(PAGE_MARGIN, row_top - 10.0, PAGE_WIDTH - PAGE_MARGIN, row_top - 10.0);
    }

    if invoice.lines.len() > max_rows {
        let note_y = table_top - 26.0 - (max_rows as f32 * row_height);
        content.text(
            x_description,
            note_y,
            9.0,
            Font::Regular,
            &format!("{} ligne(s) supplementaire(s) non affichee(s) sur cette vue PDF.", invoice.lines.len() - max_rows),
        );
    }
}

fn draw_invoice_line(
    content: &mut PdfContent,
    line: &InvoiceLineView,
    row_top: f32,
    x_description: f32,
    x_unit_ht: f32,
    x_quantity: f32,
    x_vat: f32,
    x_total: f32,
) {
    let description = truncate_text(&line.label, 42);
    content.text(x_description, row_top, 10.0, Font::Regular, &description);
    content.text(x_unit_ht, row_top, 10.0, Font::Regular, &eur_label(line.unit_price_ht_cents));
    content.text(x_quantity, row_top, 10.0, Font::Regular, &line.quantity.to_string());
    content.text(x_vat, row_top, 10.0, Font::Regular, &eur_label(line.vat_cents));
    content.text(x_total, row_top, 10.0, Font::Bold, &eur_label(line.total_cents));
}

fn draw_totals(content: &mut PdfContent, invoice: &InvoiceDetailView) {
    let notes_x = PAGE_MARGIN;
    let notes_y = 198.0;
    let summary_x = 366.0;

    content.text(notes_x, notes_y + 60.0, 11.0, Font::Bold, "REGLEMENT :");
    content.text(notes_x, notes_y + 38.0, 10.0, Font::Bold, "Paiement en caisse");
    content.text(notes_x, notes_y + 22.0, 9.0, Font::Regular, "Conditions de reglement et informations client");
    content.text(notes_x, notes_y + 8.0, 9.0, Font::Regular, "a completer selon le contexte de vente.");

    content.text(summary_x, notes_y + 54.0, 12.0, Font::Bold, "TOTAL HT :");
    content.text(510.0, notes_y + 54.0, 12.0, Font::Bold, &eur_label(invoice.total_ht_cents));
    content.text(summary_x, notes_y + 30.0, 12.0, Font::Bold, "TVA :");
    content.text(510.0, notes_y + 30.0, 12.0, Font::Bold, &eur_label(invoice.total_vat_cents));
    content.text(summary_x, notes_y + 6.0, 14.0, Font::Bold, "TOTAL TTC :");
    content.text(500.0, notes_y + 6.0, 14.0, Font::Bold, &eur_label(invoice.total_cents));
}

fn draw_footer(content: &mut PdfContent) {
    content.set_fill_rgb(0.83, 0.91, 0.92);
    content.rectangle_fill(0.0, 0.0, PAGE_WIDTH, 34.0);
    content.text(PAGE_MARGIN, 18.0, 9.0, Font::Regular, "CyberManager - facture generee depuis l'application desktop");
}

fn draw_multiline_text(content: &mut PdfContent, x: f32, start_y: f32, font_size: f32, lines: &[String]) {
    let mut current_y = start_y;
    for line in lines.iter().filter(|line| !line.trim().is_empty()) {
        for wrapped_line in wrap_text(line, 34) {
            content.text(x, current_y, font_size, Font::Regular, &wrapped_line);
            current_y -= 14.0;
        }
    }
}

fn truncate_text(value: &str, max_chars: usize) -> String {
    let mut result = String::new();
    for (index, character) in value.chars().enumerate() {
        if index >= max_chars {
            result.push_str("...");
            break;
        }
        result.push(character);
    }
    result
}

fn wrap_text(value: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in value.split_whitespace() {
        let next_len = if current.is_empty() {
            word.len()
        } else {
            current.len() + 1 + word.len()
        };

        if next_len > max_chars && !current.is_empty() {
            lines.push(current);
            current = word.to_string();
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

fn eur_label(value_cents: u64) -> String {
    format!("{:.2} EUR", value_cents as f64 / 100.0)
}

fn build_pdf_document(content: String) -> Vec<u8> {
    let stream_len = content.len();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>"
        ),
        format!("<< /Length {} >>\nstream\n{}endstream", stream_len, content),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_string(),
    ];

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n");

    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", index + 1, object).as_bytes());
    }

    let xref_start = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_start
        )
        .as_bytes(),
    );

    pdf
}

#[derive(Clone, Copy)]
enum Font {
    Regular,
    Bold,
}

impl Font {
    fn resource_name(self) -> &'static str {
        match self {
            Self::Regular => "F1",
            Self::Bold => "F2",
        }
    }
}

struct PdfContent {
    commands: String,
}

impl PdfContent {
    fn new() -> Self {
        Self {
            commands: String::new(),
        }
    }

    fn finish(self) -> String {
        self.commands
    }

    fn set_fill_rgb(&mut self, red: f32, green: f32, blue: f32) {
        self.commands.push_str(&format!("{red:.3} {green:.3} {blue:.3} rg\n"));
    }

    fn set_stroke_rgb(&mut self, red: f32, green: f32, blue: f32) {
        self.commands.push_str(&format!("{red:.3} {green:.3} {blue:.3} RG\n"));
    }

    fn rectangle_fill(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.commands
            .push_str(&format!("{x:.2} {y:.2} {width:.2} {height:.2} re f\n"));
    }

    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.commands
            .push_str(&format!("{x1:.2} {y1:.2} m\n{x2:.2} {y2:.2} l\nS\n"));
    }

    fn text(&mut self, x: f32, y: f32, size: f32, font: Font, value: &str) {
        self.commands.push_str("BT\n");
        self.commands
            .push_str(&format!("/{0} {1:.2} Tf\n", font.resource_name(), size));
        self.commands
            .push_str(&format!("1 0 0 1 {x:.2} {y:.2} Tm\n({}) Tj\n", escape_pdf_text(value)));
        self.commands.push_str("ET\n");
    }
}

fn escape_pdf_text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

fn sanitize_file_name(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' => character,
            _ => '_',
        })
        .collect()
}
