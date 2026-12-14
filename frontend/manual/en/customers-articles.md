---
title: Customers and articles
description: Save customers and articles, add them to documents and import them from documents you have already created.
slug: customers-articles
counterpart: kunden-artikel
order: 8
updated: 2026-12-14
---

Do you often write to the same customers? Do you often sell the same services? Then save them once. After that, you add them to any document with one click.

## The "Customers & articles" page {#customers-articles-page}

Tap "Customers" in the navigation at the bottom. The page is called "Customers & articles". At the top you switch between "Customers" and "Articles". The number in brackets shows how many entries are saved.

Each list has a search field. Use it to find an entry quickly.

You can save up to 1,000 customers and 1,000 articles.

## Customers {#customers-articles-customers}

A customer is a saved recipient. It holds the same details as the "Recipient" step in the editor.

### Creating a new customer {#customers-articles-new-customer}

1. Choose "Customers" at the top.
2. Tap "New customer".
3. Fill in the fields. Only "Name" is required.
4. Tap "Save".

These are the fields:

- "Name"
- "Street / house number"
- "Postcode / city"
- "Country"
- "E-mail"
- "VAT ID": your customer's VAT identification number, for business customers only. See [Customer VAT ID](topic:customer-vat-id).
- "Leitweg ID / buyer reference": only needed for public authorities. See [Leitweg ID](topic:leitweg-id).

### Adding a customer to a document {#customers-articles-choose-recipient}

1. Open the "Recipient" step in the editor.
2. Tap "Choose saved recipient …".
3. Search for the customer and tap it.

The app then replaces all recipient fields with the saved details. The list shows at most 30 matches. If you have more customers, narrow the search.

### Saving a recipient directly {#customers-articles-save-recipient}

You can also save a customer directly in the editor. Enter the recipient and tap "Save recipient".

The app recognises a customer by name, street and city. If a customer with exactly these three details already exists, the app updates it and shows "Recipient updated.". Otherwise it creates a new customer and shows "Recipient saved.".

## Articles {#customers-articles-articles}

An article is a saved line. It can be a product or a service, for example "Consulting" per hour.

### Creating a new article {#customers-articles-new-article}

1. Choose "Articles" at the top.
2. Tap "New article".
3. Fill in the fields.
4. Tap "Save".

These are the fields:

- "Description": required
- "Unit": for example pieces, hours, days, months, years, flat rate, kg, m, km, m² or litres
- "Unit price (net)": the price without VAT
- "VAT": 19 %, 7 % or "0 % (tax exempt)"

The section [VAT rates](topic:vat-per-item) explains which rate fits.

### Adding an article to a document {#customers-articles-pick-article}

1. Open the "Items" step in the editor.
2. Tap "+ Article from list".
3. Search for the article and tap it.

The app adds a new line. It never overwrites existing lines. The quantity starts at 1. Change it afterwards.

On a delivery note the app takes only the description and the unit. A delivery note has no prices.

An article only remembers the VAT rate. For 0 % a document offers several choices, for example exempt or reverse charge. So check the "VAT" choice after adding the article. See the chapter [VAT](chapter:vat).

### Saving a line as an article {#customers-articles-save-article}

Below every line with a price you see "Save as article". Tap it. The app saves the line as an article.

The app recognises an article by description, unit and VAT rate. If an article with exactly these three details already exists, the app updates its price.

Example: you have the article "Consulting", hours, 19 %, €80.00. From July you charge €90.00. Enter "Consulting", hours, 19 % and €90.00 in a line. Tap "Save as article". From now on the article costs €90.00.

## Editing and deleting {#customers-articles-edit}

Every entry has a menu with "Edit" and "Delete".

If you change or delete a customer or article, your finished documents stay unchanged. An open draft does not change either. The app uses the new details only when you add the entry again.

## Importing from finished documents {#customers-articles-import}

Have you already created documents? Then you can import customers and articles from them. On the "Customers & articles" page, tap "Import from … documents". Instead of the dots you see the number of your documents.

This is what the app does:

- It imports the recipients of all documents as customers.
- It imports lines as articles, but only from documents with prices. Delivery notes and letters do not count.
- If an article appears several times, it takes the price from the newest document.
- Customers and articles you have already saved stay as they are. The app only adds what is missing.

At the end the app tells you how many recipients and articles it imported. You can repeat the import safely. If the app finds nothing new, it shows "No new recipients or articles found in the documents.".

## Where the data is kept {#customers-articles-storage}

Customers and articles are kept in this browser only. Our servers do not store them.

Customers and articles are part of the backup. When you restore a backup, the app adds missing customers and articles. Existing entries stay as they are. See the chapter [Backup and retention](chapter:backup-retention).
