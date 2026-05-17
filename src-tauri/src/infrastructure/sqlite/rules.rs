use crate::domain::error::VigilError;
use crate::domain::models::{Rule, RuleAction, RuleTarget};
use crate::domain::ports::{Result, RuleRepository};

pub struct SqliteRuleRepository;

impl SqliteRuleRepository {
    pub fn new() -> Self {
        Self
    }
}

impl RuleRepository for SqliteRuleRepository {
    fn get_rules(&self) -> Result<Vec<Rule>> {
        // TODO: implementar con rusqlite
        Ok(vec![])
    }

    fn create_rule(&self, _process_name: &str, _action: RuleAction, _target: RuleTarget) -> Result<Rule> {
        // TODO: implementar con rusqlite (INSERT + last_insert_rowid)
        Err(VigilError::Database("SQLite aún no implementado".to_string()))
    }

    fn delete_rule(&self, _id: u32) -> Result<()> {
        // TODO: implementar con rusqlite (DELETE WHERE id = ?)
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Rule> {
        // TODO: implementar con rusqlite (SELECT WHERE id = ?)
        Err(VigilError::RuleNotFound(id))
    }
}
