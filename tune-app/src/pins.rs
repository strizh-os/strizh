//! The apps on the bar: the one line `pins = [...]` in Smooth's config.toml. The rest of the file stays as it is.

pub const ASK: &str = r"{6D809377-6AF0-444B-8957-A3773F02200E}\Ask\ask.exe";
pub const FILES: &str = "velopack.rustyfiles";
pub const EXPLORER: &str = "Microsoft.Windows.Explorer";

/// Where the list stands in the text and what is in it.
fn find(text: &str) -> Option<(usize, usize, Vec<String>)> {
    let start = if text.starts_with("pins = [") { 0 } else { text.find("\npins = [")? + 1 };
    let (mut list, mut word, mut quote) = (vec![], String::new(), None);
    for (i, c) in text[start..].char_indices() {
        match quote {
            Some(q) if c == q => { quote = None; list.push(std::mem::take(&mut word)); }
            Some(_) => word.push(c),
            None if c == '\'' || c == '"' => quote = Some(c),
            None if c == ']' => return Some((start, start + i + 1, list)),
            None => {}
        }
    }
    None
}

pub fn has(text: &str, id: &str) -> bool { find(text).is_some_and(|f| f.2.iter().any(|p| p == id)) }

pub fn set(text: &str, id: &str, on: bool) -> String {
    let (start, end, mut list) = match find(text) {
        Some(f) => f,
        None => match text.find("[bar]") { Some(i) => { let at = i + 5; (at, at, vec![]) } None => (text.len(), text.len(), vec![]) },
    };
    // Our files and Windows' own take the same place.
    let (new, old) = match (id, on) { (FILES, true) => (Some(FILES), EXPLORER), (FILES, false) => (Some(EXPLORER), FILES), (_, true) => (Some(id), id), _ => (None, id) };
    let at = list.iter().position(|p| p == old).or_else(|| list.iter().position(|p| Some(p.as_str()) == new));
    list.retain(|p| p != old && Some(p.as_str()) != new);
    if let Some(new) = new { list.insert(at.unwrap_or(if id == ASK { 0 } else { 1 }).min(list.len()), new.into()); }
    let line = format!("pins = [{}]", list.iter().map(|p| format!("'{p}'")).collect::<Vec<_>>().join(", "));
    let (before, after) = (&text[..start], &text[end..]);
    if start < end { format!("{before}{line}{after}") } else if start == text.len() { format!("{before}\n[bar]\n{line}\n") } else { format!("{before}\n{line}{after}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "[look]\ntheme = \"dark\"\n\n[bar]\npins = ['{6D809377-6AF0-444B-8957-A3773F02200E}\\Ask\\ask.exe', 'velopack.rustyfiles', \"MSEdge\"]\nlabels = false\ntray_pins = []\n";
    #[test]
    fn takes_off_and_puts_back() {
        let off = set(T, ASK, false);
        assert!(!has(&off, ASK) && has(&off, "MSEdge") && off.ends_with("labels = false\ntray_pins = []\n"));
        assert_eq!(set(&off, ASK, true), T.replace('"', "'").replace("'dark'", "\"dark\""));
        assert_eq!(set(T, ASK, true), T.replace("\"MSEdge\"", "'MSEdge'"));
    }
    #[test]
    fn files_and_explorer_share_a_place() {
        let off = set(T, FILES, false);
        assert!(off.contains(r"ask.exe', 'Microsoft.Windows.Explorer', 'MSEdge']"), "{off}");
        assert!(has(&set(&off, FILES, true), FILES) && !has(&set(&off, FILES, true), EXPLORER));
    }
    #[test]
    fn works_without_a_list() {
        assert_eq!(set("[bar]\nlabels = false\n", ASK, true), format!("[bar]\npins = ['{ASK}']\nlabels = false\n"));
        assert!(has(&set("", ASK, true), ASK));
        let many = "[bar]\npins = [\n    \"a\",\n    \"MSEdge\",\n]\nx = 1\n";
        assert_eq!(set(many, ASK, true), format!("[bar]\npins = ['{ASK}', 'a', 'MSEdge']\nx = 1\n"));
    }
}
