use crate::model::MachineState;

// Upper thermal limit (°C) above which component wear or dangerous overheating occurs.
pub const TEMP_WARNING_THRESHOLD: f64 = 85.0;

// Maximum acceptable vibration intensity (mm/s) before structural mechanical distress is flagged.
pub const VIB_WARNING_THRESHOLD: f64 = 6.0;

// Minimum power draw (Watts) indicating the main motor drives are fully engaged.
pub const POWER_RUNNING_THRESHOLD: f64 = 50.0;

// Threshold distinguishing low idle power consumption from active motor acceleration during startup.
pub const POWER_STARTING_THRESHOLD: f64 = 20.0;

/// Evaluates active sensor values against operational boundaries to determine machine state.
/// Returns MachineState::Unknown if required readings are missing or physically impossible (e.g. negative power).
pub fn determine_state(temp: Option<f64>, vib: Option<f64>, power: Option<f64>) -> MachineState {
    // All three primary physical metrics are mandatory to determine state safely.
    let (t, v, p) = match (temp, vib, power) {
        (Some(t), Some(v), Some(p)) => (t, v, p),
        _ => return MachineState::Unknown,
    };

    // Discard unphysical values such as negative power draw.
    if p < 0.0 {
        return MachineState::Unknown;
    }

    // Safety checks take top priority over operational state. High thermal or vibration signals trigger warning.
    if t > TEMP_WARNING_THRESHOLD || v > VIB_WARNING_THRESHOLD {
        return MachineState::Warning;
    }

    // Normal operational states classified strictly by electrical power draw.
    if p >= POWER_RUNNING_THRESHOLD {
        MachineState::Running
    } else if p >= POWER_STARTING_THRESHOLD {
        MachineState::Starting
    } else {
        MachineState::Idle
    }
}
