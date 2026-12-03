# Interview guide: supply-chain product data

Purpose: find out whether product data changes meaning when it moves between systems, how often, at what cost, how it is caught today, and who owns the problem. The goal is past incidents, not opinions about MeaningProof. No interviews have been conducted; no findings exist.

Record answers with [INTERVIEW_FINDINGS_TEMPLATE.md](INTERVIEW_FINDINGS_TEMPLATE.md). Obtain consent before taking notes; never record employer-confidential details, names of customers, or product data.

## Participants

Supply-chain technology professionals; Product Information Management (PIM) specialists; ERP integration engineers; technology teams at manufacturers and distributors; retail product-data professionals; data quality and governance professionals. Prefer people who do not know the founder personally. Target 8 to 10 interviews, plus a secondary group of AI platform engineers if available. Counts are qualitative signals only.

## Rules for the interviewer

- Do not describe or demonstrate the product until the last five minutes, and only if asked.
- Ask about specific past events, not future intentions. Replace "would you" with "when did you last".
- Do not suggest answers (for example do not name unit conversions or GTINs before the participant does).
- Do not accept praise or "that would be useful" as evidence; ask for the last example.
- Do not promise anything, including a pilot, a price or a roadmap.

## Script (30 minutes)

| Minutes | Segment |
|---|---|
| 0-3 | Introduction, purpose, consent for notes, confidentiality. |
| 3-8 | Context questions 1-3. |
| 8-20 | Incident questions 4-8. Stay on the most recent concrete incident. |
| 20-25 | Detection and tooling questions 9-11. |
| 25-28 | Sharing and pilot questions 12-14. |
| 28-30 | Referrals, thanks, what happens with the notes. |

Questions:

1. Which systems exchange product data in your organization (ERP, PIM, supplier or retailer portals, marketplaces, data warehouse)? Who owns each?
2. Which product attributes are transformed or mapped on the way (identifiers, weights, dimensions, pack sizes, units, classifications, names)?
3. How are product identity (SKU, GTIN or other identifiers) and critical attributes kept consistent across systems today?
4. Tell me about the most recent time a product value or its meaning differed between two systems in a way that mattered. What happened?
5. What exactly was wrong (field, values, unit, type, missing data)? How did it arise (mapping, import, manual edit, supplier file)?
6. How was it found, how long after it arose, and by whom?
7. What was the business impact (returns, shipping cost, compliance, listing errors, rework time, customer complaints)? Do you have a number or an estimate, and how reliable is it?
8. How often has something like this happened in the last 12 months? Which kind was hardest to detect?
9. What checks existed at the time (schema validation, SQL, dbt tests, data quality tools, PIM rules, manual review)? Why did they not catch it?
10. What do you do now to prevent a repeat, who maintains it, and how much effort does it take?
11. What remains difficult to detect or prove today?
12. Could you share a sanitized example (field names, structure and a few made-up values are enough)? What would need to be removed?
13. If a small, controlled trial of an independent checker on sanitized data were proposed, what would your organization need to approve it, and who decides? Do not describe the checker in detail.
14. Who owns this problem and any budget for fixing it? Who would authorize adopting a new tool?

Closing: Who else has seen incidents like this? Is it acceptable to contact them with your name?

## After the interview

Fill the findings template within 24 hours, quoting the participant verbatim where possible. Assign the evidence level (L0 to L5) using the definitions in [MVP_ACCEPTANCE_AND_PILOT.md](../validation/MVP_ACCEPTANCE_AND_PILOT.md). Mark every statement as fact (stated by the participant about a specific event), assumption or hypothesis (interviewer's inference).
