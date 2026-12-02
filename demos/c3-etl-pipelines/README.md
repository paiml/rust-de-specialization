# Course 3: ETL Pipelines in Rust — demo code

Every lesson demo is a binary in `src/bin/`, named after its lesson number. Run one with:

```bash
cargo run -p c3-etl-pipelines --bin <name>
```

| Lesson | Video | Binary |
|---|---|---|
| 1.2.1 | When Row 847 Is Garbage | `l121_garbage_row_does_not_abort` |
| 1.2.3 | Files, Stdin, Byte Slices: The Read Trait | `l123_read_trait_one_code_path` |
| 2.1.1 | The Totality Contract: Zero Data Loss | `l211_totality_accepted_plus_rejected` |
| 2.1.2 | Validation and Rejection | `l212_validation_reports_all_defects` |
| 2.1.3 | Normalizing Fields: Dollars to Cents | `l213_normalization_idempotent` |
| 2.2.1 | Deriving Computed Columns | `l221_computed_columns_exact_cents` |
| 3.2.1 | Dual-Format Sinks: Same Data, Two Files | `l321_dual_format_sinks` |
| 4.1.1 | Wiring E→T→L in main | `l411_capstone_scenario_and_exit_code` |

The full pipeline (extract, transform, load to NDJSON) is `src/main.rs`: `cargo run -p c3-etl-pipelines`.
