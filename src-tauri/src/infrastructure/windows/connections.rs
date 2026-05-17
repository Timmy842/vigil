use crate::domain::models::Connection;
use crate::domain::ports::{ConnectionPort, Result};

pub struct WindowsConnectionAdapter;

impl WindowsConnectionAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ConnectionPort for WindowsConnectionAdapter {
    fn get_connections(&self) -> Result<Vec<Connection>> {
        // TODO: implementar con IP Helper API (GetExtendedTcpTable / GetExtendedUdpTable)
        Ok(vec![])
    }
}
