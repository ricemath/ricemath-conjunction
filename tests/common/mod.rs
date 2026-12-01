//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and returns
//! them as an `Err` with the text `failed rows`; a test unwraps the result. Route P is in the
//! test files. `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|option, field, args|`: the column `variant` is
//! `<field>` or `<option>/<field>` (`option` is `""` when there is none; `field` is `-` for a
//! function with one result), and `args` holds the numbers of the column `args` of the row
//! (separated by one space) in the order of the signature, a struct argument spread into its
//! fields. Examples: `|_, _, a| normal_interval(a[0], a[1])`, and for a struct result
//! `|_, f, a| closest_approach(states(a).0, states(a).1).and_then(|s| pick(&s, f))` with a
//! `pick` of the test file that returns `Err(Error::NoValue { .. })` for an unknown field.
//!
//! The helper uses no `panic!`, no `unwrap` and no indexing, so it compiles under the lint
//! tables also outside a test (an example can include it with `#[path]`).

use core::str::FromStr;
use std::fs;
use std::path::PathBuf;

use ricemath_conjunction::{Error, Float};

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// One parsed fixture file: the column names and the data rows (header lines `#` skipped).
struct Table {
    name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read(name: &str) -> Result<Self, String> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .ok_or_else(|| format!("{name}: no column line"))?
            .split('\t')
            .map(str::to_string)
            .collect();
        let mut rows = Vec::new();
        for l in lines {
            let f: Vec<String> = l.split('\t').map(str::to_string).collect();
            if f.len() != columns.len() {
                return Err(format!("{name}: bad row {l:?}"));
            }
            rows.push(f);
        }
        Ok(Self {
            name: name.to_string(),
            columns,
            rows,
        })
    }

    fn col(&self, column: &str) -> Result<usize, String> {
        self.columns
            .iter()
            .position(|c| c == column)
            .ok_or_else(|| format!("{}: no column {column}", self.name))
    }
}

fn cell(row: &[String], i: usize) -> Result<&str, String> {
    row.get(i)
        .map(String::as_str)
        .ok_or_else(|| format!("short row {row:?}"))
}

fn num(field: &str) -> Result<f64, String> {
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

/// The column indices of a fixture file.
struct Columns {
    function: usize,
    variant: usize,
    error: usize,
    o: usize,
    scale: usize,
    k: usize,
    x: usize,
    args: usize,
}

impl Columns {
    fn of(t: &Table) -> Result<Self, String> {
        Ok(Self {
            function: t.col("function")?,
            variant: t.col("variant")?,
            error: t.col("error")?,
            o: t.col("o")?,
            scale: t.col("scale")?,
            k: t.col("k")?,
            x: t.col("x")?,
            args: t.col("args")?,
        })
    }
}

/// Checks one row whose function result is `got`; adds to `report` and `failures`.
fn check_row<T: Float>(
    c: &Columns,
    r: &[String],
    got: Result<T, Error>,
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) -> Result<(), String> {
    let error = cell(r, c.error)?;
    if error != "-" {
        report.error_rows += 1;
        let ok = match error.strip_prefix("InvalidInput:") {
            Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            None => matches!(got, Err(Error::NoValue { .. })),
        };
        if !ok {
            failures.push(format!("{at}: expected {error}, got {got:?}"));
        }
        return Ok(());
    }
    let o = num(cell(r, c.o)?)?;
    let y = match got {
        Ok(y) => y.to_f64(),
        Err(err) => {
            failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
            return Ok(());
        }
    };
    let unit = T::EPSILON.to_f64() * num(cell(r, c.scale)?)?;
    let bound = num(cell(r, c.k)?)? * unit;
    let err = (y - o).abs();
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    if err.is_nan() || err > bound {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {err:e}, bound {bound:e}"
        ));
    }
    let x = cell(r, c.x)?;
    if x != "-" {
        let x = num(x)?;
        report.x_rows += 1;
        let dx = (y - x).abs();
        if dx.is_nan() || dx > bound + (x - o).abs() {
            failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
        }
    }
    Ok(())
}

/// Replays every row of `function` through `f(option, field, args)` and returns the counts, or
/// the list of failed rows.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give exactly
///   `o`; `eps` is the machine epsilon of `T`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
///
/// # Errors
///
/// The text `<file>: <n> failed rows:` and one line for each failed check; or a text that
/// names a fixture file that cannot be read.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
where
    T: Float + FromStr,
    F: Fn(&str, &str, &[T]) -> Result<T, Error>,
{
    let t = Table::read(if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    })?;
    let c = Columns::of(&t)?;
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in &t.rows {
        if cell(r, c.function)? != function {
            continue;
        }
        report.rows += 1;
        let mut args = Vec::new();
        for text in cell(r, c.args)?.split(' ') {
            args.push(
                text.parse::<T>()
                    .map_err(|_| format!("bad argument {text:?}"))?,
            );
        }
        let variant = cell(r, c.variant)?;
        let (option, field) = variant.rsplit_once('/').unwrap_or(("", variant));
        let at = format!("{} {function} variant={variant} args={args:?}", t.name);
        check_row(
            &c,
            r,
            f(option, field, &args),
            &at,
            &mut report,
            &mut failures,
        )?;
    }
    if report.rows == 0 {
        return Err(format!("{}: no rows of {function}", t.name));
    }
    if report.error_rows + report.x_rows > 2 * report.rows || report.worst.is_nan() {
        return Err(format!("{}: inconsistent counts {report:?}", t.name));
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!(
            "{}: {} failed rows:\n{}",
            t.name,
            failures.len(),
            failures.join("\n")
        ))
    }
}
