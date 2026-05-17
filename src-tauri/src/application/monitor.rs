use std::sync::Arc;

use crate::domain::models::Connection;
use crate::domain::ports::{ConnectionPort, Result};

pub struct MonitorService {
    connection_port: Arc<dyn ConnectionPort>,
}

impl MonitorService {
    pub fn new(connection_port: Arc<dyn ConnectionPort>) -> Self {
        Self { connection_port }
    }

    pub fn get_connections(&self) -> Result<Vec<Connection>> {
        self.connection_port.get_connections()
    }
}
