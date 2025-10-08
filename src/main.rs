mod cli;
mod logging;
mod serial;
mod scenarios;
mod scheduler;
mod utils;



use crate::serial::SerialController;
use crate::scenarios::{ScenarioExecutor, ScenarioManager};
use crate::scheduler::{ScenarioScheduler, ScheduledTask};

use std::path::Path;
use tracing::{error, info};


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _guard = logging::init()?;

    let matches = cli::build_cli().get_matches();

    let comport = matches.get_one::<String>("comport").map(|s| s.as_str()).unwrap_or("COM3");
    let baud = matches.get_one::<u32>("baudrate").unwrap_or(&115200);

    tracing::info!("Starting with port={} baud={}", comport, baud);

    let mut serial = SerialController::new(comport, *baud).await?;
    serial.start_reader();

    let mut manager = ScenarioManager::new();
    
    let config_dir = dirs::home_dir().map(|p| p.join(".esp32_scenarios"));
    if let Some(dir) = config_dir {
        if dir.exists() {
            if let Err(e) = manager.load_custom_from_dir(&dir) {
                tracing::warn!("Cant load custom scenarios from {:?}: {}", dir, e);
            }
        }
    }

    match matches.subcommand() {
        Some(("room", sub)) => {
            let room = sub.get_one::<String>("room").unwrap().as_str();
            let action = sub.get_one::<String>("action").unwrap().as_str();
            let cmd = scenarios::command_to_string(room, action);
            
            info!("Send single command: {}", cmd);
    //         Debug: always send "1" to ESP32
    // let cmd = "5";
    // info!("Send single command for debug: {}", cmd);
    
    // if let Err(e) = serial.send_command(cmd).await {
    //     error!("Error sending command: {}", e);
    // }
            
            if let Err(e) = serial.send_command(&cmd).await {
                error!("Error sending command: {}", e);
            }
        }

        Some(("scenario", sub)) => match sub.subcommand() {
            Some(("list", _)) => {
                println!("Available scenarios:");
                manager.list_all().iter().for_each(|s| {
                    println!(" • {} — {}", s.name, s.description);
                });
            }
            Some(("run", run_sub)) => {
                let name = run_sub.get_one::<String>("name").unwrap();
                let exec = ScenarioExecutor::new(manager.clone());
                if let Err(e) = exec.execute_scenario(name, &mut serial).await {
                    error!("Error running scenario: {}", e);
                }
            }
            Some(("create", create_sub)) => {
                let config_file = create_sub.get_one::<String>("config_file").unwrap();
                let path = Path::new(config_file);
                match utils::load_scenario_from_file(path) {
                    Ok(s) => {
                        manager.add_custom(s.clone());
                        println!("Scenario '{}' added.", s.name);
                        // опционально: сохранить в ~/.esp32_scenarios
                        if let Some(mut dir) = dirs::home_dir() {
                            dir.push(".esp32_scenarios");
                            let _ = std::fs::create_dir_all(&dir);
                            let mut save_path = dir;
                            save_path.push(format!("{}.yaml", s.name));
                            if let Err(e) = serde_yaml::to_writer(std::fs::File::create(&save_path)?, &s) {
                                tracing::warn!("Cant save scenario {:?}: {}", save_path, e);
                            } else {
                                println!("Saved to {:?}", save_path);
                            }
                        }
                    }
                    Err(e) => println!("Error loading scenario: {}", e),
                }
            }
            Some(("preview", psub)) => {
                let name = psub.get_one::<String>("name").unwrap();
                if let Some(s) = manager.get(&name) {
                    println!("Preview scenary '{}':", s.name);
                    for (i, c) in s.commands.iter().enumerate() {
                        println!("  {}. room={} action={} delay_after={:?}", i + 1, c.room, c.action, c.delay_after);
                    }
                } else {
                    println!("Scenary '{}' not found", name);
                }
            }
            _ => {
                println!("Unknown scenario command. Use --help");
            }
        },

        Some(("schedule", sub)) => match sub.subcommand() {
            Some(("start", _)) => {                
                let mut scheduler = ScenarioScheduler::new();                
                if let Ok(mut path) = std::env::current_dir() {
                    path.push("schedule.yaml");
                    if path.exists() {
                        if let Err(e) = scheduler.load_from_file(&path) {
                            tracing::warn!("Не удалось загрузить schedule.yaml: {}", e);
                        } else {
                            info!("Загружен schedule.yaml");
                        }
                    }
                }

                let exec = ScenarioExecutor::new(manager.clone());                
                scheduler.start_scheduler(exec, &mut serial).await;
            }
            Some(("add", add_sub)) => {
                let config_file = add_sub.get_one::<String>("config_file").unwrap();
                let path = Path::new(config_file);
                let tasks: Vec<ScheduledTask> = serde_yaml::from_reader(std::fs::File::open(path)?)?;
                println!("Add {} task to memory schedule.", tasks.len());
                
                let mut schedule_file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("schedule.yaml")?;
                for t in &tasks {
                    serde_yaml::to_writer(&mut schedule_file, &vec![t])?;
                }
            }
            Some(("list", _)) => {
                println!("See all tasks place schedule.yaml in working dir.");
            }
            _ => {
                println!("Unknown schedule command");
            }
        },

        Some(("status", _)) => {
            
            println!("Serial: port={} open={}", comport, serial.is_open());
            println!("Loaded scenarios:");
            manager.list_all().iter().for_each(|s| {
                println!(" • {} — {}", s.name, s.description);
            });
        }

        _ => {
            let mut cmd = cli::build_cli();
            cmd.print_help()?;
            println!();
        }
    }

    Ok(())
}
