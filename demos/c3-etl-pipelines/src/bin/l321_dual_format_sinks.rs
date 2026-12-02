//! Lesson 3.2.1, "Dual-Format Sinks: Same Data, Two Files".
//! One transform pass feeds two writers: NDJSON for the dashboard and CSV for the data lake.
//! Both sinks take any `std::io::Write`, so files, stdout and in-memory buffers share one code path.
//! The run ends with a parity check: both outputs decode to the same records.
use c3_etl_pipelines::{extract_csv, transform, EnrichedFruit};
use std::io::Write;

const FRUIT_CSV: &str = "\
name,price,category,weight_kg
Apple,1.50,fruit,0.2
Banana,0.75,fruit,0.15
Mango,3.25,tropical,0.4
Durian,-5.00,tropical,1.2
Mystery,2.00,unknown,0.0";

/// NDJSON sink: one JSON object per line.
fn write_ndjson<W: Write>(out: &mut W, rows: &[EnrichedFruit]) -> std::io::Result<()> {
    for r in rows {
        serde_json::to_writer(&mut *out, r)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

/// CSV sink: header plus one line per record.
fn write_csv<W: Write>(out: W, rows: &[EnrichedFruit]) -> Result<(), csv::Error> {
    let mut w = csv::Writer::from_writer(out);
    for r in rows {
        w.serialize(r)?;
    }
    w.flush()?;
    Ok(())
}

fn main() {
    let raw = extract_csv(FRUIT_CSV).expect("CSV parse failed");
    let (enriched, errors) = transform(raw);
    for e in &errors {
        eprintln!("  WARN: {e}");
    }

    // One pass of data, two sinks. Swap the Vec for File::create("fruit.ndjson") to write to disk.
    let mut ndjson = Vec::new();
    write_ndjson(&mut ndjson, &enriched).expect("ndjson sink failed");
    let mut csv_out = Vec::new();
    write_csv(&mut csv_out, &enriched).expect("csv sink failed");

    let ndjson = String::from_utf8(ndjson).expect("utf-8");
    let csv_text = String::from_utf8(csv_out).expect("utf-8");
    println!("--- fruit.ndjson ---\n{ndjson}");
    println!("--- fruit.csv ---\n{csv_text}");

    // Parity: both files decode to the same record set.
    let from_ndjson: Vec<EnrichedFruit> = ndjson
        .lines()
        .map(|l| serde_json::from_str(l).expect("ndjson row"))
        .collect();
    let from_csv: Vec<EnrichedFruit> = csv::Reader::from_reader(csv_text.as_bytes())
        .deserialize()
        .map(|r| r.expect("csv row"))
        .collect();
    assert_eq!(from_ndjson.len(), from_csv.len(), "row count parity");
    assert_eq!(from_ndjson, from_csv, "field parity");
    println!(
        "parity: ndjson rows = {} = csv data rows = {} (skipped {})",
        from_ndjson.len(),
        from_csv.len(),
        errors.len()
    );
}
