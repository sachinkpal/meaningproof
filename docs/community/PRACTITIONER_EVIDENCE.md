# Practitioner evidence

Public reports of data whose meaning changed during storage, export or transformation. Collected on 2026-12-03 to find out whether the problem MeaningProof addresses is real and recurring. This is a small, hand-collected sample. It shows that the defect classes occur; it says nothing about how often they occur, how costly they are, or whether anyone wants this tool.

## Method and classes

Sources queried: GitHub issue search, the Stack Exchange API (Stack Overflow), the Hacker News search API, and direct page reads. Reddit and ERP or PIM vendor forums were not searched (Reddit blocks automated access from the machine used; the block was not bypassed). Broad GitHub queries returned many unrelated or auto-generated issues; those were discarded. Only items whose opening text was read are listed. Items marked "read in part" were judged from the title and the start of the text.

| Class | Meaning |
|---|---|
| A | A person or organization reports the defect observed in a running system or real data. This is an observed defect, not a measured business loss. |
| B | A technical discussion or review finding of a defect, with no report that it occurred in production data. |
| C | A hypothetical or how-to example. Not counted as pain evidence. |
| D | An unverified inference. None is listed. |

A class was never raised to fit a theme. Hypothetical examples (class C) are not counted as evidence of practitioner pain.

## Summary

| Theme | A | B | C | Total |
|---|---|---|---|---|
| Identifier preservation | 7 | 2 | 1 | 10 |
| Financial scaling | 3 | 4 | 1 | 8 |
| Decimal precision and rounding | 1 | 4 | 1 | 6 |
| Quantity conversion and unit scale | 3 | 2 | 0 | 5 |
| Spreadsheet or malformed-input loss | 1 | 0 | 0 | 1 |
| Total | 15 | 12 | 3 | 30 |

Three of the 15 class A items (rows 28, 29 and 30) are historical and are not data-pipeline cases. Excluding them, 12 class A items concern identifiers, payment scaling, floating-point prices, and a unit-of-measure mismatch in published health data.

**No evidence found** (a gap in this search, not proof of absence): pack-size or product-identity changes in PIM and ERP integration; missing or altered constraints; a schema-valid file reported to carry wrong meaning. The last gap matters most, because it is the case MeaningProof is designed for. The identifier and scaling reports show values changing; they do not show that a schema check passed while the meaning was wrong.

## Identifier preservation

| # | Class | Date | Source | What is reported |
|---|---|---|---|---|
| 1 | A | 2026-11-27 | https://github.com/MahoCommerce/maho/issues/2038 | Product CSV export of a text GTIN attribute loses the leading zero (`084878490002`) and adds a `.0` suffix. |
| 2 | A | 2026-01-29 | https://github.com/GreenmaskIO/greenmask/issues/394 | A database dump tool treats a VARCHAR GTIN `00001402417161` as numeric and strips leading zeros (v0.2.15, PostgreSQL 16). |
| 3 | A | 2026-11-09 | https://github.com/grauwen/utl-x/issues/8 | An XML-to-JSON transformer turns `0100031012` into `100031012` and long barcodes lose digits (double precision). |
| 4 | A | 2026-11-12 | https://github.com/OffCrazyFreak/Disscount/issues/713 | The owner finds the same product saved under a code and under the same code with leading zeros, creating duplicates. |
| 5 | A | 2024-10-24 | https://stackoverflow.com/questions/79119427/ean-13-with-leading-0-is-being-interpreted-with-upca | A scanner plugin returns an EAN-13 with a leading 0 as a UPC-A code in a production app. |
| 6 | A | 2013-01-04 | https://stackoverflow.com/questions/14162411/preventing-ms-excel-from-stripping-leading-zeros-with-php-5-3 | A generated CSV opens in Excel with `0078` as `78` and the EAN-13 in exponent form. |
| 7 | A | 2018-02-19 | https://stackoverflow.com/questions/48860765/odoo-10-qweb-barcode-generator-ean13-missing-leading-zero | An Odoo report prints barcode `0200000100094` with 12 digits. |
| 8 | B | 2014-02-25 | https://stackoverflow.com/questions/21999566/com-google-zxing-client-android-scan-removes-leading-zeroes-on-scan | Scanner intent removes leading zeros. Read in part; may be class A. |
| 9 | C | 2018-03-31 | https://stackoverflow.com/questions/49580190/python-csv-writer-how-to-write-upc-code-with-leading-zero-as-string | How-to with sample UPC values; no reported incident. |
| 10 | B | 2026-10-17 | https://github.com/storytold/gridcraft/issues/1808 | Feature request for a CSV import option that keeps all fields as text. Read in part. |

## Financial scaling

| # | Class | Date | Source | What is reported |
|---|---|---|---|---|
| 11 | A | 2026-08-11 | https://github.com/InvoicePlane/InvoicePlane/issues/1677 | A Stripe integration multiplies amounts by 100 for zero-decimal currencies (JPY, KRW, CLP); the customer is charged 100 times the invoice total. |
| 12 | A | 2026-06-09 | https://github.com/Paymenter/Paymenter/issues/1258 | A Stripe gateway hardcodes `* 100`; a product priced at 80 JPY results in a charge of 8000. |
| 13 | B | 2026-10-07 | https://github.com/bharathmay-boop/invoice-ingester/issues/198 | Design note: the currency exponent is not always 2 (JPY 0, KWD and BHD 3). Preventive; no incident. |
| 14 | B | 2026-10-27 | https://github.com/QWED-AI/qwed-ucp/issues/50 | Maintainer audit: three-decimal ISO 4217 currencies are checked at two decimals, so a KWD total 3 fils too high verifies; IDR and CLP are swapped. |
| 15 | B | 2026-11-04 | https://github.com/propensive/soundness/issues/2378 | Owner audit: a currency table gives every currency modulus 100, including JPY, KRW and CLP. |
| 16 | B | 2026-10-16 | https://github.com/DistinctCodes/ManageHub/issues/1995 | Money inputs parsed as floats instead of minor units. Read in part. |
| 17 | A | 2026-02-22 | https://github.com/lnflash/flash/issues/282 | The issue states that users see incorrect JMD amounts and precision truncation in a wallet app. Written by a contributor drafting a bounty; the claim was not independently verified. |
| 18 | C | undated | https://docs.stripe.com/currencies | Vendor documentation on zero-decimal currencies. A reference for the rule, not an incident. |

## Decimal precision and rounding

| # | Class | Date | Source | What is reported |
|---|---|---|---|---|
| 19 | A | 2026-10-07 | https://github.com/dusannd/fitpass-clone-backend/issues/25 | The owner finds that price `19.99` stored as a float gives `1998.9999999999998`, `int()` truncates it, and 1998 is sent to the payment provider. Own code; no customer report. |
| 20 | B | 2026-03-08 | https://github.com/vectordotdev/vrl/issues/1692 | A data-pipeline language has no way to preserve full numeric precision; the request says data is silently corrupted. |
| 21 | B | 2026-10-12 | https://github.com/NaimElijah/Ticketeer/issues/73 | Proposal to represent money as integer minor units instead of `double`. Title read only. |
| 22 | B | 2026-11-07 | https://github.com/christian4747/price-tracker/issues/214 | Proposal to store prices and percentages as exact decimals. Title read only. |
| 23 | B | 2014-11-06 | https://stackoverflow.com/questions/26764807/why-decimal-float-should-be-used-in-financial-calculations-while-it-has-rounding | Conceptual discussion of decimal versus float for money. |
| 24 | C | 2013-09-12 | https://stackoverflow.com/questions/18750641/calculate-a-tip-total-without-rounding-errors-python | Rounding how-to with a tip example. |

## Quantity conversion and unit scale

| # | Class | Date | Source | What is reported |
|---|---|---|---|---|
| 25 | A | 2022-01-12 | https://github.com/ebmdatalab/open-nhs-hospital-use-data/issues/29 | Maintainer analysis of real NHS usage data: unit-of-measure mismatches between datasets (mg versus g, IU versus mg, mmol versus mg) make totals wrong unless mapped. |
| 26 | B | 2026-07-23 | https://github.com/microsoft/BCApps/issues/9678 | A Business Central warehouse journal forces the base unit of measure at non-directed locations. An ERP behavior bug, not a data-mapping case. |
| 27 | B | 2026-12-01 | https://github.com/kvn8888/OpenFoodJournal/issues/202 | Request to reject contradictory serving-unit mappings. Title read only. |
| 28 | A, historical | n/a | https://science.nasa.gov/mission/mars-climate-orbiter/ | NASA page: loss of Mars Climate Orbiter attributed to a failure to translate English units to metric. Not a data-pipeline case. |
| 29 | A, historical | n/a | https://en.wikipedia.org/wiki/Gimli_Glider | Encyclopedia article: pounds and kilograms of fuel confused. Secondary source; aviation. |

## Spreadsheet or malformed-input loss

| # | Class | Date | Source | What is reported |
|---|---|---|---|---|
| 30 | A, historical | 2020 | https://www.bbc.com/news/technology-54423988 | BBC: nearly 16,000 coronavirus cases went unreported in England because of data handling in Excel. Only the figure was read; the technical cause was not confirmed from the extracted text and is not asserted. |

## Limits

- Hand-collected from a few searches on one day; not a systematic review.
- Relevance was judged from titles and opening text. Rows 8, 10, 16, 21, 22 and 27 were not read in full.
- A single search tool call can miss relevant items; absence of a theme is not evidence that it does not occur.
- Items 11 and 12 are defects in payment code, closest to the scaling theme but not source-to-target mappings.
- The Genome Biology article on spreadsheet gene-name corruption returned a bot challenge page and was not read, so it is not cited.
- Reports describe observed defects. None measures cost, frequency, or whether a verification tool would have caught them.
