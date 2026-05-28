//! Templates embedded into the binary at compile time. Keeping them in the
//! binary means `sddesk` works as a single self-contained executable with no
//! runtime asset paths to resolve.

pub const CONSTITUTION: &str = include_str!("../templates/constitution.md");
pub const SPEC: &str = include_str!("../templates/spec.md");
pub const PLAN_PROMPT: &str = include_str!("../templates/plan.md");
pub const BUILD_PROMPT: &str = include_str!("../templates/build.md");

/// Render a spec from the embedded template by filling in the placeholders.
pub fn render_spec(id: &str, title: &str, date: &str) -> String {
    SPEC.replace("{{ID}}", id)
        .replace("{{TITLE}}", title)
        .replace("{{DATE}}", date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_are_non_empty() {
        assert!(!CONSTITUTION.trim().is_empty());
        assert!(!SPEC.trim().is_empty());
        assert!(!PLAN_PROMPT.trim().is_empty());
        assert!(!BUILD_PROMPT.trim().is_empty());
    }

    #[test]
    fn render_spec_fills_placeholders() {
        let out = render_spec("001-login", "User Login", "2026-05-28");
        assert!(out.contains("001-login"));
        assert!(out.contains("User Login"));
        assert!(out.contains("2026-05-28"));
        assert!(!out.contains("{{"));
    }
}
