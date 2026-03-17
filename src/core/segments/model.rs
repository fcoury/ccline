use super::Segment;
use crate::config::InputData;
use crate::utils::icons;

pub struct ModelSegment {
    enabled: bool,
}

impl ModelSegment {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }
}

impl Segment for ModelSegment {
    fn render(&self, input: &InputData) -> String {
        if !self.enabled {
            return String::new();
        }

        let model_id = &input.model.id;
        let display_name = &input.model.display_name;

        format!(
            "{} {}",
            icons().model,
            self.format_model_name(model_id, display_name)
        )
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

impl ModelSegment {
    fn format_model_name(&self, model_id: &str, display_name: &str) -> String {
        // Use model.id for reliable matching, fall back to display_name
        let id = model_id.to_lowercase();

        if !id.is_empty() {
            // Extract version from model ID (e.g., "claude-opus-4-6" → "4.6")
            let version = self.extract_version(&id);

            let (family, ctx) = if id.contains("opus") {
                ("Opus", self.extract_context_suffix(&id))
            } else if id.contains("sonnet") {
                ("Sonnet", self.extract_context_suffix(&id))
            } else if id.contains("haiku") {
                ("Haiku", self.extract_context_suffix(&id))
            } else {
                return display_name.to_string();
            };

            let mut name = format!("{} {}", family, version);
            if let Some(ctx_str) = ctx {
                name.push_str(&format!(" {}", ctx_str));
            }
            return name;
        }

        // Fallback: use display_name as-is
        display_name.to_string()
    }

    /// Extract version like "4.6" from model IDs like "claude-opus-4-6" or "claude-opus-4-6[1m]"
    fn extract_version(&self, model_id: &str) -> String {
        // Strip context suffix like [1m] first
        let clean = if let Some(bracket_pos) = model_id.find('[') {
            &model_id[..bracket_pos]
        } else {
            model_id
        };

        // Strip date suffix like -20250514
        let clean = if let Some(pos) = clean.rfind('-') {
            let after = &clean[pos + 1..];
            if after.len() == 8 && after.chars().all(|c| c.is_ascii_digit()) {
                &clean[..pos]
            } else {
                clean
            }
        } else {
            clean
        };

        // Extract version segments: find first digit group after the model family name
        // e.g., "claude-opus-4-6" → ["claude", "opus", "4", "6"]
        let parts: Vec<&str> = clean.split('-').collect();
        let mut version_parts = Vec::new();
        let mut found_digit = false;

        for part in &parts {
            if part.chars().all(|c| c.is_ascii_digit()) && !part.is_empty() {
                found_digit = true;
                version_parts.push(*part);
            } else if found_digit {
                // Stop at non-digit segment after we started collecting
                break;
            }
        }

        if version_parts.is_empty() {
            String::new()
        } else {
            version_parts.join(".")
        }
    }

    /// Extract context window suffix like "1M" from "[1m]" in model ID
    fn extract_context_suffix(&self, model_id: &str) -> Option<String> {
        if let Some(start) = model_id.find('[') {
            if let Some(end) = model_id.find(']') {
                let inner = &model_id[start + 1..end];
                return Some(inner.to_uppercase());
            }
        }
        None
    }
}
