// SPDX-License-Identifier: AGPL-3.0-only

use std::{collections::HashSet, io};

pub type Row<'a> = (usize, Vec<&'a str>);
/// Iterate nonblank rows, checking header width and retaining physical line numbers.
pub fn rows<'a>(
    file: &'a str,
    text: &'a str,
) -> io::Result<impl Iterator<Item = io::Result<Row<'a>>> + 'a> {
    let mut lines = text.lines().enumerate();
    let (_, header) = lines
        .next()
        .filter(|(_, h)| !h.trim().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{file}:1: missing header"),
            )
        })?;
    let width = header.split('\t').count();
    Ok(lines
        .filter(|(_, line)| !line.trim().is_empty())
        .map(move |(i, line)| {
            let cells: Vec<_> = line.split('\t').map(str::trim).collect();
            if cells.len() != width {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "{file}:{}: expected {width} fields, got {}",
                        i + 1,
                        cells.len()
                    ),
                ));
            }
            Ok((i + 1, cells))
        }))
}

/// Header and types are space-separated. Key is the unique prefix width (zero permits repeats).
pub struct Table {
    pub file: &'static str,
    pub header: &'static str,
    pub key: usize,
    pub types: &'static str,
}

impl Table {
    pub fn parse(&self, text: &str) -> io::Result<Vec<Vec<String>>> {
        let mut lines = text
            .trim_start_matches('\u{feff}')
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
        let columns: Vec<_> = self.header.split_whitespace().collect();
        let types: Vec<_> = self.types.split_whitespace().collect();
        let invalid = |line: usize, field: &str, reason: &str| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}:{}:{field}: {reason}", self.file, line + 1),
            )
        };
        if columns.is_empty()
            || types.len() != columns.len()
            || self.key > columns.len()
            || types.iter().enumerate().any(|(i, k)| {
                !matches!(
                    *k,
                    "text" | "u8" | "u16" | "u32" | "i16" | "i32" | "i64" | "f32" | "f64"
                ) || (i < self.key && matches!(*k, "f32" | "f64"))
            })
        {
            return Err(invalid(0, "schema", "invalid column types or key width"));
        }
        let (index, header) = lines
            .next()
            .ok_or_else(|| invalid(0, "header", "missing header"))?;
        if header.split('\t').ne(columns.iter().copied()) {
            return Err(invalid(
                index,
                "header",
                &format!("expected {}", self.header),
            ));
        }
        let mut keys = HashSet::new();
        let mut rows = Vec::new();
        for (index, line) in lines {
            let row: Vec<_> = line.split('\t').map(|s| s.trim().to_owned()).collect();
            if row.len() != columns.len() {
                return Err(invalid(
                    index,
                    columns.get(row.len()).unwrap_or(&"row"),
                    &format!("expected {} columns, got {}", columns.len(), row.len()),
                ));
            }
            let mut key = Vec::with_capacity(self.key);
            for (i, (cell, kind)) in row.iter().zip(&types).enumerate() {
                let valid = match *kind {
                    "text" => true,
                    "u8" => cell.parse::<u8>().is_ok(),
                    "u16" => cell.parse::<u16>().is_ok(),
                    "u32" => cell.parse::<u32>().is_ok(),
                    "i16" => cell.parse::<i16>().is_ok(),
                    "i32" => cell.parse::<i32>().is_ok(),
                    "i64" => cell.parse::<i64>().is_ok(),
                    "f32" => cell.parse::<f32>().is_ok_and(f32::is_finite),
                    "f64" => cell.parse::<f64>().is_ok_and(f64::is_finite),
                    _ => unreachable!("unknown field type"),
                };
                if !valid {
                    return Err(invalid(index, columns[i], &format!("expected {kind}")));
                }
                if i < self.key {
                    if cell.is_empty() {
                        return Err(invalid(index, columns[i], "empty key"));
                    }
                    key.push(if *kind == "text" {
                        cell.clone()
                    } else {
                        cell.parse::<i64>()
                            .map_or_else(|_| cell.clone(), |v| v.to_string())
                    });
                }
            }
            if self.key != 0 && !keys.insert(key) {
                return Err(invalid(
                    index,
                    &columns[..self.key].join(","),
                    "duplicate key",
                ));
            }
            rows.push(row);
        }
        Ok(rows)
    }
}

#[test]
fn contracts() {
    let t = Table {
        file: "x",
        header: "id v",
        key: 1,
        types: "u16 f32",
    };
    assert!(t.parse("id\tv\n01\t1\n1\t2").is_err());
    assert!(t.parse("id\tv\n1\tNaN").is_err());
    assert!(t.parse("id\tv\n1\t2").is_ok());
    assert!(Table { types: "u8", ..t }.parse("id\tv").is_err());
    let mut it = rows("x", "a\tb\n\n1\t2\n3").unwrap();
    assert_eq!(it.next().unwrap().unwrap().0, 3);
    assert!(it.next().unwrap().unwrap_err().to_string().contains("x:4"));
}
