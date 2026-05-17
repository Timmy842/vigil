use std::sync::Arc;

use crate::domain::error::VigilError;
use crate::domain::models::{Connection, Rule, RuleAction, RuleTarget};

pub type Result<T> = std::result::Result<T, VigilError>;

/// Lee las conexiones de red activas del sistema operativo.
pub trait ConnectionPort: Send + Sync {
    fn get_connections(&self) -> Result<Vec<Connection>>;
}

/// Aplica y elimina reglas en el firewall del sistema operativo.
/// Recibe el `Rule` completo para que el adaptador tenga todo el contexto
/// (acción, target y el `id` que usa como nombre único en Windows Firewall).
pub trait FirewallPort: Send + Sync {
    fn apply_rule(&self, rule: &Rule) -> Result<()>;
    fn remove_rule(&self, rule: &Rule) -> Result<()>;
}

/// Persiste las reglas en la base de datos local.
pub trait RuleRepository: Send + Sync {
    fn get_rules(&self) -> Result<Vec<Rule>>;
    fn create_rule(&self, process_name: &str, action: RuleAction, target: RuleTarget) -> Result<Rule>;
    fn delete_rule(&self, id: u32) -> Result<()>;
    fn find_by_id(&self, id: u32) -> Result<Rule>;
}

// Blanket impls para Arc<dyn Trait> — permite pasar Arc<dyn Port> donde se espera &dyn Port.

impl<T: ConnectionPort + ?Sized> ConnectionPort for Arc<T> {
    fn get_connections(&self) -> Result<Vec<Connection>> {
        (**self).get_connections()
    }
}

impl<T: FirewallPort + ?Sized> FirewallPort for Arc<T> {
    fn apply_rule(&self, rule: &Rule) -> Result<()> {
        (**self).apply_rule(rule)
    }
    fn remove_rule(&self, rule: &Rule) -> Result<()> {
        (**self).remove_rule(rule)
    }
}

impl<T: RuleRepository + ?Sized> RuleRepository for Arc<T> {
    fn get_rules(&self) -> Result<Vec<Rule>> {
        (**self).get_rules()
    }
    fn create_rule(&self, process_name: &str, action: RuleAction, target: RuleTarget) -> Result<Rule> {
        (**self).create_rule(process_name, action, target)
    }
    fn delete_rule(&self, id: u32) -> Result<()> {
        (**self).delete_rule(id)
    }
    fn find_by_id(&self, id: u32) -> Result<Rule> {
        (**self).find_by_id(id)
    }
}
