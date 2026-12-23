//! Checking that nothing was lost: compares a GEDCOM file with what Gilded Roots would write back.
//! Part of `gedcom.rs`, kept in a file of its own.

use super::*;

/* ------------------------------------------------------------------ */
/* Checking that nothing was lost                                      */
/* ------------------------------------------------------------------ */

pub(super) fn norm_date_cmp(v: &str) -> String {
    let mut s = v.trim().to_uppercase().replace(['(', ')'], " ").replace('.', "");
    for (i, m) in MON_FULL.iter().enumerate() {
        s = s
            .split_whitespace()
            .map(|t| if t == *m || (t.len() >= 4 && m.starts_with(t) && t != "MAY") { MON[i].to_string() } else { t.to_string() })
            .collect::<Vec<_>>()
            .join(" ");
    }
    let s = s
        .split_whitespace()
        .map(|t| match t {
            "CIRCA" | "CA" | "C" | "ABOUT" => "ABT",
            "BEFORE" => "BEF",
            "AFTER" => "AFT",
            "BETWEEN" => "BET",
            "ESTIMATED" => "EST",
            "CALCULATED" => "CAL",
            "INTERPRETED" => "INT",
            x => x,
        })
        .collect::<Vec<_>>()
        .join(" ");
    s
}

#[derive(Default)]
struct Flatten {
    exact: HashMap<(String, String), usize>,
    words: HashMap<(String, String), usize>,
    names: Vec<(String, Vec<String>)>,
}

fn flatten(n: &Node, path: &str, parent_val: &str, f: &mut Flatten) {
    let mut v = collapse(&n.val);
    let tag = n.tag.as_str();
    if is_ptr(&n.val) {
        v = "@".to_string();
    }
    let here = if path.is_empty() { tag.to_string() } else { format!("{}.{}", path, tag) };
    match tag {
        "NOTE" => {
            for w in v.split_whitespace() {
                *f.words.entry((here.clone(), w.to_lowercase())).or_insert(0) += 1;
            }
        }
        "NAME" if n.xref.is_none() && !path.is_empty() => {
            let words: Vec<String> = v.replace('/', " ").split_whitespace().map(|w| w.to_lowercase()).collect();
            if !words.is_empty() {
                f.names.push((here.clone(), words));
            }
        }
        "GIVN" | "SURN" | "SPFX" | "UNKNOWN" if n.kids.is_empty() && contains_ci(parent_val, &n.val) => {}
        _ => {
            if !(n.val.is_empty() && !n.kids.is_empty()) && !(n.val.is_empty() && n.kids.is_empty()) {
                let val = match tag {
                    "DATE" => norm_date_cmp(&ged_date(&v)),
                    "SEX" => v.chars().next().map(|c| c.to_ascii_uppercase().to_string()).unwrap_or_default(),
                    "FILE" => v.replace('\\', "/").rsplit('/').next().unwrap_or("").to_lowercase(),
                    "TITL" | "FORM" | "PAGE" | "TEXT" | "AUTH" | "ABBR" | "PUBL" | "PLAC" | "TYPE" | "CAUS" | "AGNC" | "AGE" | "TEMP" | "STAT" | "QUAY" => v.clone(),
                    _ => v.clone(),
                };
                *f.exact.entry((here.clone(), val)).or_insert(0) += 1;
            }
        }
    }
    let pv = collapse(&n.val);
    for k in &n.kids {
        flatten(k, &here, &pv, f);
    }
}


/// Bring the two spellings of a media object (5.5 and 5.5.1) and pointers-versus-inline
/// to one shape, so that the comparison is about content only.
fn norm_obje(n: &mut Node) {
    if n.tag == "OBJE" {
        let (mut form, mut titl): (Option<Node>, Option<Node>) = (None, None);
        let mut kids: Vec<Node> = Vec::new();
        for k in std::mem::take(&mut n.kids) {
            match k.tag.as_str() {
                "FORM" if form.is_none() => form = Some(k),
                "TITL" if titl.is_none() => titl = Some(k),
                _ => kids.push(k),
            }
        }
        if let Some(file) = kids.iter_mut().find(|k| k.tag == "FILE") {
            if let Some(f) = form {
                if !file.kids.iter().any(|k| k.tag == "FORM") {
                    file.kids.push(f);
                }
            }
            if let Some(t) = titl {
                if !file.kids.iter().any(|k| k.tag == "TITL") {
                    file.kids.push(t);
                }
            }
        } else {
            kids.extend(form);
            kids.extend(titl);
        }
        n.kids = kids;
    }
}

fn inline_objs(n: &mut Node, objs: &HashMap<String, Node>) {
    if n.tag == "OBJE" && is_ptr(&n.val) {
        if let Some(o) = objs.get(n.val.trim_matches('@')) {
            n.val.clear();
            n.kids = o.kids.clone();
        }
    }
    norm_obje(n);
    for k in n.kids.iter_mut() {
        inline_objs(k, objs);
    }
}

fn prep(roots: Vec<Node>) -> Vec<Node> {
    let mut objs: HashMap<String, Node> = HashMap::new();
    for r in &roots {
        if r.tag == "OBJE" {
            if let Some(x) = &r.xref {
                objs.insert(x.clone(), r.clone());
            }
        }
    }
    fn refs(n: &Node, out: &mut HashSet<String>) {
        if n.tag == "OBJE" && is_ptr(&n.val) {
            out.insert(n.val.trim_matches('@').to_string());
        }
        for k in &n.kids {
            refs(k, out);
        }
    }
    let mut used: HashSet<String> = HashSet::new();
    for r in &roots {
        refs(r, &mut used);
    }
    let mut out = Vec::new();
    for mut r in roots {
        if r.tag == "OBJE" && r.xref.as_ref().is_some_and(|x| used.contains(x)) {
            continue;
        }
        inline_objs(&mut r, &objs);
        out.push(r);
    }
    out
}

fn flatten_all(roots: &[Node]) -> Flatten {
    let mut f = Flatten::default();
    for r in roots {
        if r.tag == "HEAD" || r.tag == "TRLR" {
            continue;
        }
        // The record's own name is not data. A note record's text is.
        let mut top = r.clone();
        top.xref = None;
        let only_children = !matches!(r.tag.as_str(), "NOTE");
        if only_children {
            top.val.clear();
        }
        // keep the record type in the path
        let kids = std::mem::take(&mut top.kids);
        let mut head = top;
        head.kids = Vec::new();
        if !head.val.is_empty() {
            flatten(&head, "", "", &mut f);
        }
        for k in &kids {
            flatten(k, &r.tag, "", &mut f);
        }
    }
    f
}

/// Compare an original GEDCOM file with an export of what was read from it.
/// Returns a line for each piece of the original that is missing from the export.
pub fn loss_check(original: &str, exported: &str) -> Vec<String> {
    let mut w = Vec::new();
    let a = flatten_all(&prep(build_tree(original, &mut w)));
    let b = flatten_all(&prep(build_tree(exported, &mut w)));
    let mut lost: Vec<String> = Vec::new();
    let mut keys: Vec<_> = a.exact.iter().collect();
    keys.sort();
    for ((path, val), n) in keys {
        let have = b.exact.get(&(path.clone(), val.clone())).copied().unwrap_or(0);
        if have < *n {
            let miss = n - have;
            let shown = if val.len() > 90 { format!("{}...", val.chars().take(90).collect::<String>()) } else { val.clone() };
            lost.push(if miss > 1 { format!("{} = {}  (x{})", path, shown, miss) } else { format!("{} = {}", path, shown) });
        }
    }
    let mut wk: Vec<_> = a.words.iter().collect();
    wk.sort();
    let mut by_path: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for ((path, word), n) in wk {
        let have = b.words.get(&(path.clone(), word.clone())).copied().unwrap_or(0);
        if have < *n {
            by_path.entry(path.clone()).or_default().push(word.clone());
        }
    }
    for (path, words) in by_path {
        let shown: Vec<String> = words.into_iter().take(12).collect();
        lost.push(format!("{} (words missing: {})", path, shown.join(" ")));
    }
    // Names: each original name must be found inside some exported name.
    let mut index: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    for (i, (bp, bw)) in b.names.iter().enumerate() {
        for w in bw {
            index.entry((bp.as_str(), w.as_str())).or_default().push(i);
        }
    }
    let mut used = vec![false; b.names.len()];
    for (path, words) in &a.names {
        let empty: Vec<usize> = Vec::new();
        let cands = words.iter().map(|w| index.get(&(path.as_str(), w.as_str())).unwrap_or(&empty)).min_by_key(|v| v.len()).unwrap_or(&empty);
        let mut found = false;
        for &i in cands {
            if used[i] {
                continue;
            }
            let mut pool = b.names[i].1.clone();
            let ok = words.iter().all(|w| match pool.iter().position(|x| x == w) {
                Some(j) => {
                    pool.remove(j);
                    true
                }
                None => false,
            });
            if ok {
                used[i] = true;
                found = true;
                break;
            }
        }
        if !found {
            lost.push(format!("{} = {}", path, words.join(" ")));
        }
    }
    lost
}
