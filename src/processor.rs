use crate::model::{MachineState, SensorMessage, SensorType};
use crate::parser::data_parser;
use crate::state::determine_state;
use std::collections::{BTreeMap, HashMap};
use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::Path;

// Readings older than 500 units are considered expired and discarded from state calculation.
pub const STALE_THRESHOLD: i64 = 500;

/// Struct holding the evaluation outcome for a single timeline step.
#[derive(Debug, Clone, PartialEq)]
pub struct StateResult {
    pub time_stamp: i64,
    pub state: MachineState,
    pub temperature: Option<f64>,
    pub vibration: Option<f64>,
    pub power: Option<f64>,
}

/// Processes a list of raw sensor messages chronologically and calculates state per timestamp.
pub fn process_messages(messages: &[SensorMessage]) -> Vec<StateResult> {
    // BTreeMap sorts timestamps automatically, placing out-of-order messages into correct temporal position.
    // Inner HashMap deduplicates same-timestamp readings by overwriting older entries with the newest value.
    let mut timeline: BTreeMap<i64, HashMap<SensorType, f64>> = BTreeMap::new();
    for msg in messages {
        // Unknown sensor types are excluded as they provide no valid operational metrics.
        if msg.sensor == SensorType::UnkownSensor {
            continue;
        }

        timeline
            .entry(msg.time_stamp)
            .or_insert_with(HashMap::new)
            .insert(msg.sensor, msg.value);
    }

    // Tracks the most recent valid value and origin timestamp for each physical sensor.
    let mut latest_readings: HashMap<SensorType, (i64, f64)> = HashMap::new();
    let mut results = Vec::new();

    // Iterate through unique timestamps in ascending order.
    for (&curr_ts, current_readings) in &timeline {
        // Update history cache with newly arrived sensor readings at this timestamp.
        for (&sensor, &value) in current_readings {
            latest_readings.insert(sensor, (curr_ts, value));
        }

        // Helper to check if a cached reading is still fresh according to our stale threshold.
        let get_fresh_value = |sensor: SensorType| -> Option<f64> {
            if let Some(&(rec_ts, val)) = latest_readings.get(&sensor) {
                if curr_ts - rec_ts <= STALE_THRESHOLD {
                    return Some(val);
                }
            }
            None
        };

        let temp = get_fresh_value(SensorType::Temperature);
        let vib = get_fresh_value(SensorType::Vibration);
        let power = get_fresh_value(SensorType::Power);

        let state = determine_state(temp, vib, power);

        results.push(StateResult {
            time_stamp: curr_ts,
            state,
            temperature: temp,
            vibration: vib,
            power,
        });
    }

    results
}

/// Convenience function that parses default input file and processes all state transitions.
pub fn run_processing_pipeline() -> Vec<StateResult> {
    let raw_messages = data_parser();
    process_messages(&raw_messages)
}

/// Exports calculated state results to a CSV file in output/ directory.
pub fn export_states_csv(results: &[StateResult], output_path: &str) -> std::io::Result<()> {
    if let Some(parent) = Path::new(output_path).parent() {
        create_dir_all(parent)?;
    }

    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);

    writeln!(writer, "timestamp,state")?;
    for res in results {
        writeln!(writer, "{},{}", res.time_stamp, res.state)?;
    }

    writer.flush()?;
    Ok(())
}
