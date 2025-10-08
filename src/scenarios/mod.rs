use std::collections::HashMap;
use crate::serial::SerialController;
use tokio::time::{sleep, Duration};
use tracing::{info, warn};
use std::sync::Arc;
use tokio::sync::{watch, Mutex};

pub mod builtin;

pub use builtin::{Scenario};

#[warn(dead_code)]

#[derive(Clone)]
pub struct ScenarioManager {
    builtin: HashMap<String, Scenario>,
    custom: HashMap<String, Scenario>,
}

impl ScenarioManager {
    pub fn new() -> Self {
        let builtin_mgr = builtin::build_builtin_map();
        Self {
            builtin: builtin_mgr,
            custom: HashMap::new(),
        }
    }

    pub fn list_all(&self) -> Vec<&Scenario> {
        let mut v: Vec<&Scenario> = self.builtin.values().collect();
        v.extend(self.custom.values());
        v
    }

    pub fn get(&self, name: &str) -> Option<&Scenario> {
        self.builtin.get(name).or_else(|| self.custom.get(name))
    }

    pub fn add_custom(&mut self, s: Scenario) {
        self.custom.insert(s.name.clone(), s);
    }

    pub fn load_custom_from_dir(&mut self, dir: &std::path::Path) -> anyhow::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let p = entry?.path();
            if p.extension().map(|e| e == "yaml").unwrap_or(false) {
                let f = std::fs::File::open(&p)?;
                let s: Scenario = serde_yaml::from_reader(f)?;
                self.custom.insert(s.name.clone(), s);
            }
        }
        Ok(())
    }
}

pub struct ScenarioExecutor {
    manager: ScenarioManager,
    cancel_tx: Arc<Mutex<Option<watch::Sender<bool>>>>,
}

impl ScenarioExecutor {
    pub fn new(manager: ScenarioManager) -> Self {
        Self { manager, cancel_tx: Arc::new(Mutex::new(None)) }
    }

    pub async fn execute_scenario(&self, name: &str, serial: &mut SerialController) -> Result<(), String> {
        let scenario = self.manager.get(name)
            .ok_or_else(|| format!("Scenary '{}' not found", name))?;

        info!("Running scenario: {} — {}", scenario.name, scenario.description);

        
        let (tx, rx) = watch::channel(false);
        {
            let mut guard = self.cancel_tx.lock().await;
            *guard = Some(tx.clone());
        }

        for (i, command) in scenario.commands.iter().enumerate() {
            
            if *rx.borrow() {
                warn!("Scenary '{}' canceled", scenario.name);
                return Err("Cancelled".into());
            }

            info!("Step {}/{}: Room {} -> {}",
                i + 1, scenario.commands.len(), command.room, command.action);

            let cmd_string = command_to_string(&command.room, &command.action);
            if let Err(e) = serial.send_command(&cmd_string).await {
                return Err(format!("Error sending command: {}", e));
            }

            if let Some(delay) = command.delay_after {
                sleep(Duration::from_millis(delay)).await;
            } else {
                sleep(Duration::from_millis(scenario.delay_between_commands)).await;
            }
        }

        info!("Scenary '{}' finished", scenario.name);

        
        {
            let mut g = self.cancel_tx.lock().await;
            *g = None;
        }

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn cancel(&self) {
        
        let mut guard = self.cancel_tx.lock().await;
        if let Some(tx) = guard.take() {
            let _ = tx.send(true);
        }
    }
}


pub fn command_to_string(room: &str, action: &str) -> String {
    let room_code = match room {
        "1" => "1",
        "2" => "2",
        "3" => "3",
        "all" => "0",
        _ => "0",
    };

    let action_code = match action {
        "on" => "1",
        "off" => "0",
        "toggle" => "2",
        _ => "0",
    };

    format!("{}{}", room_code, action_code)
}
