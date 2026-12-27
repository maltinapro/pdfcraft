//! Amounts, display texts and the EN 16931 / XRechnung XML of an invoice.
//!
//! The Typst template only lays out what is computed here, so the printed
//! amounts and the embedded XML always agree and the template needs no
//! calculation code. Amounts are computed with fixed-point integers
//! (quantities and unit prices are rounded to 4 decimals, line totals and taxes
//! to cents, half away from zero), never with floats.

use crate::invoice::{
    check_item_tax, country_code, default_vat_notes, escape, valid_date, Errors, Invoice, Item,
    Settings, EU_COUNTRIES,
};
use serde_json::{json, Value};

mod format;
pub(crate) use format::*;

const NBSP: &str = "\u{a0}";

struct Unit {
    key: &'static str,
    code: &'static str,
    de: (&'static str, &'static str),
    en: (&'static str, &'static str),
}

const UNITS: &[Unit] = &[
    Unit {
        key: "pcs",
        code: "H87",
        de: ("Stück", "Stück"),
        en: ("piece", "pieces"),
    },
    Unit {
        key: "h",
        code: "HUR",
        de: ("Stunde", "Stunden"),
        en: ("hour", "hours"),
    },
    Unit {
        key: "d",
        code: "DAY",
        de: ("Tag", "Tage"),
        en: ("day", "days"),
    },
    Unit {
        key: "mo",
        code: "MON",
        de: ("Monat", "Monate"),
        en: ("month", "months"),
    },
    Unit {
        key: "y",
        code: "ANN",
        de: ("Jahr", "Jahre"),
        en: ("year", "years"),
    },
    Unit {
        key: "flat",
        code: "LS",
        de: ("Pauschale", "Pauschalen"),
        en: ("lump sum", "lump sums"),
    },
    Unit {
        key: "kg",
        code: "KGM",
        de: ("Kilogramm", "Kilogramm"),
        en: ("kilogram", "kilograms"),
    },
    Unit {
        key: "m",
        code: "MTR",
        de: ("Meter", "Meter"),
        en: ("metre", "metres"),
    },
    Unit {
        key: "km",
        code: "KMT",
        de: ("Kilometer", "Kilometer"),
        en: ("kilometre", "kilometres"),
    },
    Unit {
        key: "m2",
        code: "MTK",
        de: ("Quadratmeter", "Quadratmeter"),
        en: ("square metre", "square metres"),
    },
    Unit {
        key: "l",
        code: "LTR",
        de: ("Liter", "Liter"),
        en: ("litre", "litres"),
    },
];

// Electronic address scheme (EAS) of a VAT id, by its country prefix.
const VAT_EAS: &[(&str, &str)] = &[
    ("AT", "9914"),
    ("BE", "9925"),
    ("BG", "9926"),
    ("CH", "9927"),
    ("CY", "9928"),
    ("CZ", "9929"),
    ("DE", "9930"),
    ("EE", "9931"),
    ("EL", "9933"),
    ("ES", "9920"),
    ("FI", "0213"),
    ("FR", "9957"),
    ("GB", "9932"),
    ("GR", "9933"),
    ("HR", "9934"),
    ("HU", "9910"),
    ("IE", "9935"),
    ("IT", "0211"),
    ("LT", "9937"),
    ("LU", "9938"),
    ("LV", "9939"),
    ("MT", "9943"),
    ("NL", "9944"),
    ("PL", "9945"),
    ("PT", "9946"),
    ("RO", "9947"),
    ("SI", "9949"),
    ("SK", "9950"),
];

/// Splits `12345 Berlin` into the postcode and the city.
fn split_city(city: &str) -> (Option<&str>, &str) {
    match city.split_once(' ') {
        Some((code, rest))
            if (4..=6).contains(&code.len()) && code.bytes().all(|c| c.is_ascii_digit()) =>
        {
            (Some(code), rest.trim())
        }
        _ => (None, city),
    }
}

/// EN 16931 VAT category of a line (BT-151).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    /// `S`: 19 or 7 %.
    Standard,
    /// `E`: exempt under § 4 UStG, or every line under the small-business scheme (§ 19 UStG).
    Exempt,
    /// `AE`: reverse charge, the customer owes the VAT (§ 13b UStG).
    ReverseCharge,
    /// `K`: tax-exempt intra-community supply (§ 4 Nr. 1b with § 6a UStG).
    IntraCommunity,
    /// `G`: tax-exempt export supply (§ 4 Nr. 1a with § 6 UStG).
    Export,
}

impl Category {
    fn code(self) -> &'static str {
        match self {
            Category::Standard => "S",
            Category::Exempt => "E",
            Category::ReverseCharge => "AE",
            Category::IntraCommunity => "K",
            Category::Export => "G",
        }
    }
}

/// Whether the seller uses the small-business scheme (§ 19 UStG): no VAT on the whole document.
pub(crate) fn small_business(raw: &Settings) -> bool {
    raw.vat_scheme.as_deref() == Some("small-business")
}

/// VAT category and rate of an already validated item (see `check_item_tax`).
fn treatment(small_business: bool, item: &Item) -> (Category, i64) {
    if small_business {
        return (Category::Exempt, 0);
    }
    match check_item_tax(item, "", &mut Errors::default()) {
        ("exempt", _) => (Category::Exempt, 0),
        ("reverse-charge", _) => (Category::ReverseCharge, 0),
        ("intra-community", _) => (Category::IntraCommunity, 0),
        ("export", _) => (Category::Export, 0),
        (_, rate) => (Category::Standard, rate),
    }
}

struct Line<'a> {
    item: &'a Item,
    unit: &'static Unit,
    qty: i128,
    price: i128,
    cat: Category,
    rate: i64,
    net: i128,
}

struct TaxGroup {
    cat: Category,
    rate: i64,
    basis: i128,
    tax: i128,
}

fn lines_of(items: &[Item], small_business: bool, negate: bool) -> Vec<Line<'_>> {
    let sign = if negate { -1 } else { 1 };
    items
        .iter()
        .map(|item| {
            let key = item.unit.as_deref().unwrap_or("pcs");
            let unit = UNITS.iter().find(|u| u.key == key).unwrap_or(&UNITS[0]);
            let (qty, price) = (fixed(item.quantity) * sign, fixed(item.price));
            let (cat, rate) = treatment(small_business, item);
            Line {
                item,
                unit,
                qty,
                price,
                cat,
                rate,
                net: div_round(qty * price, 1_000_000),
            }
        })
        .collect()
}

/// One group per VAT category and rate, in the order of their first line.
fn tax_groups(lines: &[Line]) -> Vec<TaxGroup> {
    let mut groups: Vec<TaxGroup> = Vec::new();
    for line in lines {
        match groups
            .iter_mut()
            .find(|g| g.cat == line.cat && g.rate == line.rate)
        {
            Some(g) => g.basis += line.net,
            None => groups.push(TaxGroup {
                cat: line.cat,
                rate: line.rate,
                basis: line.net,
                tax: 0,
            }),
        }
    }
    for g in &mut groups {
        g.tax = if g.cat == Category::Standard {
            div_round(g.basis * g.rate as i128, 100)
        } else {
            0
        };
    }
    groups
}

/// Whether the lines use more than one VAT category: then every rate shows its category letter.
fn mixed(groups: &[TaxGroup]) -> bool {
    groups.iter().any(|g| g.cat != groups[0].cat)
}

/// Display text of a line's rate, with the category letter when categories are mixed.
fn tax_text(line: &Line, mixed: bool) -> String {
    if mixed {
        format!("{}\u{a0}% {}", line.rate, line.cat.code())
    } else {
        format!("{}\u{a0}%", line.rate)
    }
}

/// The `totals` template data: net, gross, one entry per taxed rate, which VAT notes to print
/// and the legend of the category letters.
fn totals_data(english: bool, groups: &[TaxGroup], net: i128, small_business: bool) -> Value {
    let tax: i128 = groups.iter().map(|g| g.tax).sum();
    let has = |cat: Category| groups.iter().any(|g| g.cat == cat);
    let legend: Vec<&str> = [
        (
            Category::Standard,
            "S = steuerpflichtig",
            "S = standard rate",
        ),
        (Category::Exempt, "E = steuerbefreit", "E = exempt"),
        (
            Category::ReverseCharge,
            "AE = Steuerschuldnerschaft des Leistungsempfängers",
            "AE = reverse charge",
        ),
        (
            Category::IntraCommunity,
            "K = innergemeinschaftliche Lieferung",
            "K = intra-community supply",
        ),
        (Category::Export, "G = Ausfuhrlieferung", "G = export"),
    ]
    .into_iter()
    .filter(|(cat, _, _)| has(*cat))
    .map(|(_, de, en)| if english { en } else { de })
    .collect();
    json!({
        "net": format!("{}{NBSP}€", money(net)),
        "gross": format!("{}{NBSP}€", money(net + tax)),
        "taxes": groups.iter().filter(|g| g.cat == Category::Standard).map(|g| json!({
            "rate": format!("{}\u{a0}%", g.rate),
            "cat": g.cat.code(),
            "amount": format!("{}{NBSP}€", money(g.tax)),
        })).collect::<Vec<_>>(),
        "exempt": has(Category::Exempt) && !small_business,
        "reverseCharge": has(Category::ReverseCharge),
        "intraCommunity": has(Category::IntraCommunity),
        "export": has(Category::Export),
        "smallBusiness": small_business,
        "mixed": mixed(groups),
        "legend": format!(
            "{}: {}",
            if english { "Tax category" } else { "Steuerkategorie" },
            legend.join(", ")
        ),
    })
}

pub struct Xml {
    pub bytes: Vec<u8>,
    pub draft: bool,
    pub problems: Vec<String>,
}

pub struct Prepared {
    /// Extra top-level template data (`pay`, `einvoice`).
    pub extra: Value,
    pub xml: Option<Xml>,
}

fn element(out: &mut String, name: &str, text: &str) {
    out.push_str(&format!("<{name}>{}</{name}>", xml_escape(text)));
}

fn element_attr(out: &mut String, name: &str, attr: &str, value: &str, text: &str) {
    out.push_str(&format!(
        "<{name} {attr}=\"{}\">{}</{name}>",
        xml_escape(value),
        xml_escape(text)
    ));
}

fn open(out: &mut String, name: &str) {
    out.push_str(&format!("<{name}>"));
}

fn close(out: &mut String, name: &str) {
    out.push_str(&format!("</{name}>"));
}

fn date_element(out: &mut String, name: &str, date: (i32, u32, u32)) {
    open(out, name);
    element_attr(out, "udt:DateTimeString", "format", "102", &xml_date(date));
    close(out, name);
}

fn address(out: &mut String, street: &str, city: &str, country: &str) {
    let (code, place) = split_city(city);
    open(out, "ram:PostalTradeAddress");
    if let Some(code) = code {
        element(out, "ram:PostcodeCode", code);
    }
    element(out, "ram:LineOne", street);
    element(out, "ram:CityName", place);
    element(out, "ram:CountryID", country);
    close(out, "ram:PostalTradeAddress");
}

/// The electronic address (BT-34, BT-49): derived from the VAT id, else the email.
fn electronic_address(vat_id: &str, email: &str) -> Option<(&'static str, String)> {
    let vat = compact(vat_id).to_uppercase();
    if vat.chars().count() > 2 {
        let prefix: String = vat.chars().take(2).collect();
        if let Some((_, scheme)) = VAT_EAS.iter().find(|(p, _)| *p == prefix) {
            return Some((scheme, vat));
        }
    }
    (!email.is_empty()).then(|| ("EM", email.to_string()))
}

fn electronic_address_element(out: &mut String, address: &Option<(&'static str, String)>) {
    if let Some((scheme, id)) = address {
        open(out, "ram:URIUniversalCommunication");
        element_attr(out, "ram:URIID", "schemeID", scheme, id);
        close(out, "ram:URIUniversalCommunication");
    }
}

/// Fills the display texts (`pos`, `qty`, `price`, `tax`, `net`) of already validated items and the
/// `totals` of a non-invoice document (offer, order, credit note, ...). `negate` shows quantities
/// and amounts with a negative sign (credit note). No XML is produced.
pub fn describe_items(
    english: bool,
    raw: &Settings,
    items: &[Item],
    negate: bool,
    doc: &mut Value,
) {
    let small_business = small_business(raw);
    let lines = lines_of(items, small_business, negate);
    let groups = tax_groups(&lines);
    let mixed = mixed(&groups);
    let net: i128 = lines.iter().map(|l| l.net).sum();
    if let Some(list) = doc["items"].as_array_mut() {
        for (i, (item, line)) in list.iter_mut().zip(&lines).enumerate() {
            let unit = if line.qty.abs() == 10_000 {
                if english {
                    line.unit.en.0
                } else {
                    line.unit.de.0
                }
            } else if english {
                line.unit.en.1
            } else {
                line.unit.de.1
            };
            item["pos"] = json!((i + 1).to_string());
            item["qty"] = json!(format!("{}{NBSP}{unit}", decimal(line.qty, 0, true)));
            item["price"] = json!(format!("{}{NBSP}€", decimal(line.price, 2, true)));
            item["tax"] = json!(tax_text(line, mixed));
            item["net"] = json!(format!("{}{NBSP}€", money(line.net)));
        }
    }
    doc["totals"] = totals_data(english, &groups, net, small_business);
}

/// Template data of the payment block (`pay`): total, due date and the bank account, with whether
/// an EPC QR code can be printed (valid IBAN/BIC, field lengths). `gross` is the amount due in cents.
pub fn payment_data(raw: &Settings, reference: &str, gross: i128, due: (i32, u32, u32)) -> Value {
    let sender = &raw.sender;
    let bank = &raw.bank;
    let iban = compact(&bank.iban).to_uppercase();
    let bic = compact(&bank.bic).to_uppercase();
    let holder = sender.name.trim();
    let qr = iban_valid(&iban)
        && holder.len() <= 70
        && reference.trim().len() <= 140
        && (bic.is_empty() || bic_valid(&bic));
    let qr_amount = (1..=99_999_999_999)
        .contains(&gross)
        .then_some(gross as f64 / 100.0);
    json!({
        "sum": format!("{}{NBSP}€", money(gross)),
        "dueDate": german_date(due),
        "iban": escape(&group_iban(&iban)),
        "ibanRaw": escape(&iban),
        "bic": escape(&bic),
        "qr": qr,
        "amount": qr_amount,
        "place": escape(split_city(sender.city.trim()).1),
    })
}

/// Computes everything the template and the e-invoice need. With `credit_for` (number and ISO date
/// of the cancelled invoice) the XML is a credit note (TypeCode 381, amounts stay positive as EN 16931
/// requires, `InvoiceReferencedDocument` points to the original). `settings` is the
/// validated template data (defaults applied), `invoice_json` the validated
/// invoice data that gets its display texts added.
pub fn prepare(
    raw: &Settings,
    settings: &Value,
    inv: &Invoice,
    invoice_json: &mut Value,
    credit_for: Option<(&str, &str)>,
) -> Prepared {
    let english = settings["locale"] == "en-de";
    let date = valid_date(&inv.date).unwrap_or((1970, 1, 1));
    let days = settings["paymentDays"].as_i64().unwrap_or(14);
    let service_date = inv.service_date.as_deref().and_then(valid_date);
    let service_from = inv.service_date_from.as_deref().and_then(valid_date);
    let service_to = inv.service_date_to.as_deref().and_then(valid_date);
    let effective_service_date = service_date.or(service_from).unwrap_or(date);
    let due = inv
        .due_date
        .as_deref()
        .and_then(valid_date)
        .unwrap_or_else(|| add_days(date, days));
    let small_business = small_business(raw);
    let notes = default_vat_notes(raw);
    // exemption reason (BT-120) of category E, and of AE
    let exempt_reason = if small_business {
        raw.small_business_reason
            .as_deref()
            .unwrap_or(notes.small_business)
    } else {
        raw.exemption_reason.as_deref().unwrap_or(notes.exemption)
    }
    .trim();
    // exemption reason code (BT-121) of category E, already checked against the allow-list
    let exempt_code = if small_business {
        raw.small_business_reason_code.as_deref()
    } else {
        raw.exemption_reason_code.as_deref()
    }
    .filter(|code| !code.is_empty());
    let reverse_charge_reason = raw
        .reverse_charge_reason
        .as_deref()
        .unwrap_or(notes.reverse_charge)
        .trim();
    let intra_community_reason = raw
        .intra_community_reason
        .as_deref()
        .unwrap_or(notes.intra_community)
        .trim();
    let export_reason = raw.export_reason.as_deref().unwrap_or(notes.export).trim();

    let lines = lines_of(&inv.items, small_business, false);
    let groups = tax_groups(&lines);
    let net: i128 = lines.iter().map(|l| l.net).sum();
    let tax: i128 = groups.iter().map(|g| g.tax).sum();
    let gross = net + tax;
    let has_exempt = groups.iter().any(|g| g.cat == Category::Exempt);
    let has_reverse_charge = groups.iter().any(|g| g.cat == Category::ReverseCharge);
    let has_intra_community = groups.iter().any(|g| g.cat == Category::IntraCommunity);
    let has_export = groups.iter().any(|g| g.cat == Category::Export);
    // the tax category letter is only shown when the categories are mixed
    let mixed = mixed(&groups);

    if let Some(items) = invoice_json["items"].as_array_mut() {
        for (i, (item, line)) in items.iter_mut().zip(&lines).enumerate() {
            let unit = if line.qty == 10_000 {
                if english {
                    line.unit.en.0
                } else {
                    line.unit.de.0
                }
            } else if english {
                line.unit.en.1
            } else {
                line.unit.de.1
            };
            item["pos"] = json!((i + 1).to_string());
            item["qty"] = json!(format!("{}{NBSP}{unit}", decimal(line.qty, 0, true)));
            item["price"] = json!(format!("{}{NBSP}€", decimal(line.price, 2, true)));
            item["tax"] = json!(tax_text(line, mixed));
            item["net"] = json!(format!("{}{NBSP}€", money(line.net)));
        }
    }
    invoice_json["dateText"] = json!(german_date(date));
    invoice_json["serviceDateText"] = json!(match (service_from, service_to) {
        (Some(from), Some(to)) => format!("{} – {}", german_date(from), german_date(to)),
        _ => german_date(effective_service_date),
    });
    invoice_json["serviceDateFromText"] = service_from
        .map(german_date)
        .map_or(Value::Null, |v| json!(v));
    invoice_json["serviceDateToText"] = service_to
        .map(german_date)
        .map_or(Value::Null, |v| json!(v));
    invoice_json["dueDateText"] = json!(german_date(due));
    invoice_json["totals"] = totals_data(english, &groups, net, small_business);

    let sender = &raw.sender;
    let bank = &raw.bank;
    let iban = compact(&bank.iban).to_uppercase();
    let bic = compact(&bank.bic).to_uppercase();
    let number = inv.number.trim();
    let mut extra = json!({ "pay": payment_data(raw, number, gross, due) });
    extra["pay"]["days"] = json!(days);

    if !settings["zugferd"].as_bool().unwrap_or(true) {
        return Prepared { extra, xml: None };
    }

    let xrechnung = settings["einvoiceProfile"] == "xrechnung";
    let sender_vat = compact(&sender.vat_id).to_uppercase();
    let sender_tax_nr = sender.tax_nr.trim();
    let sender_email = sender.email.trim();
    let sender_phone = sender.phone.trim();
    let contact = sender.contact_name.trim();
    let recipient = &inv.recipient;
    let buyer_vat = compact(&recipient.vat_id).to_uppercase();
    let buyer_country = country_code(&recipient.country);
    let buyer_email = recipient.email.trim();
    let buyer_ref = recipient.buyer_reference.trim();
    let seller_address = electronic_address(&sender_vat, sender_email);
    let buyer_address = electronic_address(&buyer_vat, buyer_email);

    let mut problems: Vec<String> = Vec::new();
    if sender_vat.is_empty() && sender_tax_nr.is_empty() {
        problems.push("seller VAT id or tax number is missing (BR-S-02, BR-E-02, BR-G-02)".into());
    }
    if has_exempt && exempt_reason.is_empty() {
        problems.push("exemption reason is missing (BR-E-10)".into());
    }
    if has_reverse_charge {
        if sender_vat.is_empty() {
            problems.push("seller VAT id is missing (BR-AE-02)".into());
        }
        if buyer_vat.is_empty() {
            problems.push("buyer VAT id is missing (BR-AE-02)".into());
        }
        if reverse_charge_reason.is_empty() {
            problems.push("reverse charge exemption reason is missing (BR-AE-10)".into());
        }
    }
    if has_intra_community {
        if sender_vat.is_empty() {
            problems.push("seller VAT id is missing (BR-IC-02)".into());
        }
        if buyer_vat.is_empty() {
            problems.push("buyer VAT id is missing (BR-IC-02)".into());
        }
        if buyer_country == "DE" || !EU_COUNTRIES.contains(&buyer_country.as_str()) {
            problems.push(
                "the delivery country must be an EU member state other than Germany (BR-IC-12)"
                    .into(),
            );
        }
        if intra_community_reason.is_empty() {
            problems.push("intra-community supply exemption reason is missing (BR-IC-10)".into());
        }
    }
    if has_export && export_reason.is_empty() {
        problems.push("export exemption reason is missing (BR-G-10)".into());
    }
    if lines.iter().any(|l| l.price < 0) {
        problems.push("unit prices must not be negative (BR-27)".into());
    }
    if iban.is_empty() {
        if xrechnung {
            problems.push("payment instructions (IBAN) are missing (BR-DE-1)".into());
        }
    } else if !iban_valid(&iban) {
        problems.push("the IBAN is not valid".into());
    }
    if !bic.is_empty() && !bic_valid(&bic) {
        problems.push("the BIC is not valid".into());
    }
    if xrechnung {
        if contact.is_empty() {
            problems.push("seller contact name is missing (BR-DE-5)".into());
        }
        if sender_phone.is_empty() {
            problems.push("seller contact phone is missing (BR-DE-6)".into());
        }
        if sender_email.is_empty() {
            problems.push("seller contact email is missing (BR-DE-7)".into());
        }
        if buyer_ref.is_empty() {
            problems.push("buyer reference is missing (BR-DE-15)".into());
        }
        if seller_address.is_none() {
            problems.push("seller electronic address is missing (PEPPOL-EN16931-R020)".into());
        }
        if buyer_address.is_none() {
            problems.push("buyer electronic address is missing (PEPPOL-EN16931-R010)".into());
        }
        if split_city(sender.city.trim()).0.is_none() {
            problems.push("seller postcode is missing (BR-DE-4)".into());
        }
        if split_city(recipient.city.trim()).0.is_none() {
            problems.push("buyer postcode is missing (BR-DE-8)".into());
        }
    }

    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    x.push_str("<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100\" xmlns:qdt=\"urn:un:unece:uncefact:data:standard:QualifiedDataType:100\" xmlns:ram=\"urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100\" xmlns:udt=\"urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">");
    open(&mut x, "rsm:ExchangedDocumentContext");
    open(
        &mut x,
        "ram:BusinessProcessSpecifiedDocumentContextParameter",
    );
    element(
        &mut x,
        "ram:ID",
        "urn:fdc:peppol.eu:2017:poacc:billing:01:1.0",
    );
    close(
        &mut x,
        "ram:BusinessProcessSpecifiedDocumentContextParameter",
    );
    open(&mut x, "ram:GuidelineSpecifiedDocumentContextParameter");
    element(
        &mut x,
        "ram:ID",
        if xrechnung {
            "urn:cen.eu:en16931:2017#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0"
        } else {
            "urn:cen.eu:en16931:2017"
        },
    );
    close(&mut x, "ram:GuidelineSpecifiedDocumentContextParameter");
    close(&mut x, "rsm:ExchangedDocumentContext");

    open(&mut x, "rsm:ExchangedDocument");
    element(&mut x, "ram:ID", number);
    element(
        &mut x,
        "ram:TypeCode",
        if credit_for.is_some() { "381" } else { "380" },
    );
    date_element(&mut x, "ram:IssueDateTime", date);
    close(&mut x, "rsm:ExchangedDocument");

    open(&mut x, "rsm:SupplyChainTradeTransaction");
    for (i, line) in lines.iter().enumerate() {
        open(&mut x, "ram:IncludedSupplyChainTradeLineItem");
        open(&mut x, "ram:AssociatedDocumentLineDocument");
        element(&mut x, "ram:LineID", &(i + 1).to_string());
        close(&mut x, "ram:AssociatedDocumentLineDocument");
        open(&mut x, "ram:SpecifiedTradeProduct");
        element(
            &mut x,
            "ram:Name",
            &line.item.description.trim().replace(['\r', '\n'], " "),
        );
        close(&mut x, "ram:SpecifiedTradeProduct");
        open(&mut x, "ram:SpecifiedLineTradeAgreement");
        open(&mut x, "ram:NetPriceProductTradePrice");
        element(&mut x, "ram:ChargeAmount", &decimal(line.price, 2, false));
        close(&mut x, "ram:NetPriceProductTradePrice");
        close(&mut x, "ram:SpecifiedLineTradeAgreement");
        open(&mut x, "ram:SpecifiedLineTradeDelivery");
        element_attr(
            &mut x,
            "ram:BilledQuantity",
            "unitCode",
            line.unit.code,
            &decimal(line.qty, 2, false),
        );
        close(&mut x, "ram:SpecifiedLineTradeDelivery");
        open(&mut x, "ram:SpecifiedLineTradeSettlement");
        open(&mut x, "ram:ApplicableTradeTax");
        element(&mut x, "ram:TypeCode", "VAT");
        element(&mut x, "ram:CategoryCode", line.cat.code());
        element(
            &mut x,
            "ram:RateApplicablePercent",
            &format!("{}.00", line.rate),
        );
        close(&mut x, "ram:ApplicableTradeTax");
        open(&mut x, "ram:SpecifiedTradeSettlementLineMonetarySummation");
        element(&mut x, "ram:LineTotalAmount", &xml_amount(line.net));
        close(&mut x, "ram:SpecifiedTradeSettlementLineMonetarySummation");
        close(&mut x, "ram:SpecifiedLineTradeSettlement");
        close(&mut x, "ram:IncludedSupplyChainTradeLineItem");
    }

    open(&mut x, "ram:ApplicableHeaderTradeAgreement");
    if !buyer_ref.is_empty() {
        element(&mut x, "ram:BuyerReference", buyer_ref);
    }
    open(&mut x, "ram:SellerTradeParty");
    element(&mut x, "ram:Name", sender.name.trim());
    if !contact.is_empty() || !sender_phone.is_empty() || !sender_email.is_empty() {
        open(&mut x, "ram:DefinedTradeContact");
        if !contact.is_empty() {
            element(&mut x, "ram:PersonName", contact);
        }
        if !sender_phone.is_empty() {
            open(&mut x, "ram:TelephoneUniversalCommunication");
            element(&mut x, "ram:CompleteNumber", sender_phone);
            close(&mut x, "ram:TelephoneUniversalCommunication");
        }
        if !sender_email.is_empty() {
            open(&mut x, "ram:EmailURIUniversalCommunication");
            element(&mut x, "ram:URIID", sender_email);
            close(&mut x, "ram:EmailURIUniversalCommunication");
        }
        close(&mut x, "ram:DefinedTradeContact");
    }
    address(&mut x, sender.address.trim(), sender.city.trim(), "DE");
    electronic_address_element(&mut x, &seller_address);
    for (scheme, id) in [("VA", sender_vat.as_str()), ("FC", sender_tax_nr)] {
        if !id.is_empty() {
            open(&mut x, "ram:SpecifiedTaxRegistration");
            element_attr(&mut x, "ram:ID", "schemeID", scheme, id);
            close(&mut x, "ram:SpecifiedTaxRegistration");
        }
    }
    close(&mut x, "ram:SellerTradeParty");
    open(&mut x, "ram:BuyerTradeParty");
    element(&mut x, "ram:Name", recipient.name.trim());
    address(
        &mut x,
        recipient.address.trim(),
        recipient.city.trim(),
        &buyer_country,
    );
    electronic_address_element(&mut x, &buyer_address);
    if !buyer_vat.is_empty() {
        open(&mut x, "ram:SpecifiedTaxRegistration");
        element_attr(&mut x, "ram:ID", "schemeID", "VA", &buyer_vat);
        close(&mut x, "ram:SpecifiedTaxRegistration");
    }
    close(&mut x, "ram:BuyerTradeParty");
    close(&mut x, "ram:ApplicableHeaderTradeAgreement");

    open(&mut x, "ram:ApplicableHeaderTradeDelivery");
    if has_intra_community {
        // BT-77 to BT-80, the deliver-to address (BR-IC-12): the goods go to the recipient's address,
        // XRechnung also needs the city and post code (BR-DE-10/11)
        open(&mut x, "ram:ShipToTradeParty");
        address(
            &mut x,
            recipient.address.trim(),
            recipient.city.trim(),
            &buyer_country,
        );
        close(&mut x, "ram:ShipToTradeParty");
    }
    open(&mut x, "ram:ActualDeliverySupplyChainEvent");
    date_element(&mut x, "ram:OccurrenceDateTime", effective_service_date);
    close(&mut x, "ram:ActualDeliverySupplyChainEvent");
    close(&mut x, "ram:ApplicableHeaderTradeDelivery");

    open(&mut x, "ram:ApplicableHeaderTradeSettlement");
    element(&mut x, "ram:PaymentReference", number);
    element(&mut x, "ram:InvoiceCurrencyCode", "EUR");
    open(&mut x, "ram:SpecifiedTradeSettlementPaymentMeans");
    element(
        &mut x,
        "ram:TypeCode",
        if iban.is_empty() { "1" } else { "58" },
    );
    if !iban.is_empty() {
        open(&mut x, "ram:PayeePartyCreditorFinancialAccount");
        element(&mut x, "ram:IBANID", &iban);
        close(&mut x, "ram:PayeePartyCreditorFinancialAccount");
        if !bic.is_empty() {
            open(&mut x, "ram:PayeeSpecifiedCreditorFinancialInstitution");
            element(&mut x, "ram:BICID", &bic);
            close(&mut x, "ram:PayeeSpecifiedCreditorFinancialInstitution");
        }
    }
    close(&mut x, "ram:SpecifiedTradeSettlementPaymentMeans");
    for g in &groups {
        open(&mut x, "ram:ApplicableTradeTax");
        element(&mut x, "ram:CalculatedAmount", &xml_amount(g.tax));
        element(&mut x, "ram:TypeCode", "VAT");
        match g.cat {
            Category::Standard => {}
            Category::Exempt => element(&mut x, "ram:ExemptionReason", exempt_reason),
            Category::ReverseCharge => {
                element(&mut x, "ram:ExemptionReason", reverse_charge_reason)
            }
            Category::IntraCommunity => {
                element(&mut x, "ram:ExemptionReason", intra_community_reason)
            }
            Category::Export => element(&mut x, "ram:ExemptionReason", export_reason),
        }
        element(&mut x, "ram:BasisAmount", &xml_amount(g.basis));
        element(&mut x, "ram:CategoryCode", g.cat.code());
        match (g.cat, exempt_code) {
            (Category::ReverseCharge, _) => {
                element(&mut x, "ram:ExemptionReasonCode", "VATEX-EU-AE")
            }
            (Category::IntraCommunity, _) => {
                element(&mut x, "ram:ExemptionReasonCode", "VATEX-EU-IC")
            }
            (Category::Export, _) => element(&mut x, "ram:ExemptionReasonCode", "VATEX-EU-G"),
            (Category::Exempt, Some(code)) => element(&mut x, "ram:ExemptionReasonCode", code),
            _ => {}
        }
        element(
            &mut x,
            "ram:RateApplicablePercent",
            &format!("{}.00", g.rate),
        );
        close(&mut x, "ram:ApplicableTradeTax");
    }
    if let (Some(from), Some(to)) = (service_from, service_to) {
        open(&mut x, "ram:BillingSpecifiedPeriod");
        date_element(&mut x, "ram:StartDateTime", from);
        date_element(&mut x, "ram:EndDateTime", to);
        close(&mut x, "ram:BillingSpecifiedPeriod");
    }
    open(&mut x, "ram:SpecifiedTradePaymentTerms");
    date_element(&mut x, "ram:DueDateDateTime", due);
    close(&mut x, "ram:SpecifiedTradePaymentTerms");
    open(
        &mut x,
        "ram:SpecifiedTradeSettlementHeaderMonetarySummation",
    );
    element(&mut x, "ram:LineTotalAmount", &xml_amount(net));
    element(&mut x, "ram:TaxBasisTotalAmount", &xml_amount(net));
    element_attr(
        &mut x,
        "ram:TaxTotalAmount",
        "currencyID",
        "EUR",
        &xml_amount(tax),
    );
    element(&mut x, "ram:GrandTotalAmount", &xml_amount(gross));
    element(&mut x, "ram:DuePayableAmount", &xml_amount(gross));
    close(
        &mut x,
        "ram:SpecifiedTradeSettlementHeaderMonetarySummation",
    );
    if let Some((original, original_date)) = credit_for {
        open(&mut x, "ram:InvoiceReferencedDocument");
        element(&mut x, "ram:IssuerAssignedID", original.trim());
        if let Some(d) = valid_date(original_date) {
            open(&mut x, "ram:FormattedIssueDateTime");
            element_attr(&mut x, "qdt:DateTimeString", "format", "102", &xml_date(d));
            close(&mut x, "ram:FormattedIssueDateTime");
        }
        close(&mut x, "ram:InvoiceReferencedDocument");
    }
    close(&mut x, "ram:ApplicableHeaderTradeSettlement");
    close(&mut x, "rsm:SupplyChainTradeTransaction");
    close(&mut x, "rsm:CrossIndustryInvoice");

    let draft = !problems.is_empty();
    let (file, relationship, description) = if draft {
        (
            "invoice-draft.xml",
            "data",
            "Draft of the ZUGFeRD / Factur-X invoice data with errors, not a valid e-invoice",
        )
    } else if xrechnung {
        (
            "xrechnung.xml",
            "alternative",
            "XRechnung 3.0 invoice data (EN 16931)",
        )
    } else {
        (
            "factur-x.xml",
            "alternative",
            "ZUGFeRD / Factur-X invoice data (EN 16931)",
        )
    };
    extra["einvoice"] =
        json!({ "file": file, "relationship": relationship, "description": description });
    Prepared {
        extra,
        xml: Some(Xml {
            bytes: x.into_bytes(),
            draft,
            problems,
        }),
    }
}

#[cfg(test)]
mod tests;
