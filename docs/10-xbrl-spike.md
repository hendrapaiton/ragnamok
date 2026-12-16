# 10. XBRL spike (basis of Phase 9): viable for exact numbers

Status: a one-off spike (Python) whose conclusion was implemented as the
product in Phase 9 (D37). Spike decision: D36.

## Method
The Azzindani/IDX_Financial_Statements dataset packages one giant ZIP
per year (`Financial_Statement_2025_Q2.zip`, 3.7 GB) containing
per-ticker/per-period archives: `…_XBRL.zip` (HTML rendering) and
`…_Instance.zip` (containing `instance.xbrl` + `Taxonomy.xsd`). The
spike downloaded ZIP entries per ticker via HTTP range requests
(reading the ZIP central directory at the tail, fetching the selected
entry bytes) for BBCA, TLKM, GOTO — ±450 KB total, not 3.7 GB.

## Findings
Instance structure is uniform and easy to parse (single-line XML from a
Fujitsu generator, meaningfully named contexts):

| Golden need | XBRL concept | Verified value |
|---|---|---|
| Total assets (all issuers) | `idx-cor:Assets`, context `CurrentYearInstant` 2025-03-31 | BBCA 1.533.763.445.000.000; TLKM 299.546.000.000.000; GOTO 43.740.723.000.000 — matches the PDFs |
| Current assets | `idx-cor:CurrentAssets` | GOTO 26.961.088.000.000 |
| Net income | `idx-cor:ProfitLoss`, context `CurrentYearDuration` | BBCA 14.146.990.000.000 |
| Interest income (banks) | `idx-cor:InterestIncome` | BBCA 24.366.718.000.000 |

- Explicit period contexts per fact (`CurrentYearInstant`,
  `PriorEndYearInstant`, `CurrentYearDuration`, `PriorYearDuration`) —
  no period-column ambiguity like in the PDFs.
- `decimals="-6"` and `unitRef="IDR"` attributes are consistent; values
  are full rupiah — million/billion presentation is dividing by the
  decimals scale.
- Entity name + issuer code are available as DEI facts (`EntityName`,
  `EntityCode`) — company mapping needs no filename guessing.
- Small size: instance ±2.1 MB (BBCA), compressed zip ±130 KB per issuer.

## Spike conclusion → Phase 9 implementation (D37)
**Viable, and since implemented:** the `zip` + `quick-xml` crates,
`xbrl.json` sync, deterministic company×concept×period router
(including the “jumlah aset” = `"Assets"` concept fix, D45), answers
printed by code with instance+concept+period citations. Non-numeric
questions still go through the PDF RAG path. Live result: 7/7 golden
numeric questions exact.
