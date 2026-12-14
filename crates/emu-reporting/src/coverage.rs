// SPDX-License-Identifier: AGPL-3.0-only
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};
pub fn manual(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut results = BTreeMap::new();
    for entry in fs::read_dir(root)? {
        let dir = entry?.path();
        if !dir.is_dir() {
            continue;
        }
        let (mut done, mut total) = (0, 0);
        for file in fs::read_dir(&dir)? {
            let path = file?.path();
            if !path.extension().is_some_and(|s| s == "md") {
                continue;
            }
            for line in fs::read_to_string(path)?.lines() {
                let pass = line.starts_with("- [x] ") || line.starts_with("- [X] ");
                done += usize::from(pass);
                total += usize::from(pass || line.starts_with("- [ ] "));
            }
        }
        results.insert(
            dir.file_name().unwrap().to_string_lossy().into_owned(),
            format!("{done}/{total}"),
        );
    }
    Ok(results)
}

pub fn scan_tests(dir: &Path, names: &mut BTreeSet<String>) -> io::Result<()> {
    for path in fs::read_dir(dir)? {
        let path = path?.path();
        if path.is_dir() {
            scan_tests(&path, names)?
        } else if path.extension().is_some_and(|s| s == "rs") {
            let text = fs::read_to_string(path)?;
            let mut test = false;
            for line in text.lines().map(str::trim) {
                if line.starts_with("#[test]") || line.starts_with("#[tokio::test") {
                    test = true;
                } else if test && let Some((_, tail)) = line.split_once("fn ") {
                    if let Some((name, _)) = tail.split_once('(') {
                        names.insert(name.to_string());
                    }
                    test = false;
                }
            }
        }
    }
    Ok(())
}

pub fn tests(names: &BTreeSet<String>, word: &str) -> String {
    if word.is_empty() {
        return "-".into();
    }
    let hits: Vec<_> = names.iter().filter(|n| n.contains(word)).collect();
    hits.first().map_or_else(
        || "-".into(),
        |first| format!("{} e.g. {}", hits.len(), first),
    )
}

pub fn save(path: &Path, report: String, check: bool) -> io::Result<()> {
    if check {
        if fs::read_to_string(path)?.replace("\r\n", "\n") != report {
            return Err(io::Error::other(
                "Datasheet baseline changed. Regenerate and review git diff.",
            ));
        }
        Ok(())
    } else {
        fs::write(path, report)
    }
}

#[test]
fn checks_without_overwriting() {
    let path = std::env::temp_dir().join(format!("coverage-{}.md", std::process::id()));
    std::fs::write(&path, "value\r\n").unwrap();
    save(&path, "value\n".into(), true).unwrap();
    assert!(save(&path, "changed".into(), true).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "value\r\n");
    std::fs::remove_file(path).unwrap();
}
