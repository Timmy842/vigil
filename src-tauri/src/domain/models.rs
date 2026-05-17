use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Protocol {
    Tcp,
    Udp,
}

/// Estados TCP según la IP Helper API (MIB_TCP_STATE).
/// UDP no tiene estado — las entradas UDP siempre serán Unknown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConnectionState {
    Closed,
    Listen,
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    CloseWait,
    Closing,
    LastAck,
    TimeWait,
    DeleteTcb,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub pid: u32,
    pub process_name: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub protocol: Protocol,
    pub state: ConnectionState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuleAction {
    Allow,
    Block,
}

/// A qué se aplica la regla.
/// `Process` usa `process_name` del propio `Rule`.
/// `Ip` y `Port` llevan el valor concreto a filtrar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RuleTarget {
    Process,
    Ip(String),
    Port(u16),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: u32,
    pub process_name: String,
    pub action: RuleAction,
    pub target: RuleTarget,
}
