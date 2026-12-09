use super::{contained_path, pending, Report};
use pulldown_cmark::{Event, Parser, Tag};
use std::fs;
use std::path::Path;

pub(super) fn check(report: &mut Report, root: &Path, project: &Path, scope: &str, target: &str) {
    if pending(target) {
        report.add(
            "missing",
            scope,
            "guide",
            "Record the guide destination in ACCEPTANCE.md.",
        );
        return;
    }

    let external = target.starts_with("https://");
    let path = target.split('#').next().unwrap_or_default();
    if !external && !contained_path(root, project, path).is_ok_and(|path| path.is_file()) {
        report.add(
            "warning",
            scope,
            "guide",
            "Restore the declared local guide or correct its path.",
        );
        return;
    }

    let discoverable = contained_path(root, project, "README.md")
        .and_then(fs::read_to_string)
        .is_ok_and(|readme| has_link(&readme, target, external));
    if !discoverable {
        report.add(
            "warning",
            scope,
            "guide",
            "Link the declared guide from the project README.",
        );
    }
}

fn has_link(readme: &str, target: &str, external: bool) -> bool {
    Parser::new(readme).any(|event| {
        let Event::Start(Tag::Link { dest_url, .. }) = event else {
            return false;
        };
        if external {
            dest_url.as_ref() == target
        } else {
            dest_url.trim_start_matches("./") == target.trim_start_matches("./")
                || target.strip_prefix("README.md").is_some_and(|fragment| {
                    fragment.starts_with('#') && dest_url.as_ref() == fragment
                })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_visible_inline_and_reference_links() {
        assert!(has_link("[Guide](./docs/guide.md)", "docs/guide.md", false));
        assert!(has_link("[Guide](#guide)", "README.md#guide", false));
        assert!(has_link(
            "[Guide][a]\n\n[a]: https://example.com/guide",
            "https://example.com/guide",
            true
        ));
    }

    #[test]
    fn examples_and_comments_are_not_reader_links() {
        assert!(!has_link(
            "```md\n[Guide](guide.md)\n```",
            "guide.md",
            false
        ));
        assert!(!has_link("<!-- [Guide](guide.md) -->", "guide.md", false));
    }
}
