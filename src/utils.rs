use crate::scenarios::Scenario;
use std::path::Path;
use anyhow::Context;
use serde_yaml;

pub fn load_scenario_from_file(path: &Path) -> anyhow::Result<Scenario> {
    let f = std::fs::File::open(path).with_context(|| format!("open {:?}", path))?;
    let s: Scenario = serde_yaml::from_reader(f)?;
    Ok(s)
}
