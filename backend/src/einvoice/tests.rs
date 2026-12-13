use super::*;
use crate::invoice::{check_vat_notes, VAT_NOTES_DE, VAT_NOTES_EN};

#[test]
fn rounds_half_away_from_zero() {
    assert_eq!(
        money(div_round(fixed(1.5) * fixed(9.99), 10_000 * 100)),
        "14,99"
    );
}

#[test]
fn formats_amounts() {
    assert_eq!(xml_amount(1_234_567), "12345.67");
    assert_eq!(group_thousands("1234567"), "1.234.567");
}

#[test]
fn validates_iban_and_bic() {
    assert!(iban_valid("DE89370400440532013000"));
    assert!(!iban_valid("DE89370400440532013001"));
    assert!(bic_valid("COBADEFFXXX"));
    assert!(!bic_valid("X"));
}

#[test]
fn adds_days_across_months() {
    assert_eq!(add_days((2026, 1, 15), 30), (2026, 2, 14));
    assert_eq!(add_days((2026, 12, 20), 14), (2027, 1, 3));
}

#[test]
fn escapes_xml() {
    assert_eq!(xml_escape("a&b<c>\"d\""), "a&amp;b&lt;c&gt;&quot;d&quot;");
}

fn vat_settings(extra: Value) -> Settings {
    let mut value = json!({
        "sender": {
            "name": "Muster GmbH", "address": "Musterstr. 1", "city": "12345 Musterstadt",
            "vatId": "DE123456789", "taxNr": "12/345/67890",
        },
        "bank": {"iban": "DE89370400440532013000"},
    });
    for (key, v) in extra.as_object().unwrap() {
        value[key] = v.clone();
    }
    serde_json::from_value(value).unwrap()
}

fn vat_invoice(items: Value, buyer_vat: &str) -> Invoice {
    serde_json::from_value(json!({
        "number": "R-1", "date": "2026-03-01",
        "recipient": {"name": "Kunde AG", "address": "Weg 5", "city": "54321 Ort", "vatId": buyer_vat},
        "items": items,
    }))
    .unwrap()
}

/// Runs `prepare` and returns the invoice template data, the XML and the problems.
fn prepare_vat(raw: &Settings, inv: &Invoice, english: bool) -> (Value, String, Vec<String>) {
    let settings = json!({"locale": if english { "en-de" } else { "de-de" }, "zugferd": true, "paymentDays": 14});
    let mut data = json!({"items": inv.items.iter().map(|_| json!({})).collect::<Vec<_>>()});
    let prepared = prepare(raw, &settings, inv, &mut data, None);
    let xml = prepared.xml.unwrap();
    (data, String::from_utf8(xml.bytes).unwrap(), xml.problems)
}

#[test]
fn item_tax_defaults_and_rejects_contradictions() {
    let item = |v: Value| serde_json::from_value::<Item>(v).unwrap();
    let check = |v: Value| {
        let mut e = Errors::default();
        let out = check_item_tax(&item(v), "items[0]", &mut e);
        (out, e.0)
    };
    assert_eq!(check(json!({})), (("standard", 19), vec![]));
    assert_eq!(check(json!({"taxRate": 7})), (("standard", 7), vec![]));
    // without a category 0 % keeps meaning "exempt" (older clients)
    assert_eq!(check(json!({"taxRate": 0})), (("exempt", 0), vec![]));
    assert_eq!(
        check(json!({"taxCategory": "reverse-charge"})),
        (("reverse-charge", 0), vec![])
    );
    assert_eq!(
        check(json!({"taxCategory": "intra-community"})),
        (("intra-community", 0), vec![])
    );
    assert_eq!(
        check(json!({"taxCategory": "export", "taxRate": 0})),
        (("export", 0), vec![])
    );
    assert_eq!(
        check(json!({"taxCategory": "export", "taxRate": 7})).1,
        vec!["items[0].taxRate: must be 0 for exempt, reverse-charge, intra-community and export items"]
    );
    assert_eq!(
        check(json!({"taxCategory": "standard", "taxRate": 0})).1,
        vec!["items[0].taxRate: must be 19 or 7 for standard items"]
    );
    assert_eq!(
        check(json!({"taxCategory": "exempt", "taxRate": 19})).1,
        vec!["items[0].taxRate: must be 0 for exempt, reverse-charge, intra-community and export items"]
    );
    assert_eq!(
        check(json!({"taxCategory": "zero"})).1,
        vec!["items[0].taxCategory: must be one of: standard, exempt, reverse-charge, intra-community, export"]
    );
}

#[test]
fn vat_notes_are_required_for_reverse_charge_and_small_business() {
    let items: Vec<Item> =
        serde_json::from_value(json!([{"taxCategory": "reverse-charge"}])).unwrap();
    let mut e = Errors::default();
    check_vat_notes(
        &vat_settings(json!({"reverseChargeReason": " "})),
        &items,
        &mut e,
    );
    assert_eq!(e.0, vec!["settings.reverseChargeReason: is required"]);
    // the default note is used when the field is left out
    let mut e = Errors::default();
    check_vat_notes(&vat_settings(json!({})), &items, &mut e);
    assert!(e.0.is_empty());
    let mut e = Errors::default();
    check_vat_notes(
        &vat_settings(json!({"vatScheme": "small-business", "smallBusinessReason": ""})),
        &items,
        &mut e,
    );
    assert_eq!(e.0, vec!["settings.smallBusinessReason: is required"]);
}

#[test]
fn standard_and_exempt_items_keep_their_output() {
    let inv = vat_invoice(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxRate": 19},
            {"description": "B", "quantity": 1, "price": 50, "taxRate": 0},
        ]),
        "",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({})), &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    let totals = &data["totals"];
    assert_eq!(totals["gross"], "169,00\u{a0}€");
    assert_eq!(totals["exempt"], true);
    assert_eq!(totals["reverseCharge"], false);
    assert_eq!(totals["mixed"], true);
    assert_eq!(
        totals["legend"],
        "Steuerkategorie: S = steuerpflichtig, E = steuerbefreit"
    );
    assert_eq!(data["items"][1]["tax"], "0\u{a0}% E");
    assert!(xml.contains("<ram:ExemptionReason>Steuerfrei nach § 4 UStG</ram:ExemptionReason><ram:BasisAmount>50.00</ram:BasisAmount><ram:CategoryCode>E</ram:CategoryCode><ram:RateApplicablePercent>0.00</ram:RateApplicablePercent>"));
    assert!(!xml.contains("ExemptionReasonCode"));
}

#[test]
fn reverse_charge_is_category_ae_with_both_vat_ids() {
    let inv = vat_invoice(
        json!([{"description": "Bau", "quantity": 2, "price": 100, "taxCategory": "reverse-charge"}]),
        "DE987654321",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({})), &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    let totals = &data["totals"];
    assert_eq!(totals["net"], totals["gross"]);
    assert_eq!(totals["taxes"], json!([]));
    assert_eq!(totals["reverseCharge"], true);
    assert_eq!(totals["exempt"], false);
    assert_eq!(totals["mixed"], false);
    assert_eq!(data["items"][0]["tax"], "0\u{a0}%");
    assert!(xml.contains("<ram:CategoryCode>AE</ram:CategoryCode><ram:RateApplicablePercent>0.00</ram:RateApplicablePercent>"));
    assert!(xml.contains("<ram:CalculatedAmount>0.00</ram:CalculatedAmount><ram:TypeCode>VAT</ram:TypeCode><ram:ExemptionReason>Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)</ram:ExemptionReason><ram:BasisAmount>200.00</ram:BasisAmount><ram:CategoryCode>AE</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-AE</ram:ExemptionReasonCode><ram:RateApplicablePercent>0.00</ram:RateApplicablePercent>"));
    assert!(xml.contains("<ram:TaxTotalAmount currencyID=\"EUR\">0.00</ram:TaxTotalAmount>"));
    assert!(xml.contains("<ram:ID schemeID=\"VA\">DE987654321</ram:ID>"));

    // without the buyer's and seller's VAT ids the XML is only a draft (BR-AE-02)
    let inv = vat_invoice(
        json!([{"description": "Bau", "quantity": 1, "price": 100, "taxCategory": "reverse-charge"}]),
        "",
    );
    let mut raw = vat_settings(json!({}));
    raw.sender.vat_id.clear();
    let (_, _, problems) = prepare_vat(&raw, &inv, false);
    assert_eq!(
        problems,
        vec![
            "seller VAT id is missing (BR-AE-02)",
            "buyer VAT id is missing (BR-AE-02)"
        ]
    );
}

#[test]
fn mixed_treatments_get_letters_and_a_legend() {
    let inv = vat_invoice(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxRate": 7},
            {"description": "B", "quantity": 1, "price": 100, "taxCategory": "exempt"},
            {"description": "C", "quantity": 1, "price": 100, "taxCategory": "reverse-charge"},
        ]),
        "DE987654321",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({})), &inv, true);
    assert!(problems.is_empty(), "{problems:?}");
    let totals = &data["totals"];
    assert_eq!(totals["gross"], "307,00\u{a0}€");
    assert_eq!(
        totals["legend"],
        "Tax category: S = standard rate, E = exempt, AE = reverse charge"
    );
    assert_eq!(totals["taxes"][0]["cat"], "S");
    let taxes: Vec<&str> = (0..3)
        .map(|i| data["items"][i]["tax"].as_str().unwrap())
        .collect();
    assert_eq!(taxes, ["7\u{a0}% S", "0\u{a0}% E", "0\u{a0}% AE"]);
    // one VAT breakdown per category
    assert_eq!(xml.matches("<ram:CalculatedAmount>").count(), 3);
}

#[test]
fn small_business_charges_no_vat_on_any_line() {
    let inv = vat_invoice(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxRate": 19},
            {"description": "B", "quantity": 1, "price": 50, "taxCategory": "reverse-charge"},
        ]),
        "",
    );
    let mut raw = vat_settings(json!({"vatScheme": "small-business"}));
    raw.sender.vat_id.clear();
    let (data, xml, problems) = prepare_vat(&raw, &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    let totals = &data["totals"];
    assert_eq!(totals["net"], "150,00\u{a0}€");
    assert_eq!(totals["gross"], "150,00\u{a0}€");
    assert_eq!(totals["smallBusiness"], true);
    assert_eq!(totals["exempt"], false);
    assert_eq!(totals["reverseCharge"], false);
    assert_eq!(totals["mixed"], false);
    assert!(!xml.contains("<ram:CategoryCode>S</ram:CategoryCode>"));
    assert!(!xml.contains("<ram:CategoryCode>AE</ram:CategoryCode>"));
    assert!(xml.contains("<ram:ExemptionReason>Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).</ram:ExemptionReason><ram:BasisAmount>150.00</ram:BasisAmount><ram:CategoryCode>E</ram:CategoryCode>"));
}

#[test]
fn credit_note_with_reverse_charge_stays_positive_in_the_xml() {
    let inv = vat_invoice(
        json!([{"description": "Bau", "quantity": 3, "price": 10, "taxCategory": "reverse-charge"}]),
        "DE987654321",
    );
    let raw = vat_settings(json!({}));
    let settings = json!({"locale": "de-de", "zugferd": true});
    let prepared = prepare(
        &raw,
        &settings,
        &inv,
        &mut json!({}),
        Some(("R-0", "2026-02-01")),
    );
    let xml = String::from_utf8(prepared.xml.unwrap().bytes).unwrap();
    assert!(xml.contains("<ram:TypeCode>381</ram:TypeCode>"));
    assert!(xml.contains(
        "<ram:BasisAmount>30.00</ram:BasisAmount><ram:CategoryCode>AE</ram:CategoryCode>"
    ));

    // the printed credit note shows the amounts negated
    let mut doc = json!({"items": [{}]});
    describe_items(false, &raw, &inv.items, true, &mut doc);
    assert_eq!(doc["totals"]["gross"], "-30,00\u{a0}€");
    assert_eq!(doc["totals"]["reverseCharge"], true);
}

#[test]
fn default_vat_notes_follow_the_document_language() {
    let inv = vat_invoice(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxCategory": "exempt"},
            {"description": "B", "quantity": 1, "price": 100, "taxCategory": "reverse-charge"},
        ]),
        "DE987654321",
    );
    let (_, xml, problems) = prepare_vat(&vat_settings(json!({"locale": "en-de"})), &inv, true);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(xml.contains("<ram:ExemptionReason>VAT exempt under § 4 UStG</ram:ExemptionReason>"));
    assert!(xml.contains(
        "<ram:ExemptionReason>Reverse charge: the recipient is liable for the VAT (§ 13b UStG)</ram:ExemptionReason>"
    ));

    let raw = vat_settings(json!({"locale": "en-de", "vatScheme": "small-business"}));
    let (_, xml, _) = prepare_vat(&raw, &inv, true);
    assert!(xml.contains("<ram:ExemptionReason>This supply is exempt from VAT under the small business scheme (§ 19 UStG).</ram:ExemptionReason>"));
    let mut e = Errors::default();
    let settings = crate::invoice::check_settings(&raw, &mut e).data;
    assert_eq!(settings["smallBusinessReason"], VAT_NOTES_EN.small_business);
    assert_eq!(settings["exemptionReason"], VAT_NOTES_EN.exemption);
    let settings = crate::invoice::check_settings(&vat_settings(json!({})), &mut e).data;
    assert_eq!(settings["reverseChargeReason"], VAT_NOTES_DE.reverse_charge);
    assert!(e.0.is_empty(), "{:?}", e.0);
}

#[test]
fn exemption_codes_are_sent_next_to_the_text() {
    let inv = vat_invoice(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxRate": 19},
            {"description": "B", "quantity": 1, "price": 50, "taxCategory": "exempt"},
            {"description": "C", "quantity": 1, "price": 20, "taxCategory": "reverse-charge"},
        ]),
        "DE987654321",
    );
    let raw = vat_settings(json!({
        "exemptionReason": "Steuerfrei nach § 4 Nr. 18 UStG",
        "exemptionReasonCode": "VATEX-EU-132-1G",
        "smallBusinessReasonCode": "VATEX-EU-132",
    }));
    let (_, xml, problems) = prepare_vat(&raw, &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    // the code follows the category (CII order), only on category E; AE keeps its own code
    assert!(xml.contains("<ram:ExemptionReason>Steuerfrei nach § 4 Nr. 18 UStG</ram:ExemptionReason><ram:BasisAmount>50.00</ram:BasisAmount><ram:CategoryCode>E</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-132-1G</ram:ExemptionReasonCode>"));
    assert!(xml.contains("<ram:CategoryCode>AE</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-AE</ram:ExemptionReasonCode>"));
    assert_eq!(xml.matches("ExemptionReasonCode>").count(), 4);

    // under the small-business scheme the § 19 code is used, not the § 4 one
    let mut raw = vat_settings(json!({
        "vatScheme": "small-business",
        "exemptionReasonCode": "VATEX-EU-132-1G",
        "smallBusinessReasonCode": "VATEX-EU-132",
    }));
    raw.sender.vat_id.clear();
    let (_, xml, problems) = prepare_vat(&raw, &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(xml.contains("<ram:CategoryCode>E</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-132</ram:ExemptionReasonCode>"));
    assert!(!xml.contains("VATEX-EU-132-1G"));
    assert!(!xml.contains("VATEX-EU-AE"));

    // an empty code sends none
    let raw = vat_settings(json!({"exemptionReasonCode": "", "smallBusinessReasonCode": ""}));
    let (_, xml, _) = prepare_vat(&raw, &inv, false);
    assert_eq!(xml.matches("ExemptionReasonCode>").count(), 2);
}

#[test]
fn exemption_codes_are_checked_against_the_allow_list() {
    let check = |extra: Value| {
        let mut e = Errors::default();
        crate::invoice::check_settings(&vat_settings(extra), &mut e);
        e.0
    };
    assert!(check(json!({})).is_empty());
    assert!(check(json!({"exemptionReasonCode": "", "smallBusinessReasonCode": ""})).is_empty());
    assert!(check(
        json!({"exemptionReasonCode": "VATEX-EU-143-1FA", "smallBusinessReasonCode": "VATEX-EU-309"})
    )
    .is_empty());
    for bad in [
        "VATEX-EU-AE",
        "VATEX-EU-O",
        "vatex-eu-132",
        " VATEX-EU-132",
        "§ 4",
    ] {
        let errors = check(json!({"exemptionReasonCode": bad, "smallBusinessReasonCode": bad}));
        assert_eq!(errors.len(), 2, "{bad}: {errors:?}");
        assert!(
            errors[0].starts_with("settings.exemptionReasonCode: must be one of: VATEX-EU-79-C,")
        );
        assert!(errors[1].starts_with("settings.smallBusinessReasonCode: must be one of:"));
    }
}

fn vat_invoice_to(items: Value, buyer_vat: &str, country: &str) -> Invoice {
    serde_json::from_value(json!({
        "number": "R-1", "date": "2026-03-01",
        "recipient": {"name": "Client SARL", "address": "Rue 5", "city": "75001 Paris",
            "vatId": buyer_vat, "country": country},
        "items": items,
    }))
    .unwrap()
}

#[test]
fn intra_community_supply_is_category_k_with_delivery_country() {
    let inv = vat_invoice_to(
        json!([{"description": "Ware", "quantity": 2, "price": 100, "taxCategory": "intra-community"}]),
        "FR12345678901",
        "fr",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({})), &inv, false);
    assert!(problems.is_empty(), "{problems:?}");
    let totals = &data["totals"];
    assert_eq!(totals["net"], totals["gross"]);
    assert_eq!(totals["intraCommunity"], true);
    assert_eq!(totals["export"], false);
    assert_eq!(totals["exempt"], false);
    assert_eq!(data["items"][0]["tax"], "0\u{a0}%");
    assert!(xml.contains("<ram:ExemptionReason>Steuerfreie innergemeinschaftliche Lieferung (§ 4 Nr. 1b i. V. m. § 6a UStG)</ram:ExemptionReason><ram:BasisAmount>200.00</ram:BasisAmount><ram:CategoryCode>K</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-IC</ram:ExemptionReasonCode><ram:RateApplicablePercent>0.00</ram:RateApplicablePercent>"));
    // BT-80 comes before the delivery event, the buyer address carries the country (BT-55)
    assert!(xml.contains("<ram:ApplicableHeaderTradeDelivery><ram:ShipToTradeParty><ram:PostalTradeAddress><ram:PostcodeCode>75001</ram:PostcodeCode><ram:LineOne>Rue 5</ram:LineOne><ram:CityName>Paris</ram:CityName><ram:CountryID>FR</ram:CountryID></ram:PostalTradeAddress></ram:ShipToTradeParty><ram:ActualDeliverySupplyChainEvent>"));
    assert!(xml.contains("<ram:CityName>Paris</ram:CityName><ram:CountryID>FR</ram:CountryID>"));
    // seller address (DE), buyer address and deliver-to address (FR)
    assert_eq!(xml.matches("<ram:CountryID>DE</ram:CountryID>").count(), 1);
    assert_eq!(xml.matches("<ram:CountryID>FR</ram:CountryID>").count(), 2);
}

#[test]
fn intra_community_supply_needs_vat_ids_and_an_eu_delivery_country() {
    let items = json!([{"description": "Ware", "quantity": 1, "price": 100, "taxCategory": "intra-community"}]);
    // no buyer VAT id, delivery inside Germany
    let (_, _, problems) = prepare_vat(
        &vat_settings(json!({})),
        &vat_invoice(items.clone(), ""),
        false,
    );
    assert_eq!(
        problems,
        vec![
            "buyer VAT id is missing (BR-IC-02)",
            "the delivery country must be an EU member state other than Germany (BR-IC-12)"
        ]
    );
    // a country outside the EU, no seller VAT id (only a tax number)
    let mut raw = vat_settings(json!({}));
    raw.sender.vat_id.clear();
    let (_, _, problems) = prepare_vat(&raw, &vat_invoice_to(items, "CH123", "CH"), false);
    assert_eq!(
        problems,
        vec![
            "seller VAT id is missing (BR-IC-02)",
            "the delivery country must be an EU member state other than Germany (BR-IC-12)"
        ]
    );
}

#[test]
fn export_is_category_g_with_its_code() {
    let inv = vat_invoice_to(
        json!([{"description": "Ware", "quantity": 1, "price": 100, "taxCategory": "export"}]),
        "",
        "US",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({"locale": "en-de"})), &inv, true);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(data["totals"]["export"], true);
    assert!(xml.contains("<ram:ExemptionReason>Tax-exempt export supply (§ 4 No. 1a in conjunction with § 6 UStG)</ram:ExemptionReason><ram:BasisAmount>100.00</ram:BasisAmount><ram:CategoryCode>G</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-G</ram:ExemptionReasonCode>"));
    assert!(!xml.contains("ShipToTradeParty"));
    assert!(xml.contains("<ram:CityName>Paris</ram:CityName><ram:CountryID>US</ram:CountryID>"));

    // BR-G-02: the seller needs a VAT id or a tax number
    let mut raw = vat_settings(json!({}));
    raw.sender.vat_id.clear();
    raw.sender.tax_nr.clear();
    let (_, _, problems) = prepare_vat(&raw, &inv, false);
    assert_eq!(
        problems,
        vec!["seller VAT id or tax number is missing (BR-S-02, BR-E-02, BR-G-02)"]
    );
}

#[test]
fn k_and_g_get_letters_a_legend_and_credit_notes_stay_positive() {
    let inv = vat_invoice_to(
        json!([
            {"description": "A", "quantity": 1, "price": 100, "taxRate": 19},
            {"description": "B", "quantity": 1, "price": 100, "taxCategory": "intra-community"},
            {"description": "C", "quantity": 3, "price": 10, "taxCategory": "export"},
        ]),
        "FR12345678901",
        "FR",
    );
    let (data, xml, problems) = prepare_vat(&vat_settings(json!({})), &inv, true);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        data["totals"]["legend"],
        "Tax category: S = standard rate, K = intra-community supply, G = export"
    );
    let taxes: Vec<&str> = (0..3)
        .map(|i| data["items"][i]["tax"].as_str().unwrap())
        .collect();
    assert_eq!(taxes, ["19\u{a0}% S", "0\u{a0}% K", "0\u{a0}% G"]);
    assert_eq!(xml.matches("<ram:CalculatedAmount>").count(), 3);

    let raw = vat_settings(json!({}));
    let prepared = prepare(
        &raw,
        &json!({"locale": "de-de", "zugferd": true}),
        &inv,
        &mut json!({}),
        Some(("R-0", "2026-02-01")),
    );
    let xml = String::from_utf8(prepared.xml.unwrap().bytes).unwrap();
    assert!(xml.contains("<ram:TypeCode>381</ram:TypeCode>"));
    assert!(xml.contains(
        "<ram:BasisAmount>100.00</ram:BasisAmount><ram:CategoryCode>K</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-IC</ram:ExemptionReasonCode>"
    ));
    assert!(xml.contains(
        "<ram:BasisAmount>30.00</ram:BasisAmount><ram:CategoryCode>G</ram:CategoryCode><ram:ExemptionReasonCode>VATEX-EU-G</ram:ExemptionReasonCode>"
    ));
}

#[test]
fn k_and_g_notes_are_required_and_the_country_is_checked() {
    let items: Vec<Item> = serde_json::from_value(
        json!([{"taxCategory": "intra-community"}, {"taxCategory": "export"}]),
    )
    .unwrap();
    let mut e = Errors::default();
    check_vat_notes(
        &vat_settings(json!({"intraCommunityReason": " ", "exportReason": ""})),
        &items,
        &mut e,
    );
    assert_eq!(
        e.0,
        vec![
            "settings.intraCommunityReason: is required",
            "settings.exportReason: is required"
        ]
    );
    let mut e = Errors::default();
    assert_eq!(crate::invoice::check_country(" fr ", "c", &mut e), "FR");
    assert_eq!(crate::invoice::check_country("", "c", &mut e), "DE");
    assert!(e.0.is_empty());
    crate::invoice::check_country("XX1", "recipient.country", &mut e);
    assert_eq!(
        e.0,
        vec!["recipient.country: must be an ISO 3166-1 alpha-2 country code such as DE or FR"]
    );
    assert_eq!(
        crate::invoice::country_label("FR", false).as_deref(),
        Some("Frankreich")
    );
    assert_eq!(crate::invoice::country_label("DE", true), None);
    assert_eq!(
        crate::invoice::country_label("JP", true).as_deref(),
        Some("JP")
    );
}
