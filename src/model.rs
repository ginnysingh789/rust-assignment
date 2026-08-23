use std::fmt;

// Derived traits allow SensorType to serve as HashMap keys and assist in debugging output.
#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub enum SensorType {
    Temperature,
    Vibration,
    Power,
    UnkownSensor,
}

// SensorMessage represents a raw incoming reading parsed from the sensor stream.
#[derive(Debug, Clone)]
pub struct SensorMessage {
    #[allow(dead_code)]
    pub message_id: i64,
    pub time_stamp: i64,
    pub sensor: SensorType,
    pub value: f64,
}

// MachineState captures the overall status of the monitored equipment at any point in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MachineState {
    Idle,
    Starting,
    Running,
    Warning,
    Unknown,
}

// Implement Display so state names format cleanly into CSV reports matching required upper-case names.
impl fmt::Display for MachineState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MachineState::Idle => write!(f, "IDLE"),
            MachineState::Starting => write!(f, "STARTING"),
            MachineState::Running => write!(f, "RUNNING"),
            MachineState::Warning => write!(f, "WARNING"),
            MachineState::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

