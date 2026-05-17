use std::sync::Arc;

use tauri::State;

use crate::application::block::BlockService;
use crate::application::monitor::MonitorService;
use crate::domain::models::{Connection, Rule, RuleAction, RuleTarget};
use crate::infrastructure::sqlite::rules::SqliteRuleRepository;
use crate::infrastructure::windows::connections::WindowsConnectionAdapter;
use crate::infrastructure::windows::firewall::WindowsFirewallAdapter;

pub struct AppState {
    pub monitor: MonitorService,
    pub blocker: BlockService,
}

impl AppState {
    pub fn new() -> Self {
        let connection_port = Arc::new(WindowsConnectionAdapter::new());
        let firewall_port = Arc::new(WindowsFirewallAdapter::new());
        let rule_repository = Arc::new(SqliteRuleRepository::new());

        Self {
            monitor: MonitorService::new(connection_port),
            blocker: BlockService::new(firewall_port, rule_repository),
        }
    }
}

#[tauri::command]
pub fn get_connections(state: State<AppState>) -> Result<Vec<Connection>, String> {
    state.monitor.get_connections().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_rules(state: State<AppState>) -> Result<Vec<Rule>, String> {
    state.blocker.get_rules().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_rule(
    state: State<AppState>,
    process_name: String,
    action: RuleAction,
    target: RuleTarget,
) -> Result<Rule, String> {
    state
        .blocker
        .create_rule(&process_name, action, target)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_rule(state: State<AppState>, id: u32) -> Result<(), String> {
    state.blocker.delete_rule(id).map_err(|e| e.to_string())
}
