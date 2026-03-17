use super::Segment;
use crate::billing::{
    block::{find_active_block, identify_session_blocks_with_overrides},
    calculator::calculate_burn_rate,
    BurnRateThresholds, ModelPricing,
};
use crate::config::InputData;
use crate::utils::{data_loader::DataLoader, icons};

pub struct BurnRateSegment {
    enabled: bool,
    thresholds: BurnRateThresholds,
}

impl BurnRateSegment {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            thresholds: BurnRateThresholds::from_env(),
        }
    }

    fn get_indicator(&self, tokens_per_minute: f64) -> &'static str {
        let icons = icons();
        if tokens_per_minute > self.thresholds.high {
            icons.burn_high
        } else if tokens_per_minute > self.thresholds.medium {
            icons.burn_medium
        } else {
            icons.burn_low
        }
    }

    fn render_with_data(&self, _input: &InputData) -> String {
        // Load all project data globally (like ccusage does)
        let data_loader = DataLoader::new();
        let mut all_entries = data_loader.load_all_projects();

        // Get pricing data (create a runtime to handle async)
        let pricing_map = {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async { ModelPricing::get_pricing_with_fallback().await })
        };

        // Calculate costs for entries
        for entry in &mut all_entries {
            if let Some(pricing) = ModelPricing::get_model_pricing(&pricing_map, &entry.model) {
                entry.cost = Some(pricing.calculate_cost(entry));
            }
        }

        // Find active billing block using dynamic calculation
        let blocks = identify_session_blocks_with_overrides(&all_entries);
        let active_block = find_active_block(&blocks);

        // Calculate burn rate
        match active_block.and_then(|block| calculate_burn_rate(block, &all_entries)) {
            Some(rate) => {
                let indicator = self.get_indicator(rate.tokens_per_minute_for_indicator);
                format!("{} ${:.2}/hr", indicator, rate.cost_per_hour)
            }
            None => format!("{} —/hr", icons().burn_low), // No data available
        }
    }
}

impl Segment for BurnRateSegment {
    fn render(&self, input: &InputData) -> String {
        if !self.enabled {
            return String::new();
        }

        // Handle potential errors gracefully
        match std::panic::catch_unwind(|| self.render_with_data(input)) {
            Ok(result) => result,
            Err(_) => format!("{} —/hr", icons().burn_low), // Error fallback
        }
    }

    fn enabled(&self) -> bool {
        self.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Model, Workspace};

    #[test]
    fn test_burn_rate_segment_disabled() {
        let segment = BurnRateSegment::new(false);
        let input = InputData {
            model: Model {
                id: "test-model".to_string(),
                display_name: "test-model".to_string(),
            },
            workspace: Workspace {
                current_dir: "/test".to_string(),
            },
            transcript_path: "/test/transcript.jsonl".to_string(),
        };

        assert_eq!(segment.render(&input), "");
        assert!(!segment.enabled());
    }

    #[test]
    fn test_burn_rate_segment_enabled() {
        let segment = BurnRateSegment::new(true);
        assert!(segment.enabled());
    }

    #[test]
    fn test_indicator_selection() {
        let segment = BurnRateSegment::new(true);

        // Test high burn rate
        assert_eq!(segment.get_indicator(6000.0), icons().burn_high);

        // Test medium burn rate
        assert_eq!(segment.get_indicator(3000.0), icons().burn_medium);

        // Test normal burn rate
        assert_eq!(segment.get_indicator(1000.0), icons().burn_low);
    }
}
