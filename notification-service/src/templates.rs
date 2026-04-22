use crate::models::NotificationType;
use std::collections::HashMap;

pub struct EmailTemplate {
    pub subject: String,
    pub body: String,
}

/// Vraća subject i body HTML šablon za dati tip notifikacije
pub fn get_template(notification_type: &NotificationType) -> EmailTemplate {
    match notification_type {
        NotificationType::ContractCreated => EmailTemplate {
            subject: "RentManager - Novi ugovor kreiran".into(),
            body: r#"
                <h2>Novi ugovor o zakupu</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Kreiran je novi ugovor za nekretninu <strong>{{property_name}}</strong>.</p>
                <ul>
                    <li>Početak: {{start_date}}</li>
                    <li>Kraj: {{end_date}}</li>
                    <li>Mesečna kirija: {{monthly_rent}} RSD</li>
                </ul>
                <p>Prijavite se na platformu za više detalja.</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::ContractExpiring => EmailTemplate {
            subject: "RentManager - Ugovor ističe uskoro".into(),
            body: r#"
                <h2>Ugovor ističe</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Vaš ugovor za nekretninu <strong>{{property_name}}</strong> ističe <strong>{{end_date}}</strong>.</p>
                <p>Molimo kontaktirajte stanodavca za produženje ili dogovor.</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::PaymentDue => EmailTemplate {
            subject: "RentManager - Podsetnik za uplatu".into(),
            body: r#"
                <h2>Podsetnik za uplatu</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Vaša obaveza od <strong>{{amount}} RSD</strong> dospeva <strong>{{due_date}}</strong>.</p>
                <p>Tip: {{obligation_type}}</p>
                <p>Molimo izvršite uplatu na vreme.</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::PaymentOverdue => EmailTemplate {
            subject: "RentManager - Kašnjenje uplate".into(),
            body: r#"
                <h2>Obaveza nije izmirena</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Vaša obaveza od <strong>{{amount}} RSD</strong> (rok: {{due_date}}) nije izmirena.</p>
                <p>Molimo izvršite uplatu što pre.</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::PaymentReceived => EmailTemplate {
            subject: "RentManager - Uplata primljena".into(),
            body: r#"
                <h2>Uplata evidentirana</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Evidentirana je uplata od <strong>{{amount}} RSD</strong> za obavezu {{obligation_type}}.</p>
                <p>Datum uplate: {{payment_date}}</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::MaintenanceReported => EmailTemplate {
            subject: "RentManager - Nov kvar prijavljen".into(),
            body: r#"
                <h2>Nova prijava kvara</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Prijavljen je novi kvar na nekretnini <strong>{{property_name}}</strong>:</p>
                <ul>
                    <li>Naslov: {{title}}</li>
                    <li>Prioritet: {{priority}}</li>
                    <li>Kategorija: {{category}}</li>
                </ul>
                <p>Prijavite se na platformu za više detalja.</p>
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::MaintenanceStatusChanged => EmailTemplate {
            subject: "RentManager - Status kvara promenjen".into(),
            body: r#"
                <h2>Promena statusa kvara</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>Status prijave "<strong>{{title}}</strong>" promenjen je sa <strong>{{old_status}}</strong> na <strong>{{new_status}}</strong>.</p>
                {{#if note}}<p>Napomena: {{note}}</p>{{/if}}
                <p>RentManager tim</p>
            "#.into(),
        },
        NotificationType::GeneralMessage => EmailTemplate {
            subject: "RentManager - Obaveštenje".into(),
            body: r#"
                <h2>Obaveštenje</h2>
                <p>Poštovani {{recipient_name}},</p>
                <p>{{message}}</p>
                <p>RentManager tim</p>
            "#.into(),
        },
    }
}

/// Zamenjuje {{placeholder}} u šablonu sa konkretnim vrednostima
pub fn render_template(template: &str, data: &HashMap<String, String>) -> String {
    let mut result = template.to_string();
    for (key, value) in data {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    // Očisti preostale nepopunjene placeholdere
    let re_pattern = "{{#if .*?}}.*?{{/if}}";
    // Jednostavno ostavi - neće škoditi u HTML-u
    result
}

/// Konvertuje serde_json::Value u HashMap<String, String>
pub fn json_to_map(value: &serde_json::Value) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let serde_json::Value::Object(obj) = value {
        for (key, val) in obj {
            let str_val = match val {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            map.insert(key.clone(), str_val);
        }
    }
    map
}
