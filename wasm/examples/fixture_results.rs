//! Emit native results for every fixture case for language binding replay.
use ricemath_conjunction_wasm::{FUNCTION_NAMES, Fault, Num, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;

fn bits(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn emit<T: Num>(
    out: &mut impl Write,
    name: &str,
    case: &str,
    input: &str,
    expected: &str,
    precision: &str,
) -> Result<()> {
    let function = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
        .ok_or_else(|| format!("unknown fixture function {name}"))?;
    let args = input
        .split_whitespace()
        .map(str::parse::<f64>)
        .collect::<core::result::Result<Vec<_>, _>>()?;
    let mut values = Vec::new();
    let (status, field, actual) = match call::<T>(u32::try_from(function)?, &args, &mut values) {
        Ok(()) => (0, String::new(), "-".to_owned()),
        Err(Fault::BadCall(reason)) => return Err(format!("{case}: BadCall: {reason}").into()),
        Err(Fault::Uncertain(code, ..)) => {
            return Err(format!("{case}: uncertain status {code}").into());
        }
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let field = String::from_utf8(
                d.field
                    .iter()
                    .take_while(|&&c| c != 0)
                    .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
                    .collect(),
            )?;
            let actual = match d.code % 256 {
                1 => format!("InvalidInput:{field}"),
                2 => "NoValue".to_owned(),
                3 => "NoConvergence".to_owned(),
                _ => return Err(format!("{case}: unexpected status {}", d.code).into()),
            };
            (d.code, field, actual)
        }
    };
    if actual != expected {
        return Err(format!("{case}: expected {expected}, got {actual}").into());
    }
    let field = if field.is_empty() { "-" } else { &field };
    writeln!(
        out,
        "R\t{precision}\t{function}\t{case}\t{}\t{}\t{status}\t{field}",
        bits(&args),
        bits(&values)
    )?;
    Ok(())
}

// The combined form takes `r = r2 - r1` and `C = c1 + c2`; its error names are `r` and `c`.
fn combined<'a>(input: &str, expected: &'a str) -> Result<(String, &'a str)> {
    let v = input
        .split_whitespace()
        .map(str::parse::<f64>)
        .collect::<core::result::Result<Vec<_>, _>>()?;
    let [
        a1,
        a2,
        a3,
        b1,
        b2,
        b3,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        d1,
        d2,
        d3,
        d4,
        d5,
        d6,
    ] = v[..]
    else {
        return Err("combined row needs 18 values".into());
    };
    let r = [b1 - a1, b2 - a2, b3 - a3];
    let c = [c1 + d1, c2 + d2, c3 + d3, c4 + d4, c5 + d5, c6 + d6];
    let text = r
        .into_iter()
        .chain(c)
        .map(|x| format!("{x:e}"))
        .collect::<Vec<_>>()
        .join(" ");
    let name = match expected {
        "InvalidInput:r1" | "InvalidInput:r2" => "InvalidInput:r",
        "InvalidInput:c1" | "InvalidInput:c2" => "InvalidInput:c",
        other => other,
    };
    Ok((text, name))
}

fn replay<T: Num>(
    out: &mut impl Write,
    source: &str,
    text: &str,
    precision: &str,
) -> Result<usize> {
    let mut count = 0;
    for (line_number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let columns: Vec<_> = line.split('\t').collect();
        if source.contains("ellipsoid") || source.contains("distance3") {
            let (name, cases) = columns.split_first().ok_or("empty cell row")?;
            // The batch form has no number in the module.
            if name.ends_with("_batch") {
                continue;
            }
            for (i, cell) in cases.iter().enumerate() {
                let mut parts = cell.split('|');
                let input = parts.next().ok_or("missing arguments")?;
                let errors = parts
                    .map(|p| p.split_whitespace().next().ok_or("missing error"))
                    .collect::<core::result::Result<Vec<_>, _>>()?;
                let expected = *errors.first().ok_or("missing results")?;
                if !errors.iter().all(|e| *e == expected) {
                    return Err("inconsistent ellipsoid errors".into());
                }
                let (input, expected) = if name.ends_with("_combined") {
                    combined(input, expected)?
                } else {
                    (input.to_owned(), expected)
                };
                emit::<T>(
                    out,
                    name,
                    &format!("{source}:{}:{i}", line_number + 1),
                    &input,
                    expected,
                    precision,
                )?;
                count += 1;
            }
        } else {
            let [name, variant, input, error, _, _, _, _] = columns.as_slice() else {
                return Err(format!("{source}: malformed fixture row").into());
            };
            emit::<T>(
                out,
                name,
                &format!("{source}:{}:{variant}", line_number + 1),
                input,
                error,
                precision,
            )?;
            count += 1;
        }
    }
    Ok(count)
}

fn main() -> Result<()> {
    let fixed_arity = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--fixed-arity") => true,
        Some(_) => return Err("expected --fixed-arity or no arguments".into()),
    };
    if std::env::args().nth(2).is_some() {
        return Err("unexpected extra argument".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! fixtures {
        ($($folder:literal, $file:literal);+ $(;)?) => { $(
            count += replay::<f64>(&mut out, concat!($file, ".tsv"),
                include_str!(concat!("../../tests/", $folder, "/", $file, ".tsv")), "f64")?;
            count += replay::<f32>(&mut out, concat!($file, "_f32.tsv"),
                include_str!(concat!("../../tests/", $folder, "/", $file, "_f32.tsv")), "f32")?;
        )+ };
    }
    fixtures!("fixtures", "values"; "data", "ellipsoid"; "data", "encounter_rtn";
        "data", "distance3"; "data", "pc_dilution"; "data", "pc_shape"; "data", "quantile"; "data", "rtn");
    // The Monte Carlo rows are valid for both precisions: one file serves f64 and f32.
    if !fixed_arity {
        let monte = include_str!("../../tests/data/monte_carlo.tsv");
        count += replay::<f64>(&mut out, "monte_carlo.tsv", monte, "f64")?;
        count += replay::<f32>(&mut out, "monte_carlo_f32.tsv", monte, "f32")?;
    }
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
