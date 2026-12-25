/// Parsers for package-manager output. They are pure text logic so they live
/// here (testable on any platform via `cfg(test)`); each OS folder decides
/// which commands to run and maps them to the matching parser.
///
/// `scoop list` prints a header block ("Installed apps:", "Name Version ...",
/// a dashes row) before the actual apps — counts "name version ..." rows.
#[cfg(any(target_os = "windows", test))]
pub fn count_scoop_output(stdout: &str) -> usize {
    stdout
        .lines()
        .filter(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            tokens.len() >= 2
                && tokens[0] != "Name"
                && tokens[0] != "Installed"
                && !tokens[0].chars().all(|c| c == '-')
        })
        .count()
}

/// Localized "no results" messages winget prints instead of a table when the
/// list is empty (e.g. "No installed package found matching input criteria.").
/// These end with a period and never look like a "Name Id Version" row.
#[cfg(any(target_os = "windows", test))]
fn is_winget_no_results(line: &str) -> bool {
    let l = line.to_lowercase();
    l.contains("found matching")
        || l.contains("no installed package")
        || l.contains("se encontr")
        || l.contains("aucun")
        || l.contains("keine")
        || l.contains("nenhum")
        || l.contains("не найдено")
        || l.contains("не установлено")
        || l.trim_end().ends_with('.')
}

/// A line that looks like an actual `winget list` table row.
#[cfg(any(target_os = "windows", test))]
fn is_winget_row(line: &str) -> bool {
    line.split_whitespace().count() >= 2 && !is_winget_no_results(line)
}

/// `winget list --source winget` prints a table: header row (localized:
/// "Name"/"Nombre"/...), a dashes separator, then the actual entries. Only
/// rows after the separator count; when no separator is present (older
/// winget), the first line is treated as the header. Localized "no results"
/// messages are never counted as rows.
#[cfg(any(target_os = "windows", test))]
pub fn count_winget_output(stdout: &str) -> usize {
    let lines: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(idx) = lines.iter().position(|l| l.chars().all(|c| c == '-')) {
        lines[idx + 1..].iter().filter(|l| is_winget_row(l)).count()
    } else {
        lines.iter().skip(1).filter(|l| is_winget_row(l)).count()
    }
}

/// `brew list --formula` output — counts package names, ignoring empty lines,
/// `==> ...` notices and any header/whitespace noise Homebrew may emit.
#[cfg(any(target_os = "macos", test))]
pub fn count_brew_output(stdout: &str) -> usize {
    stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("==>") && !l.contains(char::is_whitespace))
        .count()
}
