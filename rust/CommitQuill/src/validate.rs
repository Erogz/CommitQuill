use crate::settings::CommitStyle;

const TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

pub fn validate(raw: &str, style: CommitStyle) -> Result<String, String> {
    if raw.trim().is_empty() {
        return Err("empty response".to_string());
    }

    let mut text = strip_fence(&raw.replace("\r\n", "\n").trim().to_string());

    if text.len() >= 2 {
        let bytes = text.as_bytes();
        let first = bytes[0];
        let last = bytes[text.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            text = text[1..text.len() - 1].trim().to_string();
        }
    }

    if text.is_empty() {
        return Err("empty response".to_string());
    }

    let first_line = text.lines().next().unwrap_or("").trim();
    let (head, description) = first_line
        .split_once(": ")
        .ok_or_else(|| "the first line is not a valid Conventional Commit subject".to_string())?;

    if description.trim().is_empty() {
        return Err("the description is empty".to_string());
    }

    let breaking = head.trim_end().ends_with('!');
    let head = head.trim_end_matches('!').trim();
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => {
            let scope = rest
                .strip_suffix(')')
                .ok_or_else(|| "the scope is not closed".to_string())?;
            (kind, Some(scope))
        }
        None => (head, None),
    };

    let kind = kind.trim().to_ascii_lowercase();
    if !TYPES.contains(&kind.as_str()) {
        return Err(format!("'{kind}' is not a Conventional Commits type"));
    }

    let mut normalized_head = kind.clone();
    if let Some(scope) = scope {
        let scope = normalize_scope(scope);
        if !scope.is_empty() {
            normalized_head.push('(');
            normalized_head.push_str(&scope);
            normalized_head.push(')');
        }
    }
    if breaking {
        normalized_head.push('!');
    }

    let first_line = format!("{normalized_head}: {description}");
    let text = match text.split_once('\n') {
        Some((_, rest)) => format!("{first_line}\n{rest}"),
        None => first_line.clone(),
    };

    if style == CommitStyle::FiftySeventy {
        if first_line.chars().count() > 50 {
            return Err("the subject is longer than 50 characters".to_string());
        }

        if let Some(line) = text.lines().skip(1).find(|line| line.chars().count() > 72) {
            return Err(format!(
                "a body line is longer than 72 characters: {}",
                line.chars().take(24).collect::<String>()
            ));
        }
    }

    if text.contains("```") {
        return Err("the response contains code fences".to_string());
    }

    Ok(text)
}

/// Drops a scope that is just the repository name. Models outside the biggest
/// sizes tend to copy the repository name from the prompt into the scope, and a
/// `feat(my-repo):` subject reads worse than no scope at all.
pub fn drop_repository_scope(message: String, repository: &str) -> String {
    let (first, body) = match message.split_once('\n') {
        Some((first, rest)) => (first, Some(rest.to_string())),
        None => (message.as_str(), None),
    };

    let Some((head, description)) = first.split_once(": ") else {
        return message;
    };

    let (head, bang) = match head.strip_suffix('!') {
        Some(head) => (head, "!"),
        None => (head, ""),
    };

    let Some((kind, rest)) = head.split_once('(') else {
        return message;
    };
    let Some(scope) = rest.strip_suffix(')') else {
        return message;
    };

    if normalize_scope(scope) != normalize_scope(repository) {
        return message;
    }

    let rebuilt = format!("{kind}{bang}: {description}");
    match body {
        Some(body) => format!("{rebuilt}\n{body}"),
        None => rebuilt,
    }
}

const DOC_EXTENSIONS: [&str; 7] = ["md", "markdown", "txt", "rst", "adoc", "asciidoc", "org"];

/// Reads the changed paths out of a unified diff and reports whether the diff
/// touches any file that is not documentation. Returns None when the diff
/// carries no path, so the caller can skip the check instead of guessing.
pub fn code_files_changed(diff: &str) -> Option<bool> {
    let mut found = false;
    let mut code = false;

    for line in diff.lines() {
        let Some(rest) = line.strip_prefix("diff --git ") else {
            continue;
        };
        let Some(path) = rest.split_whitespace().last() else {
            continue;
        };
        found = true;
        if !is_documentation(path.strip_prefix("b/").unwrap_or(path)) {
            code = true;
        }
    }

    found.then_some(code)
}

fn is_documentation(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();

    if lower.starts_with("docs/") {
        return true;
    }

    let name = lower.rsplit('/').next().unwrap_or(&lower);
    if name.starts_with("readme") || name.starts_with("changelog") || name.starts_with("license") {
        return true;
    }

    match lower.rsplit_once('.') {
        Some((_, extension)) => DOC_EXTENSIONS.contains(&extension),
        None => false,
    }
}

/// Returns a rejection message when the subject uses `docs` for a diff that
/// also changes code. The rejection feeds the existing retry loop, which is the
/// only lever strong enough to change the model's choice of type.
pub fn docs_type_mismatch(message: &str, code_files: Option<bool>) -> Option<String> {
    if code_files != Some(true) {
        return None;
    }

    if subject_type(message).as_deref() == Some("docs") {
        return Some("the diff changes code, so 'docs' is not the right type".to_string());
    }

    None
}

fn subject_type(message: &str) -> Option<String> {
    let first = message.lines().next()?.trim();
    let end = first.find(['(', ':', '!'])?;
    let kind = first[..end].trim().to_ascii_lowercase();

    (!kind.is_empty()).then_some(kind)
}

fn normalize_scope(scope: &str) -> String {
    let mut normalized = String::new();

    for character in scope.trim().chars() {
        let character = match character {
            'Ç' | 'ç' => 'c',
            'Ğ' | 'ğ' => 'g',
            'İ' | 'I' | 'ı' | 'i' => 'i',
            'Ö' | 'ö' => 'o',
            'Ş' | 'ş' => 's',
            'Ü' | 'ü' => 'u',
            other => other,
        };

        for lower in character.to_lowercase() {
            if lower.is_ascii_lowercase()
                || lower.is_ascii_digit()
                || matches!(lower, '.' | '_' | '/' | '-')
            {
                normalized.push(lower);
            } else if !normalized.ends_with('-') {
                normalized.push('-');
            }
        }
    }

    normalized.trim_matches('-').to_string()
}

pub fn ensure_detailed_emoji(message: String) -> String {
    let first_line = message.lines().next().unwrap_or("");
    let Some((head, description)) = first_line.split_once(": ") else {
        return message;
    };
    let kind = head.split(['(', '!']).next().unwrap_or("");
    let mut lines: Vec<String> = message.lines().map(str::to_string).collect();

    if !first_line.chars().any(is_emoji) {
        lines[0] = format!("{head}: {} {description}", subject_emoji(kind));
    }

    let emojis = body_emojis(kind);
    let mut used: Vec<(String, usize)> = Vec::new();
    let mut bullet_index = 0;
    for line in lines.iter_mut().skip(1) {
        let trimmed = line.trim_start();
        let Some((marker, rest)) = ["- ", "* ", "\u{2022} "]
            .into_iter()
            .find_map(|marker| trimmed.strip_prefix(marker).map(|rest| (marker, rest)))
        else {
            continue;
        };

        let indent = line.len() - trimmed.len();
        if let Some((emoji, after)) = split_leading_emoji(rest) {
            if bump_emoji(&mut used, &emoji) > 2 {
                let replacement = pick_emoji(emojis, &used, bullet_index);
                *line = format!(
                    "{}{marker}{replacement} {}",
                    " ".repeat(indent),
                    after.trim_start()
                );
                bump_emoji(&mut used, replacement);
            }
        } else {
            let emoji = pick_emoji(emojis, &used, bullet_index);
            *line = format!("{}{marker}{emoji} {rest}", " ".repeat(indent));
            bump_emoji(&mut used, emoji);
        }
        bullet_index += 1;
    }

    if bullet_index == 0
        && !lines.iter().skip(1).any(|line| line.chars().any(is_emoji))
        && let Some(index) = (1..lines.len()).find(|&index| !lines[index].trim().is_empty())
    {
        let line = &mut lines[index];
        let indent = line.len() - line.trim_start().len();
        let rest = line.trim_start();
        *line = format!("{}{} {rest}", " ".repeat(indent), emojis[0]);
    }

    lines.join("\n")
}

fn split_leading_emoji(text: &str) -> Option<(String, &str)> {
    let mut chars = text.char_indices();
    let (_, first) = chars.next()?;
    if !is_emoji(first) {
        return None;
    }

    let mut end = first.len_utf8();
    for (index, value) in chars {
        if is_emoji(value) || value == '\u{200D}' || value == '\u{FE0F}' {
            end = index + value.len_utf8();
        } else {
            break;
        }
    }
    Some((text[..end].to_string(), &text[end..]))
}

fn bump_emoji(used: &mut Vec<(String, usize)>, emoji: &str) -> usize {
    if let Some((_, count)) = used.iter_mut().find(|(value, _)| value == emoji) {
        *count += 1;
        return *count;
    }
    used.push((emoji.to_string(), 1));
    1
}

fn pick_emoji(
    pool: &'static [&'static str],
    used: &[(String, usize)],
    start: usize,
) -> &'static str {
    for offset in 0..pool.len() {
        let candidate = pool[(start + offset) % pool.len()];
        let count = used
            .iter()
            .find(|(value, _)| value == candidate)
            .map(|(_, count)| *count)
            .unwrap_or(0);
        if count < 2 {
            return candidate;
        }
    }
    pool[start % pool.len()]
}

fn subject_emoji(kind: &str) -> &'static str {
    match kind {
        "feat" => "\u{2728}",
        "fix" => "\u{1F41B}",
        "docs" => "\u{1F4DD}",
        "style" => "\u{1F484}",
        "refactor" => "\u{267B}\u{FE0F}",
        "perf" => "\u{26A1}",
        "test" => "\u{2705}",
        "build" => "\u{1F4E6}",
        "ci" => "\u{1F916}",
        "chore" => "\u{1F527}",
        "revert" => "\u{23EA}",
        _ => "\u{2728}",
    }
}

fn body_emojis(kind: &str) -> &'static [&'static str] {
    match kind {
        "feat" => &[
            "\u{1F680}", "\u{1F9E9}", "\u{2728}", "\u{1F6E0}\u{FE0F}", "\u{1F4E6}",
            "\u{1F3AF}", "\u{1F9ED}", "\u{1F31F}",
        ],
        "fix" => &[
            "\u{1F41B}", "\u{1F6E0}\u{FE0F}", "\u{1F512}", "\u{2705}", "\u{1F9EA}",
            "\u{1F691}", "\u{1FA79}", "\u{1F50D}",
        ],
        "docs" => &[
            "\u{1F4DD}", "\u{1F4DA}", "\u{1F50D}", "\u{1F9ED}", "\u{2705}",
            "\u{1F5C2}\u{FE0F}", "\u{1F4CC}", "\u{270D}\u{FE0F}",
        ],
        "style" => &[
            "\u{1F3A8}", "\u{1F484}", "\u{1F50D}", "\u{2728}", "\u{2705}",
            "\u{1F58C}\u{FE0F}", "\u{1F9F5}", "\u{1F4D0}",
        ],
        "refactor" => &[
            "\u{1F9E9}", "\u{1F6E0}\u{FE0F}", "\u{1F50D}", "\u{2728}", "\u{2705}",
            "\u{267B}\u{FE0F}", "\u{1F9F9}", "\u{1F9F1}",
        ],
        "perf" => &[
            "\u{1F684}", "\u{26A1}", "\u{1F50D}", "\u{1F4C8}", "\u{2705}",
            "\u{1F3CE}\u{FE0F}", "\u{1F9CA}", "\u{1F4CA}",
        ],
        "test" => &[
            "\u{1F9EA}", "\u{2705}", "\u{1F50D}", "\u{1F41B}", "\u{1F680}",
            "\u{1F9F7}", "\u{1F4CB}", "\u{1F6E1}\u{FE0F}",
        ],
        "build" => &[
            "\u{1F3D7}\u{FE0F}", "\u{1F4E6}", "\u{1F6E0}\u{FE0F}", "\u{2705}", "\u{1F680}",
            "\u{1F9F1}", "\u{1F529}", "\u{1F4D0}",
        ],
        "ci" => &[
            "\u{2699}\u{FE0F}", "\u{1F916}", "\u{1F50D}", "\u{2705}", "\u{1F680}",
            "\u{1F6F0}\u{FE0F}", "\u{1F9EA}", "\u{1F4E6}",
        ],
        "chore" => &[
            "\u{1F9F9}", "\u{1F527}", "\u{1F4E6}", "\u{2705}", "\u{2728}",
            "\u{1F5C2}\u{FE0F}", "\u{1F9FD}", "\u{1F4CC}",
        ],
        "revert" => &[
            "\u{1F504}", "\u{23EA}", "\u{1F6E0}\u{FE0F}", "\u{2705}", "\u{1F680}",
            "\u{1F9EF}", "\u{1FA79}", "\u{1F4CC}",
        ],
        _ => &[
            "\u{1F680}", "\u{1F9E9}", "\u{2728}", "\u{2705}", "\u{1F4E6}",
            "\u{1F3AF}", "\u{1F50D}", "\u{1F31F}",
        ],
    }
}

fn is_emoji(c: char) -> bool {
    matches!(
        c as u32,
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0xFE00..=0xFE0F
    )
}

fn strip_fence(text: &str) -> String {
    if !text.starts_with("```") {
        return text.to_string();
    }

    let Some((_, rest)) = text.split_once('\n') else {
        return text.to_string();
    };

    match rest.rfind("```") {
        Some(index) => rest[..index].trim().to_string(),
        None => rest.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate_standard(raw: &str) -> Result<String, String> {
        validate(raw, CommitStyle::FiftySeventy)
    }

    #[test]
    fn accepts_valid_subjects() {
        for message in [
            "feat(core): add commit validator",
            "fix: handle empty diff",
            "feat(ui): \u{2728} add tray panel",
            "feat!: drop Windows 10 support",
        ] {
            let result = validate_standard(message).expect(message);
            assert_eq!(result, message);
        }
    }

    #[test]
    fn strips_fences_and_quotes() {
        assert_eq!(validate_standard("```\nfeat: add x\n```").unwrap(), "feat: add x");
        assert_eq!(validate_standard("\"feat: add x\"").unwrap(), "feat: add x");
    }

    #[test]
    fn keeps_the_body() {
        let message = "feat: add x\n\nExplain why this matters.";
        assert_eq!(validate_standard(message).unwrap(), message);
    }

    #[test]
    fn rejects_invalid_subjects() {
        for message in ["update: something", "feat add x", "feat: ", "", "   "] {
            assert!(validate_standard(message).is_err(), "should reject: {message:?}");
        }
    }

    #[test]
    fn normalizes_types_and_scopes() {
        assert_eq!(
            validate_standard("Feat(UI/Theme): Add x").unwrap(),
            "feat(ui/theme): Add x"
        );
        assert_eq!(
            validate_standard("feat(My Scope): add x").unwrap(),
            "feat(my-scope): add x"
        );
        assert_eq!(
            validate_standard("feat(Çekirdek): add x").unwrap(),
            "feat(cekirdek): add x"
        );
        assert_eq!(validate_standard("feat(): add x").unwrap(), "feat: add x");
    }

    #[test]
    fn rejects_long_subjects_in_50_72_mode() {
        let message = format!("feat: {}", "a".repeat(80));
        let error = validate_standard(&message).expect_err("long subject");
        assert!(error.contains("50"));
    }

    #[test]
    fn rejects_long_body_lines_in_50_72_mode() {
        let message = format!("feat: add x\n\n{}", "a".repeat(80));
        let error = validate_standard(&message).expect_err("long body line");
        assert!(error.contains("72"));
    }

    #[test]
    fn detailed_mode_has_no_length_limit() {
        let message = format!("feat: add a very long subject that keeps going\n\n{} \u{2728}", "a".repeat(120));
        let result = validate(&message, CommitStyle::Detailed).expect("detailed message");
        assert_eq!(result, message);
    }

    #[test]
    fn rejects_code_fences_in_the_body() {
        let message = "feat: add x\n\n```rust\nlet x = 1;\n```";
        assert!(validate_standard(message).is_err());
    }

    #[test]
    fn detects_code_changes_in_a_diff() {
        let docs_only = "diff --git a/README.md b/README.md\n--- a/README.md\n+++ b/README.md";
        let with_code = "diff --git a/src/cart.ts b/src/cart.ts\n--- a/src/cart.ts\n+++ b/src/cart.ts";

        assert_eq!(code_files_changed(docs_only), Some(false));
        assert_eq!(code_files_changed(with_code), Some(true));
        assert_eq!(code_files_changed("+let x = 1;"), None);
    }

    #[test]
    fn treats_the_docs_folder_as_documentation() {
        let diff = "diff --git a/docs/logo.png b/docs/logo.png";
        assert_eq!(code_files_changed(diff), Some(false));
    }

    #[test]
    fn rejects_docs_for_a_diff_that_changes_code() {
        assert!(docs_type_mismatch("docs: add a section", Some(true)).is_some());
        assert!(docs_type_mismatch("docs(site): add a section", Some(true)).is_some());
        assert!(docs_type_mismatch("docs: add a section", Some(false)).is_none());
        assert!(docs_type_mismatch("docs: add a section", None).is_none());
        assert!(docs_type_mismatch("feat(cart): add an empty check", Some(true)).is_none());
    }

    #[test]
    fn drops_the_repository_name_from_the_scope() {
        let message = "feat(demo): add cart total\n\n- one".to_string();

        assert_eq!(
            drop_repository_scope(message.clone(), "demo"),
            "feat: add cart total\n\n- one"
        );
        assert_eq!(drop_repository_scope(message.clone(), "other"), message);
    }

    #[test]
    fn keeps_a_real_scope_and_the_breaking_marker() {
        assert_eq!(
            drop_repository_scope("feat(cart)!: drop the total helper".to_string(), "demo"),
            "feat(cart)!: drop the total helper"
        );
        assert_eq!(
            drop_repository_scope("feat(Demo)!: drop the total helper".to_string(), "demo"),
            "feat!: drop the total helper"
        );
    }

    #[test]
    fn leaves_subjects_without_a_scope_alone() {
        let message = "feat: add cart total".to_string();
        assert_eq!(drop_repository_scope(message.clone(), "demo"), message);
    }

    #[test]
    fn adds_an_emoji_to_detailed_subjects() {
        let message = "feat(ui): add the source control panel\n\nExplain the change.".to_string();
        let result = ensure_detailed_emoji(message);

        assert!(result.starts_with("feat(ui): \u{2728} add the source control panel"));
        assert!(result.contains("Explain the change."));
    }

    #[test]
    fn keeps_existing_detailed_emojis() {
        let message = "fix: \u{1F41B} handle the empty diff".to_string();
        assert_eq!(ensure_detailed_emoji(message.clone()), message);
    }

    #[test]
    fn adds_a_body_emoji_to_the_first_bullet() {
        let message = "feat(ui): add the panel\n\n- First detail\n- Second detail".to_string();
        let result = ensure_detailed_emoji(message);

        assert!(result.contains("- \u{1F680} First detail"));
    }

    #[test]
    fn adds_a_body_emoji_to_the_first_paragraph() {
        let message = "docs: update the guide\n\nExplain the new setup.".to_string();
        let result = ensure_detailed_emoji(message);

        assert!(result.contains("\u{1F4DD} Explain the new setup."));
    }

    #[test]
    fn adds_an_emoji_to_every_bullet() {
        let message =
            "feat(ui): add the panel\n\n- First detail\n- \u{1F9E9} Second detail\n- Third detail"
                .to_string();
        let result = ensure_detailed_emoji(message);
        let bullets: Vec<&str> = result
            .lines()
            .filter(|line| line.starts_with("- "))
            .collect();

        assert_eq!(bullets.len(), 3);
        assert!(bullets.iter().all(|line| {
            line.trim_start_matches("- ")
                .chars()
                .next()
                .is_some_and(is_emoji)
        }));
    }

    #[test]
    fn varies_repeated_body_emojis() {
        let message = "feat(ui): \u{2728} add the panel\n\n- \u{1F504} One\n- \u{1F504} Two\n- \u{1F504} Three\n- \u{1F504} Four\n- \u{1F504} Five".to_string();
        let result = ensure_detailed_emoji(message);
        let bullets: Vec<&str> = result
            .lines()
            .filter(|line| line.starts_with("- "))
            .collect();

        assert_eq!(bullets.len(), 5);
        assert!(
            bullets
                .iter()
                .filter(|line| line.contains("\u{1F504}"))
                .count()
                <= 2
        );

        let distinct: std::collections::HashSet<_> = bullets
            .iter()
            .map(|line| line.trim_start_matches("- ").chars().next().unwrap())
            .collect();
        assert!(distinct.len() >= 3);
    }
}
