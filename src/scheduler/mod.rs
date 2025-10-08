use crate::scenarios::ScenarioExecutor;
use crate::serial::SerialController;
use cron::Schedule;
use chrono::prelude::*;
use std::str::FromStr;
use tokio::time::{sleep, Duration};
use tracing::{info, error};


pub mod task;
pub use task::ScheduledTask;

pub struct ScenarioScheduler {
    tasks: Vec<ScheduledTask>,
}

impl ScenarioScheduler {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    #[allow(dead_code)]
    pub fn add_task(&mut self, t: ScheduledTask) {
        self.tasks.push(t);
    }

    pub fn load_from_file(&mut self, path: &std::path::Path) -> anyhow::Result<()> {
        let f = std::fs::File::open(path)?;
        let tasks: Vec<ScheduledTask> = serde_yaml::from_reader(f)?;
        self.tasks = tasks;
        Ok(())
    }

    
    pub async fn start_scheduler(&mut self, exec: ScenarioExecutor, serial: &mut SerialController) {
        info!("Scerario Runner started...");
        loop {
            let now = Local::now();
            for task in &self.tasks {
                if !task.enabled {
                    continue;
                }
                match Schedule::from_str(&task.schedule) {
                    Ok(schedule) => {
                        if let Some(next) = schedule.upcoming(Local).take(1).next() {
                            let diff = next - now;
                            if diff.num_seconds() >= 0 && diff.num_seconds() < 60 {
                                info!("Run task: {} -> {}", task.name, task.scenario);
                                match exec.execute_scenario(&task.scenario, serial).await {
                                    Ok(_) => info!("Task {} finished", task.name),
                                    Err(e) => error!("Error running task {}: {}", task.name, e),
                                }
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Invalid cron expression for {}: {}", task.name, e);
                    }
                }
            }

            sleep(Duration::from_secs(30)).await;
        }
    }
}
