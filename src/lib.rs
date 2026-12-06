// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-runtime — SigmaOS runtime component SigmaOS-native component
//!
//! Lifecycle state machine: idle -> running -> stopped, fail-fast transitions.
//! Principles: single responsibility, fail-fast, defensive programming,
//! component isolation, stable API, deterministic tests.

#![forbid(unsafe_code)]

use std::fmt;
/// Errors for `ServiceError` operations. Fail-fast: invalid input is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    /// Service is already running
    AlreadyRunning,
    /// Service is not running
    NotRunning,
    /// Service name must not be empty
    EmptyName,
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => write!(f, "service is already running"),
            Self::NotRunning => write!(f, "service is not running"),
            Self::EmptyName => write!(f, "service name must not be empty"),
        }
    }
}

impl std::error::Error for ServiceError {}

/// Service lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ServiceState {
    /// Created but never started.
    Idle,
    /// Currently running.
    Running,
    /// Started then stopped.
    Stopped,
}

impl ServiceState {
    /// Parse a state name (`idle`, `running`, `stopped`).
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "idle" => Some(Self::Idle),
            "running" => Some(Self::Running),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }

    /// Canonical lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Stopped => "stopped",
        }
    }
}

/// A supervised service handle.
#[derive(Debug)]
pub struct Service {
    name: String,
    state: ServiceState,
}

impl Service {
    /// Create a service; fails fast on empty name.
    pub fn new(name: impl Into<String>) -> Result<Self, ServiceError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ServiceError::EmptyName);
        }
        Ok(Self {
            name,
            state: ServiceState::Idle,
        })
    }

    /// Start the service.
    pub fn start(&mut self) -> Result<(), ServiceError> {
        match self.state {
            ServiceState::Running => Err(ServiceError::AlreadyRunning),
            ServiceState::Idle | ServiceState::Stopped => {
                self.state = ServiceState::Running;
                Ok(())
            }
        }
    }

    /// Stop the service.
    pub fn stop(&mut self) -> Result<(), ServiceError> {
        match self.state {
            ServiceState::Running => {
                self.state = ServiceState::Stopped;
                Ok(())
            }
            _ => Err(ServiceError::NotRunning),
        }
    }

    /// Current state.
    pub fn state(&self) -> ServiceState {
        self.state
    }

    /// Service name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Errors for [`Agent`] operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// Service name must not be empty.
    EmptyName,
    /// A service with that name already exists.
    Duplicate(String),
    /// No service with that name.
    NotFound(String),
    /// Wraps a [`ServiceError`] from a lifecycle transition.
    Service(ServiceError),
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "service name must not be empty"),
            Self::Duplicate(n) => write!(f, "service already exists: {n}"),
            Self::NotFound(n) => write!(f, "no such service: {n}"),
            Self::Service(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AgentError {}

impl From<ServiceError> for AgentError {
    fn from(e: ServiceError) -> Self {
        Self::Service(e)
    }
}

/// An agent supervising a named set of [`Service`]s.
#[derive(Debug, Default)]
pub struct Agent {
    services: std::collections::BTreeMap<String, Service>,
}

impl Agent {
    /// Empty agent.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a service; fails on empty or duplicate name.
    pub fn add(&mut self, name: impl Into<String>) -> Result<(), AgentError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(AgentError::EmptyName);
        }
        if self.services.contains_key(&name) {
            return Err(AgentError::Duplicate(name));
        }
        self.services.insert(name.clone(), Service::new(name)?);
        Ok(())
    }

    /// Remove a service.
    pub fn remove(&mut self, name: &str) -> Result<(), AgentError> {
        self.services
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| AgentError::NotFound(name.to_string()))
    }

    fn with_service(
        &mut self,
        name: &str,
        f: impl FnOnce(&mut Service) -> Result<(), ServiceError>,
    ) -> Result<(), AgentError> {
        let svc = self
            .services
            .get_mut(name)
            .ok_or_else(|| AgentError::NotFound(name.to_string()))?;
        f(svc).map_err(AgentError::Service)
    }

    /// Start a service.
    pub fn start(&mut self, name: &str) -> Result<(), AgentError> {
        self.with_service(name, Service::start)
    }

    /// Stop a service.
    pub fn stop(&mut self, name: &str) -> Result<(), AgentError> {
        self.with_service(name, Service::stop)
    }

    /// Restart a service (stop then start; a stopped/idle service just starts).
    pub fn restart(&mut self, name: &str) -> Result<(), AgentError> {
        self.with_service(name, |s| {
            if s.state() == ServiceState::Running {
                s.stop()?;
            }
            s.start()
        })
    }

    /// Service state, if registered.
    pub fn status(&self, name: &str) -> Option<ServiceState> {
        self.services.get(name).map(Service::state)
    }

    /// Iterate over `(name, state)` pairs in name order.
    pub fn services(&self) -> impl Iterator<Item = (&str, ServiceState)> {
        self.services.iter().map(|(n, s)| (n.as_str(), s.state()))
    }

    /// Number of registered services.
    pub fn len(&self) -> usize {
        self.services.len()
    }

    /// Whether no services are registered.
    pub fn is_empty(&self) -> bool {
        self.services.is_empty()
    }

    /// Persist the agent state as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        let map: std::collections::BTreeMap<&str, ServiceState> = self
            .services
            .iter()
            .map(|(n, s)| (n.as_str(), s.state()))
            .collect();
        let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Load persisted state; missing file yields an empty agent.
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(e.to_string()),
        };
        let map: std::collections::BTreeMap<String, ServiceState> =
            serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let mut agent = Self::new();
        for (name, state) in map {
            let mut svc = Service::new(name.clone()).map_err(|e| e.to_string())?;
            match state {
                ServiceState::Idle => {}
                ServiceState::Running => svc.start().map_err(|e| e.to_string())?,
                ServiceState::Stopped => {
                    svc.start().map_err(|e| e.to_string())?;
                    svc.stop().map_err(|e| e.to_string())?;
                }
            }
            agent.services.insert(name, svc);
        }
        Ok(agent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_transitions() {
        let mut s = Service::new("demo").unwrap();
        assert_eq!(s.state(), ServiceState::Idle);
        s.start().unwrap();
        assert_eq!(s.state(), ServiceState::Running);
        s.stop().unwrap();
        assert_eq!(s.state(), ServiceState::Stopped);
    }

    #[test]
    fn double_start_fails() {
        let mut s = Service::new("demo").unwrap();
        s.start().unwrap();
        assert_eq!(s.start(), Err(ServiceError::AlreadyRunning));
    }

    #[test]
    fn stop_when_idle_fails() {
        let mut s = Service::new("demo").unwrap();
        assert_eq!(s.stop(), Err(ServiceError::NotRunning));
    }

    #[test]
    fn empty_name_fails() {
        assert!(Service::new(" ").is_err());
    }

    #[test]
    fn agent_lifecycle() {
        let mut a = Agent::new();
        a.add("web").unwrap();
        assert!(matches!(a.add("web"), Err(AgentError::Duplicate(_))));
        a.start("web").unwrap();
        assert_eq!(a.status("web"), Some(ServiceState::Running));
        a.restart("web").unwrap();
        assert_eq!(a.status("web"), Some(ServiceState::Running));
        a.stop("web").unwrap();
        assert_eq!(a.status("web"), Some(ServiceState::Stopped));
        assert!(matches!(a.start("ghost"), Err(AgentError::NotFound(_))));
    }

    #[test]
    fn agent_persistence_roundtrip() {
        let dir = std::env::temp_dir().join(format!("apm-agent-{}", std::process::id()));
        let path = dir.join("state.json");
        let mut a = Agent::new();
        a.add("web").unwrap();
        a.add("db").unwrap();
        a.start("web").unwrap();
        a.save_to(&path).unwrap();
        let b = Agent::load_from(&path).unwrap();
        assert_eq!(b.status("web"), Some(ServiceState::Running));
        assert_eq!(b.status("db"), Some(ServiceState::Idle));
        assert_eq!(b.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Backwards-compatible component handle (kept for existing callers/tests).
#[derive(Debug, Default)]
pub struct Component {
    name: &'static str,
}

impl Component {
    /// Create the component handle.
    pub fn new() -> Self {
        Self {
            name: "SigmaOS Component",
        }
    }

    /// Component name.
    pub fn name(&self) -> &'static str {
        self.name
    }
}
