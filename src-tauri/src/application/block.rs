use std::sync::Arc;

use crate::domain::models::{Rule, RuleAction, RuleTarget};
use crate::domain::ports::{FirewallPort, Result, RuleRepository};

pub struct BlockService {
    firewall_port: Arc<dyn FirewallPort>,
    rule_repository: Arc<dyn RuleRepository>,
}

impl BlockService {
    pub fn new(firewall_port: Arc<dyn FirewallPort>, rule_repository: Arc<dyn RuleRepository>) -> Self {
        Self { firewall_port, rule_repository }
    }

    pub fn get_rules(&self) -> Result<Vec<Rule>> {
        self.rule_repository.get_rules()
    }

    pub fn create_rule(&self, process_name: &str, action: RuleAction, target: RuleTarget) -> Result<Rule> {
        // Primero persistimos para obtener el id, que se usa como nombre en Windows Firewall.
        let rule = self.rule_repository.create_rule(process_name, action, target)?;
        if let Err(e) = self.firewall_port.apply_rule(&rule) {
            // Rollback: si el firewall falla, eliminamos la regla de la BD.
            let _ = self.rule_repository.delete_rule(rule.id);
            return Err(e);
        }
        Ok(rule)
    }

    pub fn delete_rule(&self, id: u32) -> Result<()> {
        // Necesitamos el Rule completo para que el adaptador sepa qué eliminar en el firewall.
        let rule = self.rule_repository.find_by_id(id)?;
        self.firewall_port.remove_rule(&rule)?;
        self.rule_repository.delete_rule(id)
    }
}
