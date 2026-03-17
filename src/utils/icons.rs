use once_cell::sync::Lazy;

pub struct Icons {
    pub model: &'static str,
    pub directory: &'static str,
    pub git_branch: &'static str,
    pub usage: &'static str,
    pub cost: &'static str,
    pub burn_high: &'static str,
    pub burn_medium: &'static str,
    pub burn_low: &'static str,
    pub update_new: &'static str,
    pub update_spinner: &'static str,
    pub update_ok: &'static str,
}

const NERD_ICONS: Icons = Icons {
    model: "\u{e26d}",
    directory: "\u{f024b}",
    git_branch: "\u{f02a2}",
    usage: "\u{f49b}",
    cost: "\u{f155}",
    burn_high: "\u{ef76}",
    burn_medium: "\u{f0e7}",
    burn_low: "\u{f0e4}",
    update_new: "\u{f06b0}",
    update_spinner: "\u{f01da}",
    update_ok: "\u{f058}",
};

const ASCII_ICONS: Icons = Icons {
    model: ">_",
    directory: "~/",
    git_branch: "@",
    usage: "ctx:",
    cost: "$",
    burn_high: "^^^",
    burn_medium: "^^",
    burn_low: "~",
    update_new: "NEW:",
    update_spinner: "...",
    update_ok: "OK:",
};

static ICONS: Lazy<&'static Icons> = Lazy::new(|| {
    if detect_nerd_font_support() {
        &NERD_ICONS
    } else {
        &ASCII_ICONS
    }
});

pub fn icons() -> &'static Icons {
    &ICONS
}

fn detect_nerd_font_support() -> bool {
    resolve_nerd_font_support(
        std::env::var("CCLINE_NERD_FONTS").ok().as_deref(),
        std::env::var("TERM_PROGRAM").ok().as_deref(),
    )
}

/// Pure logic for nerd font detection, separated for testability.
fn resolve_nerd_font_support(
    override_var: Option<&str>,
    term_program: Option<&str>,
) -> bool {
    // Manual override takes priority
    if let Some(val) = override_var {
        return val != "0";
    }

    // Auto-detect from terminal
    match term_program {
        Some("WarpTerminal" | "Apple_Terminal") => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ascii_icons_are_ascii() {
        let icons = &ASCII_ICONS;
        assert!(icons.model.is_ascii());
        assert!(icons.directory.is_ascii());
        assert!(icons.git_branch.is_ascii());
        assert!(icons.usage.is_ascii());
        assert!(icons.cost.is_ascii());
        assert!(icons.burn_high.is_ascii());
        assert!(icons.burn_medium.is_ascii());
        assert!(icons.burn_low.is_ascii());
        assert!(icons.update_new.is_ascii());
        assert!(icons.update_spinner.is_ascii());
        assert!(icons.update_ok.is_ascii());
    }

    #[test]
    fn test_nerd_icons_are_not_ascii() {
        let icons = &NERD_ICONS;
        assert!(!icons.model.is_ascii());
        assert!(!icons.directory.is_ascii());
        assert!(!icons.git_branch.is_ascii());
        assert!(!icons.usage.is_ascii());
        assert!(!icons.cost.is_ascii());
    }

    // --- Detection logic tests ---

    #[test]
    fn test_default_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(None, None));
    }

    #[test]
    fn test_override_disables_nerd_fonts() {
        assert!(!resolve_nerd_font_support(Some("0"), None));
    }

    #[test]
    fn test_override_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(Some("1"), None));
    }

    #[test]
    fn test_override_takes_priority_over_terminal() {
        // Even in Warp, explicit "1" should enable nerd fonts
        assert!(resolve_nerd_font_support(Some("1"), Some("WarpTerminal")));
        // And explicit "0" should disable even in Ghostty
        assert!(!resolve_nerd_font_support(Some("0"), Some("ghostty")));
    }

    #[test]
    fn test_warp_disables_nerd_fonts() {
        assert!(!resolve_nerd_font_support(None, Some("WarpTerminal")));
    }

    #[test]
    fn test_apple_terminal_disables_nerd_fonts() {
        assert!(!resolve_nerd_font_support(None, Some("Apple_Terminal")));
    }

    #[test]
    fn test_ghostty_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(None, Some("ghostty")));
    }

    #[test]
    fn test_iterm_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(None, Some("iTerm.app")));
    }

    #[test]
    fn test_kitty_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(None, Some("kitty")));
    }

    #[test]
    fn test_unknown_terminal_enables_nerd_fonts() {
        assert!(resolve_nerd_font_support(None, Some("SomeNewTerminal")));
    }

    // --- Icon set correctness ---

    #[test]
    fn test_both_icon_sets_have_same_field_count() {
        // Ensure both sets define all icons (compile-time check via struct init,
        // but this runtime test documents the intent)
        let nerd_fields = [
            NERD_ICONS.model, NERD_ICONS.directory, NERD_ICONS.git_branch,
            NERD_ICONS.usage, NERD_ICONS.cost, NERD_ICONS.burn_high,
            NERD_ICONS.burn_medium, NERD_ICONS.burn_low, NERD_ICONS.update_new,
            NERD_ICONS.update_spinner, NERD_ICONS.update_ok,
        ];
        let ascii_fields = [
            ASCII_ICONS.model, ASCII_ICONS.directory, ASCII_ICONS.git_branch,
            ASCII_ICONS.usage, ASCII_ICONS.cost, ASCII_ICONS.burn_high,
            ASCII_ICONS.burn_medium, ASCII_ICONS.burn_low, ASCII_ICONS.update_new,
            ASCII_ICONS.update_spinner, ASCII_ICONS.update_ok,
        ];
        assert_eq!(nerd_fields.len(), ascii_fields.len());
        // All fields are non-empty
        for field in nerd_fields.iter().chain(ascii_fields.iter()) {
            assert!(!field.is_empty());
        }
    }
}
