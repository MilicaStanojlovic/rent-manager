use printpdf::*;
use std::io::BufWriter;

pub struct ContractPdfData {
    pub contract_id: String,
    pub landlord_name: String,
    pub tenant_name: String,
    pub property_name: String,
    pub property_address: String,
    pub property_city: String,
    pub start_date: String,
    pub end_date: String,
    pub monthly_rent: f64,
    pub deposit: f64,
    pub notes: Option<String>,
    pub created_at: String,
}

/// Generiše PDF ugovor i vraća bajtove
pub fn generate_contract_pdf(data: &ContractPdfData) -> Result<Vec<u8>, String> {
    let (doc, page1, layer1) = PdfDocument::new(
        &format!("Ugovor-{}", &data.contract_id[..8]),
        Mm(210.0),
        Mm(297.0),
        "Layer 1",
    );

    let font = doc.add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| format!("Font error: {}", e))?;
    let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| format!("Font error: {}", e))?;

    let current_layer = doc.get_page(page1).get_layer(layer1);

    let mut y = 270.0; // početna Y pozicija (od vrha)
    let left_margin = 25.0;

    // ─── Zaglavlje ───
    current_layer.use_text("UGOVOR O ZAKUPU NEPOKRETNOSTI", 18.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    // Horizontalna linija (pravougaonik)
    let line = Line {
        points: vec![
            (Point::new(Mm(left_margin), Mm(y)), false),
            (Point::new(Mm(185.0), Mm(y)), false),
        ],
        is_closed: false,
    };
    current_layer.set_outline_color(Color::Rgb(Rgb::new(0.2, 0.4, 0.8, None)));
    current_layer.set_outline_thickness(1.5);
    current_layer.add_line(line);
    y -= 12.0;

    // ─── Broj ugovora i datum ───
    // current_layer.use_text(
    //     &format!("Broj ugovora: {}", data.contract_id),
    //     9.0, Mm(left_margin), Mm(y), &font,
    // );
    //y -= 5.0;
    current_layer.use_text(
        &format!("Datum kreiranja: {}", data.created_at),
        9.0, Mm(left_margin), Mm(y), &font,
    );
    y -= 12.0;

    // ─── Ugovorne strane ───
    current_layer.use_text("UGOVORNE STRANE", 13.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    current_layer.use_text("Stanodavac (Zakupodavac):", 10.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 5.0;
    current_layer.use_text(&data.landlord_name, 10.0, Mm(left_margin + 5.0), Mm(y), &font);
    y -= 8.0;

    current_layer.use_text("Podstanar (Zakupac):", 10.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 5.0;
    current_layer.use_text(&data.tenant_name, 10.0, Mm(left_margin + 5.0), Mm(y), &font);
    y -= 12.0;

    // ─── Predmet ugovora ───
    current_layer.use_text("PREDMET UGOVORA", 13.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    current_layer.use_text("Nekretnina:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(&data.property_name, 10.0, Mm(left_margin + 35.0), Mm(y), &font);
    y -= 5.0;

    current_layer.use_text("Adresa:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(
        &format!("{}, {}", data.property_address, data.property_city),
        10.0, Mm(left_margin + 35.0), Mm(y), &font,
    );
    y -= 12.0;

    // ─── Trajanje ───
    current_layer.use_text("TRAJANJE ZAKUPA", 13.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    current_layer.use_text("Pocetak:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(&data.start_date, 10.0, Mm(left_margin + 35.0), Mm(y), &font);
    y -= 5.0;

    current_layer.use_text("Zavrsetak:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(&data.end_date, 10.0, Mm(left_margin + 35.0), Mm(y), &font);
    y -= 12.0;

    // ─── Finansijski uslovi ───
    current_layer.use_text("FINANSIJSKI USLOVI", 13.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    current_layer.use_text("Mesecna kirija:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(
        &format!("{:.2} RSD", data.monthly_rent),
        10.0, Mm(left_margin + 40.0), Mm(y), &font,
    );
    y -= 5.0;

    current_layer.use_text("Depozit:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text(
        &format!("{:.2} RSD", data.deposit),
        10.0, Mm(left_margin + 40.0), Mm(y), &font,
    );
    y -= 12.0;

    // ─── Opšti uslovi ───
    current_layer.use_text("OPSTI USLOVI", 13.0, Mm(left_margin), Mm(y), &font_bold);
    y -= 8.0;

    let terms = vec![
        "1. Zakupac se obavezuje da ce placati zakupninu u ugovorenom roku.",
        "2. Zakupac ce nekretninu koristiti iskljucivo u dogovorene svrhe.",
        "3. Zakupac je duzan da prijavi svaki kvar ili ostecenje u roku od 24h.",
        "4. Zakupodavac se obavezuje da ce odrzavati nekretninu u funkcionalnom stanju.",
        "5. Ugovor se moze raskinuti uz obostrani pristanak ili u skladu sa zakonom.",
        "6. Depozit se vraca po isteku ugovora, umanjen za eventualna ostecenja.",
    ];

    for term in &terms {
        current_layer.use_text(*term, 9.0, Mm(left_margin), Mm(y), &font);
        y -= 5.0;
    }

    // ─── Napomena ───
    if let Some(ref notes) = data.notes {
        y -= 5.0;
        current_layer.use_text("Napomena:", 10.0, Mm(left_margin), Mm(y), &font_bold);
        y -= 5.0;
        current_layer.use_text(notes, 9.0, Mm(left_margin + 5.0), Mm(y), &font);
        y -= 10.0;
    }

    y -= 10.0;

    // ─── Potpisi ───
    let line2 = Line {
        points: vec![
            (Point::new(Mm(left_margin), Mm(y)), false),
            (Point::new(Mm(185.0), Mm(y)), false),
        ],
        is_closed: false,
    };
    current_layer.set_outline_color(Color::Rgb(Rgb::new(0.7, 0.7, 0.7, None)));
    current_layer.set_outline_thickness(0.5);
    current_layer.add_line(line2);
    y -= 10.0;

    current_layer.use_text("Zakupodavac:", 10.0, Mm(left_margin), Mm(y), &font_bold);
    current_layer.use_text("Zakupac:", 10.0, Mm(110.0), Mm(y), &font_bold);
    y -= 15.0;

    // Linije za potpis
    current_layer.use_text("_________________________", 10.0, Mm(left_margin), Mm(y), &font);
    current_layer.use_text("_________________________", 10.0, Mm(110.0), Mm(y), &font);
    y -= 5.0;
    current_layer.use_text(&data.landlord_name, 9.0, Mm(left_margin), Mm(y), &font);
    current_layer.use_text(&data.tenant_name, 9.0, Mm(110.0), Mm(y), &font);

    // ─── Footer ───
    current_layer.use_text(
        "Generisano putem RentManager platforme",
        7.0, Mm(65.0), Mm(10.0), &font,
    );

    // Serialize to bytes
    let mut buf = BufWriter::new(Vec::new());
    doc.save(&mut buf).map_err(|e| format!("PDF save error: {}", e))?;
    let bytes = buf.into_inner().map_err(|e| format!("Buffer error: {}", e))?;

    Ok(bytes)
}
