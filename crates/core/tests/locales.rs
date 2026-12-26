//! Every string the interface looks up must be translated, and no translation may be stale.
use std::collections::BTreeSet;
use std::path::Path;

fn collect(dir: &Path, out: &mut BTreeSet<String>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let s = std::fs::read_to_string(&p).unwrap();
            for (i, _) in s.match_indices("t(\"") {
                let before = s[..i].chars().next_back().unwrap_or(' ');
                if before.is_alphanumeric() || before == '_' || before == '.' {
                    continue;
                }
                let rest = &s[i + 3..];
                let mut end = 0;
                while rest.as_bytes()[end] != b'"' || rest.as_bytes()[end - 1] == b'\\' {
                    end += 1;
                }
                out.insert(rest[..end].replace("\\\"", "\"").replace("\\n", "\n"));
            }
        }
    }
}

#[test]
fn chinese_is_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut used = BTreeSet::new();
    for d in ["apps/daemon/src", "apps/ui/src", "crates/win/src", "crates/script/src"] {
        collect(&root.join(d), &mut used);
    }
    ocrd_core::i18n::set("zh_cn", "");
    let table: BTreeSet<String> = ocrd_core::i18n::keys("zh_cn").map(String::from).collect();
    let missing: Vec<_> = used.difference(&table).collect();
    let stale: Vec<_> = table.difference(&used).collect();
    assert!(used.len() > 30 && missing.is_empty() && stale.is_empty(), "missing: {missing:#?}\nstale: {stale:#?}");
}
