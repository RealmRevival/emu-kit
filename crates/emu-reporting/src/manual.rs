// SPDX-License-Identifier: AGPL-3.0-only
//! Build the manual playtest register. Only a human can record a pass.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Cases = BTreeMap<String, BTreeSet<String>>;

pub fn add(c: &mut Cases, group: &str, key: impl ToString, actions: &[&str]) {
    let key = key.to_string();
    assert!(!key.trim().is_empty() && !key.contains(['\n', '`', '\r']));
    for action in actions {
        c.entry(group.into())
            .or_default()
            .insert(format!("`{key}` {action}"));
    }
}
pub fn tsv(path: &str, mut load: impl FnMut(&[&str])) -> Result<()> {
    for line in fs::read_to_string(path)?
        .lines()
        .skip(1)
        .filter(|l| !l.is_empty())
    {
        load(&line.split('\t').collect::<Vec<_>>());
    }
    Ok(())
}
fn previous(dir: &Path) -> Result<BTreeMap<String, bool>> {
    let mut old = BTreeMap::new();
    if dir.exists() {
        for file in fs::read_dir(dir)? {
            let path = file?.path();
            if path.extension().is_none_or(|s| s != "md") || path.ends_with("README.md") {
                continue;
            }
            for line in fs::read_to_string(&path)?
                .lines()
                .filter(|s| s.starts_with("- ["))
            {
                let (mark, id) = line.split_once("] ").ok_or("Malformed checklist")?;
                let passed = match mark {
                    "- [x" | "- [X" => true,
                    "- [ " => false,
                    _ => return Err("Unknown checkbox state".into()),
                };
                if old.insert(id.to_string(), passed).is_some() {
                    return Err(format!("Duplicate case in {path:?}: {id}").into());
                }
            }
        }
    }
    Ok(old)
}
pub type Labels = BTreeMap<(String, String), String>;
pub fn valid(value: &str) -> bool {
    let s = value.trim();
    !s.is_empty()
        && s.len() <= 90
        && !s.contains(['<', '>', '\n', '\r', '\t', '`'])
        && !s.starts_with('@')
        && !matches!(s, "TBA" | "None" | "TBD")
}
fn named(
    resolve: &impl Fn(&str, &str) -> Option<String>,
    group: &str,
    case: &str,
) -> Option<String> {
    let (key, action) = case.strip_prefix('`')?.split_once("` ")?;
    let label = match group {
        "Session" | "Social" | "Party" | "Inventory" | "Combat" | "Launcher" => key.to_owned(),
        _ => resolve(group, key)?,
    };
    let label = label.replace('|', "/");
    Some(format!("`{label}` {action} <!-- {key} -->"))
}
pub fn render(
    dir: &Path,
    mut cases: Cases,
    command: &str,
    source: &str,
    resolve: impl Fn(&str, &str) -> Option<String>,
) -> Result<()> {
    let mut index = format!(
        "# Manual playtests\n\nOnly mark a box after observing that exact result in the desktop client. Edit the relevant page on GitHub and change `[ ]` to `[x]`. Include the build, class, server revision and evidence in the commit or linked issue. Leave untested, blocked and failing checks open. Clear a pass on regression.\n\nSearch by the English name displayed in the game. The [coverage report](coverage.md) shows how many source checks have names. Technical keys are hidden in Markdown comments. Entries without an identified label are excluded from the named totals. Some entries are candidates pending implementation. Use the first and last names below to find a page. Refresh counts from the workspace root with `{command} -- --summary`. Omit `-- --summary` to include new cases {source}. Regeneration keeps previous cases and their marks. Change only the boxes on generated pages.\n\n| Area | Passed | Total |\n|---|---:|---:|\n"
    );
    if dir.exists() {
        for entry in fs::read_dir(dir)? {
            let e = entry?;
            if e.file_type()?.is_dir() {
                cases
                    .entry(e.file_name().into_string().map_err(|_| "Invalid folder")?)
                    .or_default();
            }
        }
    }
    let refresh_coverage = cases.values().any(|ids| !ids.is_empty());
    let mut coverage = String::from(
        "# Check generation coverage\n\n[Playtest progress](README.md)\n\nA candidate is an action on a source entry. The count includes internal references, variants and entries without a usable English name. Named checks are generated for testers. Only the playtest register records human results. Older checks are retained even when a source entry disappears.\n\n| Area | Candidates | Named | Unresolved |\n|---|---:|---:|---:|\n",
    );
    let mut total = 0;
    let mut passed = 0;
    let mut files = Vec::new();
    for (group, ids) in cases {
        if group.is_empty() || group == "." || group == ".." || group.contains(['/', '\\', ':']) {
            return Err("Expected a single group name".into());
        }
        let folder = dir.join(&group);
        let mut rows = previous(&folder)?;
        // Localized names may change across builds. Match by action and hidden source key.
        let mut existing = BTreeMap::new();
        for row in rows.keys() {
            if let Some((_, identity)) = row.rsplit_once("` ")
                && existing.insert(identity.to_owned(), row.clone()).is_some()
            {
                return Err(format!("Ambiguous checklist identity in {group}: {identity}").into());
            }
        }
        let candidates = ids.len();
        let mut resolved = 0;
        for id in ids {
            if let Some(row) = named(&resolve, &group, &id) {
                resolved += 1;
                let identity = row.rsplit_once("` ").unwrap().1;
                let mark = existing
                    .remove(identity)
                    .and_then(|old| rows.remove(&old))
                    .unwrap_or_default();
                rows.insert(row, mark);
            }
        }
        coverage += &format!(
            "| {group} | {candidates} | {resolved} | {} |\n",
            candidates - resolved
        );
        if rows.is_empty() {
            continue;
        }
        let n = rows.values().filter(|&&v| v).count();
        passed += n;
        total += rows.len();
        index += &format!("| [{group}]({group}/README.md) | {n} | {} |\n", rows.len());
        let mut list = format!(
            "# {group}\n\n[All checks](../README.md)\n\n| Page | First | Last | Passed | Total |\n|---|---|---|---:|---:|\n"
        );
        let mut sorted: Vec<_> = rows.into_iter().collect();
        sorted.sort_by_cached_key(|r| r.0.to_lowercase());
        let mut directory = BTreeMap::<String, (BTreeSet<usize>, usize, usize)>::new();
        for (i, page) in sorted.chunks(175).enumerate() {
            let name = format!("{:04}.md", i + 1);
            let mut body = format!(
                "# {group} / {}\n\n[Pages](README.md) · [Instructions](../README.md)\n\n",
                i + 1
            );
            for (id, done) in page {
                if matches!(
                    group.as_str(),
                    "Quests"
                        | "Quest-steps"
                        | "Dungeon-zones"
                        | "Dungeon-maps"
                        | "Skills"
                        | "Classes"
                ) || group.starts_with("Skills-")
                {
                    let label = id.split('`').nth(1).ok_or("Missing display name")?;
                    let title = match group.as_str() {
                        "Quest-steps" | "Dungeon-maps" | "Skills" => {
                            label.rsplit_once(" / ").map_or(label, |(v, _)| v)
                        }
                        _ => label,
                    };
                    let entry = directory.entry(title.to_owned()).or_default();
                    entry.0.insert(i + 1);
                    entry.1 += usize::from(*done);
                    entry.2 += 1;
                }
                body += &format!("- [{}] {id}\n", if *done { 'x' } else { ' ' });
            }
            let key = |i: usize| page[i].0.split('`').nth(1).unwrap();
            list += &format!(
                "| [{}]({name}) | {} | {} | {} | {} |\n",
                i + 1,
                key(0),
                key(page.len() - 1),
                page.iter().filter(|p| p.1).count(),
                page.len()
            );
            files.push((folder.join(name), body));
        }
        if !directory.is_empty() {
            list += "\n## Find by name\n\nSearch for a name and click it to open the checklist. The numbers show manual passes out of all checks for that name.\n\n";
            let mut entries: Vec<_> = directory.into_iter().collect();
            entries.sort_by_cached_key(|(title, _)| title.to_lowercase());
            for (title, (pages, done, total)) in entries {
                let mut pages = pages.into_iter();
                let first = pages.next().expect("Indexed names always have a page");
                list += &format!("- [`{title}`]({first:04}.md) ({done}/{total})");
                for page in pages {
                    list += &format!(" [continued]({page:04}.md)");
                }
                list.push('\n');
            }
        }
        files.push((folder.join("README.md"), list));
    }
    index += &format!("| **Total** | **{passed}** | **{total}** |\n");
    if refresh_coverage {
        files.push((dir.join("coverage.md"), coverage));
    }
    files.push((dir.join("README.md"), index));
    for (path, text) in files {
        if fs::read_to_string(&path).is_ok_and(|s| s.replace("\r\n", "\n") == text) {
            continue;
        }
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, text)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn render(labels: &Labels, path: &Path, cases: Cases, command: &str) -> Result<()> {
        super::render(path, cases, command, "from fixtures", |g, k| {
            labels.get(&(g.into(), k.into())).cloned()
        })
    }
    #[test]
    fn human_pass_survives_insertion_and_missing_source() -> Result<()> {
        let path = std::env::temp_dir().join(format!(
            "{}-manual-{}",
            env!("CARGO_PKG_NAME"),
            std::process::id()
        ));
        fs::create_dir(&path)?;
        let mut c = Cases::new();
        add(&mut c, "Session", 2, &["Finish"]);
        render(&Labels::new(), &path, c, "test")?;
        let page = path.join("Session/0001.md");
        fs::write(&page, fs::read_to_string(&page)?.replace("[ ]", "[X]"))?;
        let mut c = Cases::new();
        add(&mut c, "Session", 1, &["Finish"]);
        render(&Labels::new(), &path, c, "test")?;
        let text = fs::read_to_string(page)?;
        assert!(text.contains("[x] `2` Finish") && text.contains("[ ] `1` Finish"));
        fs::remove_dir_all(path)?;
        Ok(())
    }

    #[test]
    fn label_changes_preserve_only_the_matching_action() -> Result<()> {
        let path = std::env::temp_dir().join(format!(
            "{}-rename-{}",
            env!("CARGO_PKG_NAME"),
            std::process::id()
        ));
        fs::create_dir(&path)?;
        let mut c = Cases::new();
        add(&mut c, "Quests", "Q", &["Accept", "Finish"]);
        let mut labels = Labels::new();
        let key = ("Quests".to_string(), "Q".to_string());
        labels.insert(key.clone(), "First name".into());
        render(&labels, &path, c.clone(), "test")?;
        let page = path.join("Quests/0001.md");
        fs::write(
            &page,
            fs::read_to_string(&page)?.replacen("- [ ]", "- [x]", 1),
        )?;
        labels.insert(key, "Second name".into());
        render(&labels, &path, c, "test")?;
        render(&Labels::new(), &path, Cases::new(), "test")?;
        let text = fs::read_to_string(page)?;
        assert!(
            fs::read_to_string(path.join("Quests/README.md"))?
                .contains("[`Second name`](0001.md) (1/2)")
        );
        assert!(!text.contains("First name"));
        assert!(
            text.contains("[x] `Second name` Accept") && text.contains("[ ] `Second name` Finish")
        );
        assert!(fs::read_to_string(path.join("coverage.md"))?.contains("| Quests | 2 | 2 | 0 |"));
        fs::remove_dir_all(path)?;
        Ok(())
    }
    #[test]
    fn rejects_unsafe_group() {
        let mut c = Cases::new();
        add(&mut c, "../outside", 1, &["test"]);
        assert!(render(&Labels::new(), Path::new("missing"), c, "test").is_err());
    }
}
