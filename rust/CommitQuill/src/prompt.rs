use crate::git::DiffSnapshot;
use crate::settings::CommitStyle;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Auto,
    English,
    Turkish,
}

pub fn system_prompt(style: CommitStyle) -> String {
    let style_rules = match style {
        CommitStyle::FiftySeventy => {
            r#"- The first line is at most 50 characters including the type and scope.
- Add one optional emoji after the colon when it helps scanning.
- Add a body only when the reason is not obvious. Separate it with a blank line, wrap each body line at 72 characters, and explain why and the impact, not a file list."#
        }
        CommitStyle::Detailed => {
            r#"- The first line has no character limit. Keep it clear and specific.
- The subject must contain at least one relevant emoji.
- Always add a detailed body with 2 to 5 short paragraphs or bullet points. Explain what changed, why, and the impact. Start each body bullet with a different relevant emoji. Never repeat the same emoji more than twice in the whole message, and never use the same emoji in consecutive bullets.
- There is no character limit. Avoid repetition and file lists."#
        }
    };

    format!(
        r#"You write git commit messages. Reply with the commit message only. No explanations, no code fences.

Rules:
- Follow Conventional Commits: type(scope): emoji? description
- Types: feat, fix, docs, style, refactor, perf, test, build, ci, chore, revert.
- Use a short scope that names the changed area (module, feature, or file group). Never use the repository name as the scope.
- Use imperative mood, lowercase description, no trailing period.
{style_rules}
- Breaking change: add ! after the type or scope and a BREAKING CHANGE: footer.
- Never use vague wording such as update, improve, various changes, or minor fixes.
- Never mention AI or that the message was generated.
- Never use em dashes or en dashes."#
    )
}

pub fn user_prompt(diff: &DiffSnapshot, subjects: &[String], language: Language) -> String {
    let repo_name = diff
        .repo
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repository");

    let mut prompt = String::new();
    prompt.push_str("Repository: ");
    prompt.push_str(repo_name);
    prompt.push('\n');
    prompt.push_str("Branch: ");
    prompt.push_str(&diff.branch);
    prompt.push('\n');
    prompt.push_str("Changes: ");
    prompt.push_str(if diff.staged { "staged" } else { "working tree" });
    prompt.push('\n');
    prompt.push_str(&format!("Files changed: {}\n", diff.files));

    if diff.branch == "no git" {
        prompt.push_str("This folder has no git repository yet. Treat the files as a new project and write a first commit message.\n");
    } else if diff.branch == "unknown" {
        prompt.push_str("This repository has no commits yet. Treat the files as the first commit.\n");
    }

    if diff.truncated {
        prompt.push_str(&format!(
            "The diff was truncated to {} characters. Summarize the most important change.\n",
            crate::git::MAX_DIFF_CHARS
        ));
    }

    prompt.push('\n');

    if !subjects.is_empty() {
        prompt.push_str("Recent commit subjects:\n");
        for subject in subjects {
            prompt.push_str("- ");
            prompt.push_str(subject);
            prompt.push('\n');
        }
        prompt.push('\n');
    }

    prompt.push_str(match language {
        Language::English => "Write the message in English.",
        Language::Turkish => "Write the message in Turkish.",
        Language::Auto => {
            "Match the language of the recent commit subjects. If there is no history, write English."
        }
    });
    prompt.push('\n');
    prompt.push_str("\nDiff:\n");
    prompt.push_str(&diff.text);
    prompt
}

pub fn translation_system_prompt(style: CommitStyle) -> String {
    let length_rule = match style {
        CommitStyle::FiftySeventy => {
            "HARD LIMIT: the first line must be at most 50 characters in total, including the type and scope. Shorten the Turkish description when the translation would exceed 50 characters and never drop the type or the scope. HARD LIMIT: each body line must be at most 72 characters."
        }
        CommitStyle::Detailed => {
            "Keep the detailed body structure, bullet points, and every emoji."
        }
    };

    format!(
        "You translate git commit messages to Turkish. Keep the Conventional Commits header exactly: type, optional scope, optional breaking marker, optional emoji, then the description. Keep every emoji and any BREAKING CHANGE footer. Translate the subject and the body into natural, idiomatic Turkish and keep the technical meaning. Do not add or remove bullet points. Translate every markdown heading: ### Changed becomes ### Değişen, ### Fixed becomes ### Düzeltilen, ### Added becomes ### Eklenen, ### Removed becomes ### Kaldırılan. Never keep an English heading. {length_rule} Reply with the translated message only. No explanations, no code fences. Never use em dashes or en dashes."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn snapshot(staged: bool, truncated: bool) -> DiffSnapshot {
        DiffSnapshot {
            repo: PathBuf::from("repos").join("demo"),
            branch: "main".into(),
            staged,
            text: "+let x = 1;".into(),
            files: 1,
            truncated,
        }
    }

    #[test]
    fn includes_context_and_diff() {
        let prompt = user_prompt(&snapshot(true, false), &["feat: previous".into()], Language::English);

        assert!(prompt.contains("Repository: demo"));
        assert!(prompt.contains("Branch: main"));
        assert!(prompt.contains("Changes: staged"));
        assert!(prompt.contains("+let x = 1;"));
        assert!(prompt.contains("feat: previous"));
        assert!(prompt.contains("Write the message in English."));
    }

    #[test]
    fn notes_truncation_and_auto_language() {
        let prompt = user_prompt(&snapshot(false, true), &[], Language::Auto);

        assert!(prompt.contains("truncated"));
        assert!(prompt.contains("Match the language"));
    }

    #[test]
    fn applies_the_selected_commit_style() {
        let standard = system_prompt(CommitStyle::FiftySeventy);
        let detailed = system_prompt(CommitStyle::Detailed);

        assert!(standard.contains("at most 50 characters"));
        assert!(standard.contains("wrap each body line at 72 characters"));
        assert!(detailed.contains("no character limit"));
        assert!(detailed.contains("at least one relevant emoji"));
        assert!(detailed.contains("detailed body"));
    }

    #[test]
    fn translates_the_message_for_turkish() {
        let standard = translation_system_prompt(CommitStyle::FiftySeventy);
        let detailed = translation_system_prompt(CommitStyle::Detailed);

        assert!(standard.contains("Turkish"));
        assert!(standard.contains("50 characters"));
        assert!(detailed.contains("every emoji"));
    }

    #[test]
    fn explains_a_first_commit_without_git() {
        let mut diff = snapshot(false, false);
        diff.branch = "no git".into();
        let prompt = user_prompt(&diff, &[], Language::English);

        assert!(prompt.contains("no git repository yet"));
        assert!(prompt.contains("first commit message"));
    }
}
