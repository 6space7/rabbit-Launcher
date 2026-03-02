use super::version::Rule;
use crate::utils::paths;

/// Evaluate a list of rules to determine if the item should be included
pub fn evaluate_rules(rules: &[Rule]) -> bool {
    if rules.is_empty() {
        return true;
    }

    let mut result = false;

    for rule in rules {
        let matches = match &rule.os {
            None => true,
            Some(os_rule) => {
                let name_matches = os_rule
                    .name
                    .as_ref()
                    .map(|n| n == paths::os_name())
                    .unwrap_or(true);

                let arch_matches = os_rule
                    .arch
                    .as_ref()
                    .map(|a| {
                        let current = paths::os_arch();
                        match a.as_str() {
                            "x86" => current == "x86",
                            "x86_64" | "amd64" => current == "x86_64",
                            "arm64" | "aarch64" => current == "aarch64",
                            _ => true,
                        }
                    })
                    .unwrap_or(true);

                name_matches && arch_matches
            }
        };

        if matches {
            result = rule.action == "allow";
        }
    }

    result
}

/// Check if a feature rule matches (for demo_user, is_demo_user, etc.)
pub fn evaluate_feature_rules(
    rules: &[Rule],
    features: &std::collections::HashMap<String, bool>,
) -> bool {
    if rules.is_empty() {
        return true;
    }

    let mut result = false;

    for rule in rules {
        let os_matches = match &rule.os {
            None => true,
            Some(os_rule) => os_rule
                .name
                .as_ref()
                .map(|n| n == paths::os_name())
                .unwrap_or(true),
        };

        let feature_matches = match &rule.features {
            None => true,
            Some(required_features) => required_features
                .iter()
                .all(|(key, value)| features.get(key).copied().unwrap_or(false) == *value),
        };

        if os_matches && feature_matches {
            result = rule.action == "allow";
        }
    }

    result
}
