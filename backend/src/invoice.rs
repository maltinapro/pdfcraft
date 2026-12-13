//! Input model and validation for `/v1/invoices`.
//!
//! Accepts the same JSON as the app's config export (`settings` + `invoice`),
//! validates it strictly (whitelisted values, length limits) and escapes all
//! text so it can be placed into Typst string literals. This is the only
//! validation layer: the frontend sends its raw form values.

use crate::postage::{self, Postage};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use utoipa::ToSchema;

pub const FONTS: &[&str] = &[
    "Liberation Sans",
    "Carlito",
    "Open Sans",
    "Roboto",
    "Lato",
    "DejaVu Sans",
    "Liberation Serif",
    "Libertinus Serif",
    "New Computer Modern",
    "DejaVu Sans Mono",
];
pub(crate) const LOCALES: &[&str] = &["de-de", "en-de"];
pub(crate) const UNITS: &[&str] = &[
    "pcs", "h", "d", "mo", "y", "flat", "kg", "m", "km", "m2", "l",
];
pub(crate) const PROFILES: &[&str] = &["en16931", "xrechnung"];
pub(crate) const DESIGNS: &[&str] = &["classic", "modern-minimal", "contrast"];
pub(crate) const FOOTER_MODES: &[&str] = &["free", "structured"];
pub(crate) const TAX_RATES: &[i64] = &[19, 7, 0];
/// `regular`: VAT per item; `small-business`: no VAT on the whole document (§ 19 UStG).
pub(crate) const VAT_SCHEMES: &[&str] = &["regular", "small-business"];
/// VAT treatment of an item: `standard` (19 / 7 %), `exempt` (§ 4 UStG), `reverse-charge` (§ 13b UStG),
/// `intra-community` (§ 4 Nr. 1b with § 6a UStG, category K) or `export` (§ 4 Nr. 1a with § 6 UStG, category G).
pub(crate) const TAX_CATEGORIES: &[&str] = &[
    "standard",
    "exempt",
    "reverse-charge",
    "intra-community",
    "export",
];
/// The member states of the EU (ISO 3166-1 alpha-2, Greece as `GR`): an intra-community supply goes
/// to one of them, other than Germany.
pub(crate) const EU_COUNTRIES: &[&str] = &[
    "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV",
    "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE",
];
/// VAT exemption reason codes (BT-121, CEF code list VATEX) that fit tax category E for a seller in
/// Germany: the exemption articles of Directive 2006/112/EC. The codes of the other categories
/// (`VATEX-EU-AE`, `-G`, `-IC`, `-O`), the acquisition codes and the national French and Spanish codes
/// are left out on purpose.
pub(crate) const VATEX_EXEMPT_CODES: &[&str] = &[
    "VATEX-EU-79-C",
    "VATEX-EU-132",
    "VATEX-EU-132-1A",
    "VATEX-EU-132-1B",
    "VATEX-EU-132-1C",
    "VATEX-EU-132-1D",
    "VATEX-EU-132-1E",
    "VATEX-EU-132-1F",
    "VATEX-EU-132-1G",
    "VATEX-EU-132-1H",
    "VATEX-EU-132-1I",
    "VATEX-EU-132-1J",
    "VATEX-EU-132-1K",
    "VATEX-EU-132-1L",
    "VATEX-EU-132-1M",
    "VATEX-EU-132-1N",
    "VATEX-EU-132-1O",
    "VATEX-EU-132-1P",
    "VATEX-EU-132-1Q",
    "VATEX-EU-135-1",
    "VATEX-EU-143",
    "VATEX-EU-143-1A",
    "VATEX-EU-143-1B",
    "VATEX-EU-143-1C",
    "VATEX-EU-143-1D",
    "VATEX-EU-143-1E",
    "VATEX-EU-143-1F",
    "VATEX-EU-143-1FA",
    "VATEX-EU-143-1G",
    "VATEX-EU-143-1H",
    "VATEX-EU-143-1I",
    "VATEX-EU-143-1J",
    "VATEX-EU-143-1K",
    "VATEX-EU-143-1L",
    "VATEX-EU-144",
    "VATEX-EU-146-1E",
    "VATEX-EU-148",
    "VATEX-EU-148-A",
    "VATEX-EU-148-B",
    "VATEX-EU-148-C",
    "VATEX-EU-148-D",
    "VATEX-EU-148-E",
    "VATEX-EU-148-F",
    "VATEX-EU-148-G",
    "VATEX-EU-151",
    "VATEX-EU-151-1A",
    "VATEX-EU-151-1AA",
    "VATEX-EU-151-1B",
    "VATEX-EU-151-1C",
    "VATEX-EU-151-1D",
    "VATEX-EU-151-1E",
    "VATEX-EU-153",
    "VATEX-EU-159",
    "VATEX-EU-309",
];
/// Default VAT notes in the document language, used when the request leaves a note out.
/// The § 13b note follows § 14a Abs. 5 UStG, the § 19 note § 34a Nr. 5 UStDV.
pub(crate) struct VatNotes {
    pub exemption: &'static str,
    pub reverse_charge: &'static str,
    pub intra_community: &'static str,
    pub export: &'static str,
    pub small_business: &'static str,
}
pub(crate) const VAT_NOTES_DE: VatNotes = VatNotes {
    exemption: "Steuerfrei nach § 4 UStG",
    reverse_charge: "Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)",
    intra_community: "Steuerfreie innergemeinschaftliche Lieferung (§ 4 Nr. 1b i. V. m. § 6a UStG)",
    export: "Steuerfreie Ausfuhrlieferung (§ 4 Nr. 1a i. V. m. § 6 UStG)",
    small_business: "Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).",
};
pub(crate) const VAT_NOTES_EN: VatNotes = VatNotes {
    exemption: "VAT exempt under § 4 UStG",
    reverse_charge: "Reverse charge: the recipient is liable for the VAT (§ 13b UStG)",
    intra_community: "Tax-exempt intra-community supply (§ 4 No. 1b in conjunction with § 6a UStG)",
    export: "Tax-exempt export supply (§ 4 No. 1a in conjunction with § 6 UStG)",
    small_business: "This supply is exempt from VAT under the small business scheme (§ 19 UStG).",
};

/// The default VAT notes for the document language (`settings.locale`).
pub(crate) fn default_vat_notes(s: &Settings) -> &'static VatNotes {
    if s.locale.as_deref() == Some("en-de") {
        &VAT_NOTES_EN
    } else {
        &VAT_NOTES_DE
    }
}

const MAX_NUMBER: f64 = 1e9;
pub(crate) const MAX_ITEMS: usize = 500;
pub(crate) const MAX_SHORT: usize = 200;
pub(crate) const MAX_LONG: usize = 2000;

/// Plain text of at most 200 characters; do not escape it, the server does.
#[derive(Deserialize, Serialize, Default, ToSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct Sender {
    #[schema(required = true, max_length = 200)]
    pub name: String,
    #[schema(required = true, max_length = 200)]
    pub address: String,
    #[schema(required = true, max_length = 200)]
    pub city: String,
    #[schema(max_length = 200)]
    pub tax_nr: String,
    #[schema(max_length = 200)]
    pub vat_id: String,
    #[schema(max_length = 200)]
    pub email: String,
    #[schema(max_length = 200)]
    pub phone: String,
    #[schema(max_length = 200)]
    pub contact_name: String,
    /// Legal form, for example `GmbH`. Printed in the structured footer (`settings.footerMode`).
    #[schema(max_length = 200)]
    pub legal_form: String,
    /// Registered office (Sitz), for example `Berlin`. Printed in the structured footer.
    #[schema(max_length = 200)]
    pub registered_office: String,
    /// Register court, for example `Amtsgericht Berlin (Charlottenburg)`. Printed in the structured footer.
    #[schema(max_length = 200)]
    pub register_court: String,
    /// Register number, for example `HRB 123456 B`. Printed in the structured footer.
    #[schema(max_length = 200)]
    pub register_number: String,
    /// Managing directors or board members, comma separated. Printed in the structured footer.
    #[schema(max_length = 200)]
    pub managing_directors: String,
    /// Chair of the supervisory board (optional). Printed in the structured footer.
    #[schema(max_length = 200)]
    pub supervisory_board_chair: String,
}

#[derive(Deserialize, Serialize, Default, ToSchema)]
#[serde(default)]
pub struct Bank {
    #[schema(max_length = 200)]
    pub name: String,
    #[schema(max_length = 200)]
    pub iban: String,
    #[schema(max_length = 200)]
    pub bic: String,
}

/// An uploaded file (logo or signature), base64 encoded.
#[derive(Deserialize, Serialize, ToSchema)]
#[schema(as = Image)]
pub struct Logo {
    /// The file, base64 encoded (at most 1 MB decoded for a logo, 300 KB for a signature).
    #[schema(required = true)]
    base64: String,
}

/// Sender and design, shared by all documents of a request. This is the structure the configurator
/// exports; unknown fields (for example `schemaVersion`) are ignored.
#[derive(Deserialize, Serialize, Default, ToSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Logo printed in the letterhead (PNG, JPEG or SVG).
    pub logo: Option<Logo>,
    /// Handwritten signature printed below the closing text: PNG, JPEG, SVG or PDF (detected by content,
    /// at most 300 KB decoded). It is an image, not a cryptographic signature.
    pub signature: Option<Logo>,
    #[schema(required = true)]
    pub sender: Sender,
    /// Color as `#rrggbb`.
    #[schema(default = "#1d4ed8", pattern = "^#[0-9a-fA-F]{6}$")]
    pub accent_color: Option<String>,
    /// One of the fonts offered by the configurator.
    #[schema(default = "Liberation Sans")]
    pub font: Option<String>,
    /// Language of the document texts.
    #[schema(default = "de-de")]
    pub locale: Option<String>,
    /// Free footer text. Ignored when `footerMode` is `structured`.
    #[schema(max_length = 2000)]
    pub footer: String,
    /// `free` (default) prints `footer`; `structured` replaces it with columns built from the sender data:
    /// contact, legal details (legal form, registered office, register court and number, managing
    /// directors, chair of the supervisory board), bank and tax data. Empty details are left out.
    #[schema(default = "free")]
    pub footer_mode: Option<String>,
    /// Text above the items.
    #[schema(max_length = 2000)]
    pub intro: String,
    /// Text below the totals.
    #[schema(max_length = 2000)]
    pub closing: String,
    /// Payment term in days (whole number from 0 to 365).
    #[schema(value_type = Option<i64>, default = 14, minimum = 0, maximum = 365)]
    pub payment_days: Option<f64>,
    /// Note printed and sent in the e-invoice for `exempt` items (tax category E), e.g. the
    /// § 4 UStG provision that applies. The default depends on `locale`
    /// (`VAT exempt under § 4 UStG` for `en-de`).
    #[schema(default = "Steuerfrei nach § 4 UStG", max_length = 200)]
    pub exemption_reason: Option<String>,
    /// Optional VAT exemption reason code (BT-121) for `exempt` items, sent in the e-invoice
    /// next to the text. One of the Directive 2006/112/EC exemption codes of the VATEX list
    /// (for example `VATEX-EU-132-1G`); empty or omitted sends no code.
    pub exemption_reason_code: Option<String>,
    /// `regular` charges VAT per item. `small-business` (§ 19 UStG) charges no VAT on the
    /// whole document: the items' `taxRate`/`taxCategory` are ignored, every line is
    /// tax category E with `smallBusinessReason` as the exemption reason.
    #[schema(default = "regular")]
    pub vat_scheme: Option<String>,
    /// Note printed and sent in the e-invoice for `reverse-charge` items (tax category AE);
    /// required when such an item is present. The default depends on `locale`
    /// (`Reverse charge: the recipient is liable for the VAT (§ 13b UStG)` for `en-de`).
    #[schema(
        default = "Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)",
        max_length = 200
    )]
    pub reverse_charge_reason: Option<String>,
    /// Note printed and sent in the e-invoice for `intra-community` items (tax category K);
    /// required when such an item is present. The default depends on `locale`
    /// (`Tax-exempt intra-community supply (§ 4 No. 1b in conjunction with § 6a UStG)` for `en-de`).
    #[schema(
        default = "Steuerfreie innergemeinschaftliche Lieferung (§ 4 Nr. 1b i. V. m. § 6a UStG)",
        max_length = 200
    )]
    pub intra_community_reason: Option<String>,
    /// Note printed and sent in the e-invoice for `export` items (tax category G); required
    /// when such an item is present. The default depends on `locale`
    /// (`Tax-exempt export supply (§ 4 No. 1a in conjunction with § 6 UStG)` for `en-de`).
    #[schema(
        default = "Steuerfreie Ausfuhrlieferung (§ 4 Nr. 1a i. V. m. § 6 UStG)",
        max_length = 200
    )]
    pub export_reason: Option<String>,
    /// Note printed and sent in the e-invoice under the `small-business` scheme; required then.
    /// The default depends on `locale` (`This supply is exempt from VAT under the small
    /// business scheme (§ 19 UStG).` for `en-de`).
    #[schema(
        default = "Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).",
        max_length = 200
    )]
    pub small_business_reason: Option<String>,
    /// Optional VAT exemption reason code (BT-121) under the `small-business` scheme, same
    /// allowed values as `exemptionReasonCode`; empty or omitted sends no code. The VATEX list
    /// has no code that names § 19 UStG, so none is chosen by default.
    pub small_business_reason_code: Option<String>,
    pub bank: Bank,
    /// Attach the e-invoice XML to the PDF.
    #[schema(default = true)]
    pub zugferd: Option<bool>,
    /// `en16931` attaches `factur-x.xml` (ZUGFeRD / Factur-X), `xrechnung` attaches `xrechnung.xml`.
    #[schema(default = "en16931")]
    pub einvoice_profile: Option<String>,
    /// Document layout.
    #[schema(default = "classic")]
    pub design: Option<String>,
}

#[derive(Deserialize, Serialize, Default, Clone, ToSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipient {
    #[schema(required = true, max_length = 200)]
    pub name: String,
    #[schema(required = true, max_length = 200)]
    pub address: String,
    #[schema(required = true, max_length = 200)]
    pub city: String,
    /// Used for credit notes and invoices (e-invoice).
    #[schema(max_length = 200)]
    pub vat_id: String,
    /// Used for credit notes and invoices (e-invoice).
    #[schema(max_length = 200)]
    pub email: String,
    /// Buyer reference (Leitweg-ID for public customers); required by XRechnung.
    #[schema(max_length = 200)]
    pub buyer_reference: String,
    /// Country of the recipient as ISO 3166-1 alpha-2 code (Greece `GR`); empty or omitted means
    /// `DE`. It is the buyer country (BT-55) of the e-invoice, printed below the city when it is
    /// not `DE`, and the delivery country (BT-80) of `intra-community` items, which must go to an
    /// EU member state other than Germany.
    #[schema(default = "DE", max_length = 2)]
    pub country: String,
}

#[derive(Deserialize, Serialize, Default, Clone, ToSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    #[schema(required = true, max_length = 2000)]
    pub description: String,
    /// Quantity (between -1e9 and 1e9).
    #[schema(required = true, minimum = -1e9, maximum = 1e9)]
    pub quantity: f64,
    /// Unit of the quantity: pieces, hour, day, month, year, flat rate, kg, m, km, m², litre.
    #[schema(default = "pcs")]
    pub unit: Option<String>,
    /// Net unit price in euro (between -1e9 and 1e9).
    #[schema(required = true, minimum = -1e9, maximum = 1e9)]
    pub price: f64,
    /// Tax rate in percent: 19 or 7 for `standard` items (default 19), 0 for `exempt`,
    /// `reverse-charge`, `intra-community` and `export` items (default 0).
    #[schema(value_type = Option<i64>, default = 19)]
    pub tax_rate: Option<f64>,
    /// VAT treatment: `standard`, `exempt` (§ 4 UStG, tax category E), `reverse-charge`
    /// (§ 13b UStG, tax category AE), `intra-community` (§ 4 Nr. 1b with § 6a UStG, tax category K)
    /// or `export` (§ 4 Nr. 1a with § 6 UStG, tax category G). Without it a rate of 0 % means
    /// `exempt`, any other rate `standard`. Ignored under `settings.vatScheme = small-business`.
    pub tax_category: Option<String>,
}

#[derive(Deserialize, Serialize, Default, ToSchema)]
#[serde(default, rename_all = "camelCase")]
pub struct Invoice {
    #[schema(required = true, max_length = 200)]
    pub number: String,
    /// Invoice date as `YYYY-MM-DD` (years 1970 to 2200).
    #[schema(required = true, format = Date)]
    pub date: String,
    /// Optional date of service (defaults to the invoice date).
    #[schema(format = Date)]
    pub service_date: Option<String>,
    /// Optional inclusive start of the service period; use together with `serviceDateTo`.
    #[schema(format = Date)]
    pub service_date_from: Option<String>,
    /// Optional inclusive end of the service period; use together with `serviceDateFrom`.
    #[schema(format = Date)]
    pub service_date_to: Option<String>,
    /// Optional override for the due date (otherwise derived from the payment term).
    #[schema(format = Date)]
    pub due_date: Option<String>,
    #[schema(required = true)]
    pub recipient: Recipient,
    #[schema(required = true, min_items = 1, max_items = 500)]
    pub items: Vec<Item>,
    /// Franking mark (Internetmarke PNG) printed into the address field.
    pub postage: Option<Postage>,
}

/// Collects all validation problems so the client sees them at once.
#[derive(Default)]
pub struct Errors(pub Vec<String>);

impl Errors {
    pub(crate) fn add(&mut self, path: &str, msg: &str) {
        self.0.push(format!("{path}: {msg}"));
    }
}

/// Only `\` and `"` need escaping inside a Typst string literal; line breaks are kept.
pub fn escape(value: &str) -> String {
    value
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|c| !matches!(*c, '\u{0}'..='\u{9}' | '\u{b}'..='\u{1f}' | '\u{7f}'))
        .collect::<String>()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

pub(crate) fn text(e: &mut Errors, path: &str, value: &str, max: usize, required: bool) -> String {
    let value = value.trim();
    if required && value.is_empty() {
        e.add(path, "is required");
    }
    if value.chars().count() > max {
        e.add(path, &format!("must be at most {max} characters"));
    }
    escape(value)
}

pub(crate) fn one_of(
    e: &mut Errors,
    path: &str,
    value: Option<&String>,
    allowed: &[&str],
    default: &str,
) -> String {
    match value {
        None => default.to_string(),
        Some(v) if allowed.contains(&v.as_str()) => v.clone(),
        Some(_) => {
            e.add(path, &format!("must be one of: {}", allowed.join(", ")));
            default.to_string()
        }
    }
}

pub(crate) fn number(e: &mut Errors, path: &str, value: f64) -> f64 {
    if !value.is_finite() || value.abs() > MAX_NUMBER {
        e.add(path, "must be a number between -1e9 and 1e9");
        return 0.0;
    }
    value
}

pub fn valid_date(iso: &str) -> Option<(i32, u32, u32)> {
    let mut parts = iso.split('-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i32, u32, u32) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    ((1970..=2200).contains(&y) && (1..=days).contains(&d)).then_some((y, m, d))
}

/// Validated settings: the template data plus the optional logo and signature (base64).
pub struct CheckedSettings {
    pub data: JsonValue,
    pub logo: Option<String>,
    pub signature: Option<String>,
}

const MAX_SIGNATURE_BYTES: usize = 300 * 1024;

/// What the signature file is, judged by its content (never by the client's file name).
fn signature_kind(bytes: &[u8]) -> Option<&'static str> {
    let head = &bytes[..bytes.len().min(2048)];
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("PNG")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("JPEG")
    } else if head.starts_with(b"%PDF-") {
        Some("PDF")
    } else if String::from_utf8_lossy(head).contains("<svg") {
        Some("SVG")
    } else {
        None
    }
}

/// The signature is an image (PNG, JPEG, SVG) or a PDF; returns it as base64 for the template.
/// A PDF becomes an SVG of its first page because Typst cannot embed PDFs in PDF/A exports.
fn check_signature(sig: Option<&Logo>, e: &mut Errors) -> Option<String> {
    let encoded = sig?.base64.trim();
    let bytes = match BASE64.decode(encoded) {
        Ok(b) => b,
        Err(_) => {
            e.add("settings.signature", "must be valid base64");
            return None;
        }
    };
    if bytes.len() > MAX_SIGNATURE_BYTES {
        e.add("settings.signature", "must not exceed 300 KB");
        return None;
    }
    match signature_kind(&bytes) {
        None => {
            e.add("settings.signature", "must be a PNG, JPEG, SVG or PDF file");
            None
        }
        Some("PDF") => match crate::signature::pdf_to_svg(&bytes) {
            Some(svg) => Some(BASE64.encode(svg)),
            None => {
                e.add("settings.signature", "the PDF could not be read");
                None
            }
        },
        Some(_) => Some(encoded.to_string()),
    }
}

/// An optional VATEX code: omitted or empty means none.
fn check_exemption_code(e: &mut Errors, path: &str, value: Option<&String>) {
    if let Some(code) = value.filter(|v| !v.is_empty()) {
        one_of(e, path, Some(code), VATEX_EXEMPT_CODES, "");
    }
}

pub fn check_settings(s: &Settings, e: &mut Errors) -> CheckedSettings {
    let accent = match s.accent_color.as_deref() {
        None => "#1d4ed8".to_string(),
        Some(c)
            if c.len() == 7
                && c.starts_with('#')
                && c[1..].chars().all(|ch| ch.is_ascii_hexdigit()) =>
        {
            c.to_string()
        }
        Some(_) => {
            e.add("settings.accentColor", "must look like #1d4ed8");
            "#1d4ed8".to_string()
        }
    };
    let payment_days = match s.payment_days {
        None => 14,
        Some(d) if d.fract() == 0.0 && (0.0..=365.0).contains(&d) => d as i64,
        Some(_) => {
            e.add(
                "settings.paymentDays",
                "must be a whole number between 0 and 365",
            );
            14
        }
    };
    let sender = &s.sender;
    let bank = &s.bank;
    let notes = default_vat_notes(s);
    check_exemption_code(
        e,
        "settings.exemptionReasonCode",
        s.exemption_reason_code.as_ref(),
    );
    check_exemption_code(
        e,
        "settings.smallBusinessReasonCode",
        s.small_business_reason_code.as_ref(),
    );
    let data = json!({
        "accentColor": accent,
        "font": one_of(e, "settings.font", s.font.as_ref(), FONTS, FONTS[0]),
        "locale": one_of(e, "settings.locale", s.locale.as_ref(), LOCALES, LOCALES[0]),
        "zugferd": s.zugferd.unwrap_or(true),
        "einvoiceProfile": one_of(e, "settings.einvoiceProfile", s.einvoice_profile.as_ref(), PROFILES, PROFILES[0]),
        "design": one_of(e, "settings.design", s.design.as_ref(), DESIGNS, DESIGNS[0]),
        "footerMode": one_of(e, "settings.footerMode", s.footer_mode.as_ref(), FOOTER_MODES, FOOTER_MODES[0]),
        "footer": text(e, "settings.footer", &s.footer, MAX_LONG, false),
        "intro": text(e, "settings.intro", &s.intro, MAX_LONG, false),
        "closing": text(e, "settings.closing", &s.closing, MAX_LONG, false),
        "exemptionReason": text(
            e,
            "settings.exemptionReason",
            s.exemption_reason.as_deref().unwrap_or(notes.exemption),
            MAX_SHORT,
            false,
        ),
        "vatScheme": one_of(e, "settings.vatScheme", s.vat_scheme.as_ref(), VAT_SCHEMES, VAT_SCHEMES[0]),
        "reverseChargeReason": text(
            e,
            "settings.reverseChargeReason",
            s.reverse_charge_reason.as_deref().unwrap_or(notes.reverse_charge),
            MAX_SHORT,
            false,
        ),
        "intraCommunityReason": text(
            e,
            "settings.intraCommunityReason",
            s.intra_community_reason.as_deref().unwrap_or(notes.intra_community),
            MAX_SHORT,
            false,
        ),
        "exportReason": text(
            e,
            "settings.exportReason",
            s.export_reason.as_deref().unwrap_or(notes.export),
            MAX_SHORT,
            false,
        ),
        "smallBusinessReason": text(
            e,
            "settings.smallBusinessReason",
            s.small_business_reason.as_deref().unwrap_or(notes.small_business),
            MAX_SHORT,
            false,
        ),
        "paymentDays": payment_days,
        "sender": {
            "name": text(e, "settings.sender.name", &sender.name, MAX_SHORT, true),
            "address": text(e, "settings.sender.address", &sender.address, MAX_SHORT, true),
            "city": text(e, "settings.sender.city", &sender.city, MAX_SHORT, true),
            "taxNr": text(e, "settings.sender.taxNr", &sender.tax_nr, MAX_SHORT, false),
            "vatId": text(e, "settings.sender.vatId", &sender.vat_id, MAX_SHORT, false),
            "email": text(e, "settings.sender.email", &sender.email, MAX_SHORT, false),
            "phone": text(e, "settings.sender.phone", &sender.phone, MAX_SHORT, false),
            "contactName": text(e, "settings.sender.contactName", &sender.contact_name, MAX_SHORT, false),
            "legalForm": text(e, "settings.sender.legalForm", &sender.legal_form, MAX_SHORT, false),
            "registeredOffice": text(e, "settings.sender.registeredOffice", &sender.registered_office, MAX_SHORT, false),
            "registerCourt": text(e, "settings.sender.registerCourt", &sender.register_court, MAX_SHORT, false),
            "registerNumber": text(e, "settings.sender.registerNumber", &sender.register_number, MAX_SHORT, false),
            "managingDirectors": text(e, "settings.sender.managingDirectors", &sender.managing_directors, MAX_SHORT, false),
            "supervisoryBoardChair": text(e, "settings.sender.supervisoryBoardChair", &sender.supervisory_board_chair, MAX_SHORT, false),
        },
        "bank": {
            "name": text(e, "settings.bank.name", &bank.name, MAX_SHORT, false),
            "iban": text(e, "settings.bank.iban", &bank.iban, MAX_SHORT, false),
            "bic": text(e, "settings.bank.bic", &bank.bic, MAX_SHORT, false),
        },
    });
    CheckedSettings {
        data,
        logo: s.logo.as_ref().map(|l| l.base64.clone()),
        signature: check_signature(s.signature.as_ref(), e),
    }
}

/// Tax category and rate of an item (`ip` is its path). Without `taxCategory` a rate of 0 means
/// `exempt`, any other rate `standard`; the rate defaults to 19 for `standard` and must be 0 for
/// every other category.
pub(crate) fn check_item_tax(item: &Item, ip: &str, e: &mut Errors) -> (&'static str, i64) {
    let rate = match item.tax_rate {
        None => None,
        Some(t) if t.fract() == 0.0 && TAX_RATES.contains(&(t as i64)) => Some(t as i64),
        Some(_) => {
            e.add(&format!("{ip}.taxRate"), "must be one of: 19, 7, 0");
            None
        }
    };
    let derived = if rate == Some(0) {
        "exempt"
    } else {
        "standard"
    };
    let category = match item.tax_category.as_deref() {
        None => derived,
        Some(c) => match TAX_CATEGORIES.iter().find(|allowed| **allowed == c) {
            Some(allowed) => allowed,
            None => {
                e.add(
                    &format!("{ip}.taxCategory"),
                    &format!("must be one of: {}", TAX_CATEGORIES.join(", ")),
                );
                derived
            }
        },
    };
    match (category, rate) {
        ("standard", Some(0)) => {
            e.add(
                &format!("{ip}.taxRate"),
                "must be 19 or 7 for standard items",
            );
            ("standard", 19)
        }
        ("standard", rate) => ("standard", rate.unwrap_or(19)),
        (category, Some(rate)) if rate != 0 => {
            e.add(
                &format!("{ip}.taxRate"),
                "must be 0 for exempt, reverse-charge, intra-community and export items",
            );
            (category, 0)
        }
        (category, _) => (category, 0),
    }
}

/// The VAT notes the PDF must print: the § 19 UStG note under the small-business scheme, otherwise
/// the note of every `reverse-charge` (§ 13b UStG), `intra-community` and `export` item. Only for
/// documents with prices.
pub(crate) fn check_vat_notes<'a>(
    s: &Settings,
    items: impl IntoIterator<Item = &'a Item>,
    e: &mut Errors,
) {
    let blank = |value: &Option<String>| value.as_deref().is_some_and(|v| v.trim().is_empty());
    if s.vat_scheme.as_deref() == Some("small-business") {
        if blank(&s.small_business_reason) {
            e.add("settings.smallBusinessReason", "is required");
        }
        return;
    }
    let categories: Vec<&str> = items
        .into_iter()
        .map(|item| check_item_tax(item, "", &mut Errors::default()).0)
        .collect();
    for (category, field, reason) in [
        (
            "reverse-charge",
            "settings.reverseChargeReason",
            &s.reverse_charge_reason,
        ),
        (
            "intra-community",
            "settings.intraCommunityReason",
            &s.intra_community_reason,
        ),
        ("export", "settings.exportReason", &s.export_reason),
    ] {
        if blank(reason) && categories.contains(&category) {
            e.add(field, "is required");
        }
    }
}

/// The recipient country code as written: upper-cased, `DE` when empty (not checked).
pub(crate) fn country_code(raw: &str) -> String {
    let code = raw.trim().to_uppercase();
    if code.is_empty() {
        "DE".into()
    } else {
        code
    }
}

/// Country of a recipient (`path` is its field path): the upper-cased ISO code, `DE` when empty.
pub(crate) fn check_country(raw: &str, path: &str, e: &mut Errors) -> String {
    let code = country_code(raw);
    if !crate::einvoice_parse::COUNTRIES
        .split(' ')
        .any(|c| c == code)
    {
        e.add(
            path,
            "must be an ISO 3166-1 alpha-2 country code such as DE or FR",
        );
        return "DE".into();
    }
    code
}

/// The country line printed below the city: none for `DE`; names exist for the EU member states and
/// a few neighbours, any other valid code is printed as it is.
pub(crate) fn country_label(code: &str, english: bool) -> Option<String> {
    if code == "DE" {
        return None;
    }
    Some(
        COUNTRY_NAMES
            .iter()
            .find(|(c, _, _)| *c == code)
            .map(|(_, de, en)| if english { *en } else { *de })
            .unwrap_or(code)
            .to_string(),
    )
}

const COUNTRY_NAMES: &[(&str, &str, &str)] = &[
    ("AT", "Österreich", "Austria"),
    ("BE", "Belgien", "Belgium"),
    ("BG", "Bulgarien", "Bulgaria"),
    ("CH", "Schweiz", "Switzerland"),
    ("CY", "Zypern", "Cyprus"),
    ("CZ", "Tschechien", "Czechia"),
    ("DK", "Dänemark", "Denmark"),
    ("EE", "Estland", "Estonia"),
    ("ES", "Spanien", "Spain"),
    ("FI", "Finnland", "Finland"),
    ("FR", "Frankreich", "France"),
    ("GB", "Vereinigtes Königreich", "United Kingdom"),
    ("GR", "Griechenland", "Greece"),
    ("HR", "Kroatien", "Croatia"),
    ("HU", "Ungarn", "Hungary"),
    ("IE", "Irland", "Ireland"),
    ("IT", "Italien", "Italy"),
    ("LT", "Litauen", "Lithuania"),
    ("LU", "Luxemburg", "Luxembourg"),
    ("LV", "Lettland", "Latvia"),
    ("MT", "Malta", "Malta"),
    ("NL", "Niederlande", "Netherlands"),
    ("NO", "Norwegen", "Norway"),
    ("PL", "Polen", "Poland"),
    ("PT", "Portugal", "Portugal"),
    ("RO", "Rumänien", "Romania"),
    ("SE", "Schweden", "Sweden"),
    ("SI", "Slowenien", "Slovenia"),
    ("SK", "Slowakei", "Slovakia"),
    ("US", "USA", "United States"),
];

pub fn check_invoice(inv: &Invoice, path: &str, e: &mut Errors) -> JsonValue {
    let date = match valid_date(&inv.date) {
        Some(d) => d,
        None => {
            e.add(
                &format!("{path}.date"),
                "must be a valid date as YYYY-MM-DD",
            );
            (1970, 1, 1)
        }
    };
    let optional_date = |field: &str, raw: Option<&String>, e: &mut Errors| {
        raw.filter(|value| !value.trim().is_empty())
            .and_then(|value| match valid_date(value) {
                Some(date) => Some(date),
                None => {
                    e.add(
                        &format!("{path}.{field}"),
                        "must be a valid date as YYYY-MM-DD",
                    );
                    None
                }
            })
    };
    let service_date = optional_date("serviceDate", inv.service_date.as_ref(), e);
    let service_date_from = optional_date("serviceDateFrom", inv.service_date_from.as_ref(), e);
    let service_date_to = optional_date("serviceDateTo", inv.service_date_to.as_ref(), e);
    let due_date = optional_date("dueDate", inv.due_date.as_ref(), e);
    if service_date_from.is_some() != service_date_to.is_some() {
        e.add(
            &format!("{path}.serviceDateFrom"),
            "serviceDateFrom and serviceDateTo must be provided together",
        );
    }
    if service_date_from
        .zip(service_date_to)
        .is_some_and(|(from, to)| from > to)
    {
        e.add(
            &format!("{path}.serviceDateFrom"),
            "serviceDateFrom must not be after serviceDateTo",
        );
    }
    if service_date.is_some() && (service_date_from.is_some() || service_date_to.is_some()) {
        e.add(
            &format!("{path}.serviceDate"),
            "serviceDate cannot be combined with a service period",
        );
    }
    if due_date.is_some_and(|due| due < date) {
        e.add(
            &format!("{path}.dueDate"),
            "dueDate must not be before the invoice date",
        );
    }
    if inv.items.is_empty() || inv.items.len() > MAX_ITEMS {
        e.add(
            &format!("{path}.items"),
            &format!("needs 1 to {MAX_ITEMS} items"),
        );
    }
    let r = &inv.recipient;
    let rp = format!("{path}.recipient");
    let country = check_country(&r.country, &format!("{rp}.country"), e);
    let recipient = json!({
        "name": text(e, &format!("{rp}.name"), &r.name, MAX_SHORT, true),
        "address": text(e, &format!("{rp}.address"), &r.address, MAX_SHORT, true),
        "city": text(e, &format!("{rp}.city"), &r.city, MAX_SHORT, true),
        "vatId": text(e, &format!("{rp}.vatId"), &r.vat_id, MAX_SHORT, false),
        "email": text(e, &format!("{rp}.email"), &r.email, MAX_SHORT, false),
        "buyerReference": text(e, &format!("{rp}.buyerReference"), &r.buyer_reference, MAX_SHORT, false),
        "country": country,
    });
    let items: Vec<JsonValue> = inv
        .items
        .iter()
        .take(MAX_ITEMS)
        .enumerate()
        .map(|(i, item)| {
            let ip = format!("{path}.items[{i}]");
            let (tax_category, tax_rate) = check_item_tax(item, &ip, e);
            json!({
                "description": text(e, &format!("{ip}.description"), &item.description, MAX_LONG, true),
                "price": number(e, &format!("{ip}.price"), item.price),
                "quantity": number(e, &format!("{ip}.quantity"), item.quantity),
                "unit": one_of(e, &format!("{ip}.unit"), item.unit.as_ref(), UNITS, "pcs"),
                "taxRate": tax_rate,
                "taxCategory": tax_category,
            })
        })
        .collect();
    let mut out = json!({
        "number": text(e, &format!("{path}.number"), &inv.number, MAX_SHORT, true),
        "date": { "year": date.0, "month": date.1, "day": date.2 },
        "serviceDate": service_date.map(|(year, month, day)| json!({ "year": year, "month": month, "day": day })),
        "serviceDateFrom": service_date_from.map(|(year, month, day)| json!({ "year": year, "month": month, "day": day })),
        "serviceDateTo": service_date_to.map(|(year, month, day)| json!({ "year": year, "month": month, "day": day })),
        "dueDate": due_date.map(|(year, month, day)| json!({ "year": year, "month": month, "day": day })),
        "recipient": recipient,
        "items": items,
    });
    if let Some(stamp) = postage::check_optional(inv.postage.as_ref(), path, e) {
        out["postage"] = stamp.data();
    }
    out
}

/// File name stem for an invoice number: letters, digits, `.`, `_` and `-` only.
pub fn file_stem(number: &str) -> String {
    let stem: String = number
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if stem.is_empty() {
        "invoice".into()
    } else {
        stem
    }
}
