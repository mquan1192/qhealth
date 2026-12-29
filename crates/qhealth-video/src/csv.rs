//! Just enough CSV: quoted fields with commas, doubled quotes and line breaks
//! (the descriptions of a Google Takeout have many), and a BOM.

/// The rows of a CSV text. Blank lines are skipped.
pub fn parse(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                push(&mut rows, std::mem::take(&mut row));
            }
            c => field.push(c),
        }
    }
    row.push(field);
    push(&mut rows, row);
    rows
}

fn push(rows: &mut Vec<Vec<String>>, row: Vec<String>) {
    if row.iter().any(|f| !f.trim().is_empty()) {
        rows.push(row);
    }
}

/// One line of CSV, with quotes where a field needs them.
pub fn line<S: AsRef<str>>(fields: &[S]) -> String {
    let mut out = fields
        .iter()
        .map(|f| {
            let f = f.as_ref();
            if f.contains(['"', ',', '\n', '\r']) {
                format!("\"{}\"", f.replace('"', "\"\""))
            } else {
                f.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_breaks_and_bom() {
        let rows = parse("\u{feff}a,\"b, \"\"c\"\"\",d\r\n\n1,\"hai\ndòng\",\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ["a", "b, \"c\"", "d"]);
        assert_eq!(rows[1], ["1", "hai\ndòng", ""]);
        assert_eq!(parse(&line(&rows[0]))[0], rows[0]);
    }
}
