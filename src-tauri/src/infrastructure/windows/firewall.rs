use crate::domain::models::Rule;
use crate::domain::ports::{FirewallPort, Result};

pub struct WindowsFirewallAdapter;

impl WindowsFirewallAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl FirewallPort for WindowsFirewallAdapter {
    fn apply_rule(&self, _rule: &Rule) -> Result<()> {
        // TODO: implementar con Windows Firewall API (INetFwRules::Add)
        // Convención de nombre: "vigil_{rule.id}"
        // - RuleTarget::Process  → ApplicationName = ruta del ejecutable
        // - RuleTarget::Ip(ip)   → RemoteAddresses = ip
        // - RuleTarget::Port(p)  → RemotePorts = p
        Ok(())
    }

    fn remove_rule(&self, _rule: &Rule) -> Result<()> {
        // TODO: implementar con Windows Firewall API (INetFwRules::Remove)
        // Buscar por nombre "vigil_{rule.id}"
        Ok(())
    }
}
