use crate::model::{MachineState, SensorMessage, SensorType};
use crate::processor::process_messages;
use crate::state::determine_state;

#[test]
fn test_state_idle() {
    let state = determine_state(Some(40.0), Some(1.2), Some(10.0));
    assert_eq!(state, MachineState::Idle);
}

#[test]
fn test_state_starting() {
    let state = determine_state(Some(45.0), Some(2.0), Some(30.0));
    assert_eq!(state, MachineState::Starting);
}

#[test]
fn test_state_running() {
    let state = determine_state(Some(50.0), Some(3.0), Some(70.0));
    assert_eq!(state, MachineState::Running);
}

#[test]
fn test_state_warning_temperature() {
    let state = determine_state(Some(95.0), Some(2.0), Some(70.0));
    assert_eq!(state, MachineState::Warning);
}

#[test]
fn test_state_warning_vibration() {
    let state = determine_state(Some(40.0), Some(8.5), Some(70.0));
    assert_eq!(state, MachineState::Warning);
}

#[test]
fn test_missing_sensor_unknown() {
    // Missing Power sensor
    let state = determine_state(Some(40.0), Some(1.2), None);
    assert_eq!(state, MachineState::Unknown);
}

#[test]
fn test_invalid_sensor_value_negative_power() {
    // Unphysical negative power value should fail safety check and return Unknown
    let state = determine_state(Some(40.0), Some(1.2), Some(-5.0));
    assert_eq!(state, MachineState::Unknown);
}

#[test]
fn test_duplicate_messages_handling() {
    let messages = vec![
        SensorMessage { message_id: 1, time_stamp: 1000, sensor: SensorType::Temperature, value: 40.0 },
        SensorMessage { message_id: 2, time_stamp: 1000, sensor: SensorType::Vibration, value: 1.2 },
        SensorMessage { message_id: 3, time_stamp: 1000, sensor: SensorType::Power, value: 10.0 },
        // Exact duplicate message
        SensorMessage { message_id: 4, time_stamp: 1000, sensor: SensorType::Power, value: 10.0 },
    ];

    let results = process_messages(&messages);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].state, MachineState::Idle);
}

#[test]
fn test_same_timestamp_conflicting_values() {
    let messages = vec![
        SensorMessage { message_id: 1, time_stamp: 1000, sensor: SensorType::Temperature, value: 40.0 },
        SensorMessage { message_id: 2, time_stamp: 1000, sensor: SensorType::Temperature, value: 95.0 }, // Overwrites 40.0
        SensorMessage { message_id: 3, time_stamp: 1000, sensor: SensorType::Vibration, value: 1.2 },
        SensorMessage { message_id: 4, time_stamp: 1000, sensor: SensorType::Power, value: 70.0 },
    ];

    let results = process_messages(&messages);
    assert_eq!(results.len(), 1);
    // Updated temp value (95.0) triggers Warning state
    assert_eq!(results[0].state, MachineState::Warning);
}

#[test]
fn test_out_of_order_messages() {
    // Messages arrive out of chronological order
    let messages = vec![
        SensorMessage { message_id: 4, time_stamp: 1200, sensor: SensorType::Power, value: 70.0 },
        SensorMessage { message_id: 1, time_stamp: 1000, sensor: SensorType::Temperature, value: 40.0 },
        SensorMessage { message_id: 2, time_stamp: 1000, sensor: SensorType::Vibration, value: 1.2 },
        SensorMessage { message_id: 3, time_stamp: 1000, sensor: SensorType::Power, value: 10.0 },
    ];

    let results = process_messages(&messages);
    assert_eq!(results.len(), 2);
    // Timestamps must be sorted in output: 1000 then 1200
    assert_eq!(results[0].time_stamp, 1000);
    assert_eq!(results[0].state, MachineState::Idle);

    assert_eq!(results[1].time_stamp, 1200);
    // Power (70.0) updated, Temp (40.0) and Vib (1.2) carried over from 1000
    assert_eq!(results[1].state, MachineState::Running);
}

#[test]
fn test_stale_reading_expiration() {
    let messages = vec![
        SensorMessage { message_id: 1, time_stamp: 1000, sensor: SensorType::Temperature, value: 40.0 },
        SensorMessage { message_id: 2, time_stamp: 1000, sensor: SensorType::Vibration, value: 1.2 },
        SensorMessage { message_id: 3, time_stamp: 1000, sensor: SensorType::Power, value: 70.0 },
        // Large timestamp jump (> 500 units stale limit)
        SensorMessage { message_id: 4, time_stamp: 1600, sensor: SensorType::Power, value: 70.0 },
    ];

    let results = process_messages(&messages);
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].state, MachineState::Running);
    // At ts 1600 (delta 600 > 500 limit), Temp and Vib from ts 1000 are stale -> state becomes Unknown
    assert_eq!(results[1].time_stamp, 1600);
    assert_eq!(results[1].state, MachineState::Unknown);
}

#[test]
fn test_unknown_sensor_type_ignored() {
    let messages = vec![
        SensorMessage { message_id: 1, time_stamp: 1000, sensor: SensorType::UnkownSensor, value: 10.0 },
    ];

    let results = process_messages(&messages);
    assert_eq!(results.len(), 0);
}
