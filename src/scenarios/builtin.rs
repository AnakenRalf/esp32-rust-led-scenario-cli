use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub commands: Vec<ScenarioCommand>,
    pub delay_between_commands: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioCommand {
    pub room: String, // "1", "2", "3", "all"
    pub action: String, // "on", "off", "toggle"
    pub delay_after: Option<u64>, // ms or None
}

pub fn build_builtin_map() -> std::collections::HashMap<String, Scenario> {
    use std::collections::HashMap;
    let mut builtin = HashMap::new();

    builtin.insert("morning".to_string(), Scenario {
        name: "morning".to_string(),
        description: "Smooth morning lights".to_string(),
        delay_between_commands: 1000,
        commands: vec![
            ScenarioCommand { room: "1".to_string(), action: "on".to_string(), delay_after: Some(500) },
            ScenarioCommand { room: "2".to_string(), action: "on".to_string(), delay_after: Some(500) },
            ScenarioCommand { room: "3".to_string(), action: "on".to_string(), delay_after: None },
        ],
    });

    builtin.insert("evening".to_string(), Scenario {
        name: "evening".to_string(),
        description: "Create cozy atmosphere".to_string(),
        delay_between_commands: 800,
        commands: vec![
            ScenarioCommand { room: "1".to_string(), action: "on".to_string(), delay_after: None },
            ScenarioCommand { room: "2".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "3".to_string(), action: "on".to_string(), delay_after: Some(1000) },
        ],
    });

    builtin.insert("night".to_string(), Scenario {
        name: "night".to_string(),
        description: "Turn everything off".to_string(),
        delay_between_commands: 2000,
        commands: vec![
            ScenarioCommand { room: "3".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "2".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "1".to_string(), action: "off".to_string(), delay_after: Some(500) },
        ],
    });

    builtin.insert("theater".to_string(), Scenario {
        name: "theater".to_string(),
        description: "Optimal lights for watching movies".to_string(),
        delay_between_commands: 300,
        commands: vec![
            ScenarioCommand { room: "1".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "2".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "3".to_string(), action: "on".to_string(), delay_after: Some(2000) },
        ],
    });

    builtin.insert("alarm".to_string(), Scenario {
        name: "alarm".to_string(),
        description: "Blink all lights for alarm".to_string(),
        delay_between_commands: 500,
        commands: vec![
            ScenarioCommand { room: "all".to_string(), action: "on".to_string(), delay_after: None },
            ScenarioCommand { room: "all".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "all".to_string(), action: "on".to_string(), delay_after: None },
            ScenarioCommand { room: "all".to_string(), action: "off".to_string(), delay_after: None },
        ],
    });

    builtin.insert("romantic".to_string(), Scenario {
        name: "romantic".to_string(),
        description: "Dimmed lights".to_string(),
        delay_between_commands: 1000,
        commands: vec![
            ScenarioCommand { room: "1".to_string(), action: "on".to_string(), delay_after: None },
            ScenarioCommand { room: "2".to_string(), action: "off".to_string(), delay_after: None },
            ScenarioCommand { room: "3".to_string(), action: "on".to_string(), delay_after: Some(1500) },
        ],
    });

    builtin
}
