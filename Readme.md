# Machine Monitoring System

This Rust program processes sensor readings (temperature, vibration, power) and determines the machine state at each timestamp.

---

## 1. Project Overview

The program reads sensor messages from an Excel file, handles duplicate or out-of-order data, filters out stale readings, and outputs the machine state at each timestamp to `output/states.csv`.

---

## 2. Input Format

Input data is read from `input/machine_sensor_test_cases.xlsx` with the following columns:

- `message_id`: Unique ID of the message
- `time_stamp`: Timestamp of the reading
- `sensor`: Type of sensor (`temperature`, `vibration`, `power`, or `unknown_sensor`)
- `value`: Numerical reading value

---

## 3. Machine States

- **IDLE**: Machine is on with low power draw (`Power < 20`, `Temp <= 85`, `Vib <= 6`).
- **STARTING**: Machine is ramping up (`20 <= Power < 50`, `Temp <= 85`, `Vib <= 6`).
- **RUNNING**: Machine is under normal load (`Power >= 50`, `Temp <= 85`, `Vib <= 6`).
- **WARNING**: High temperature (`Temp > 85`) or high vibration (`Vib > 6`).
- **UNKNOWN**: Missing sensor data, stale data (>500 units old), or invalid reading (e.g. `Power < 0`).

---

## 4. Assumptions

- Normal sensor readings arrive every 100 timestamp units.
- Readings older than 500 units are considered stale and ignored.
- If multiple messages arrive for the same sensor at the same timestamp, the latest message is used.
- All 3 sensors (temperature, vibration, power) must have valid, fresh values to determine the state. If any sensor is missing or stale, the state is `UNKNOWN`.
- Safety comes first: high temperature or vibration triggers `WARNING` regardless of power level.

---

## 5. Duplicate Handling

If two messages have the same timestamp and sensor type, inserting into the HashMap overwrites the previous value with the newest one. Duplicate messages have no extra effect.

---

## 6. Out-of-Order Handling

I stored messages in a `BTreeMap<timestamp, HashMap<SensorType, f64>>`. Since `BTreeMap` keeps keys sorted, timestamps are automatically processed in increasing chronological order, even if messages arrive out of order.

---

## 7. Stale-Data Handling

I track the timestamp when each sensor value was recorded. Before calculating state at timestamp `T`, I check if `T - recorded_timestamp <= 500`. If a reading is older than 500 units, it is considered stale and marked as missing (`None`).

---

## 8. Missing-Data Handling

If any of the 3 required sensors (temperature, vibration, power) is missing or stale, `determine_state` returns `UNKNOWN`.

---

## 9. State Determination Rules

| State        | Temperature     | Vibration       | Power                  |
| ------------ | --------------- | --------------- | ---------------------- |
| **IDLE**     | <= 85           | <= 6            | < 20                   |
| **STARTING** | <= 85           | <= 6            | 20 to 50               |
| **RUNNING**  | <= 85           | <= 6            | >= 50                  |
| **WARNING**  | > 85            | > 6             | Any                    |
| **UNKNOWN**  | Missing / Stale | Missing / Stale | Missing, Stale, or < 0 |

---

## 10. How to Run

1. Check code: `cargo check`
2. Run tests: `cargo test`
3. Run main program: `cargo run`

Results are saved to `output/states.csv`.

---

## 11. Testing

Unit tests in `src/tests.rs` cover:

- Normal states (`IDLE`, `STARTING`, `RUNNING`, `WARNING`)
- Duplicate messages and same-timestamp value updates
- Out-of-order message reordering
- Stale sensor readings (>500 units old)
- Missing sensor values and invalid negative power -> `UNKNOWN`
- Unknown sensor types ignored

---

## 12. Scaling to Millions of Messages

For millions of messages:

- Keeping all timestamps in memory in `BTreeMap` will run out of RAM.
- Instead, process incoming data as a stream and drop history older than 500 units.
- Store only the latest reading per sensor in memory, which takes $O(1)$ space.

---

## 14. Restart Recovery

If the program crashes and restarts:

- Save current state (latest timestamp and value per sensor, plus last processed timestamp) to a checkpoint file.
- On restart, read the checkpoint file to restore sensor history before processing new incoming messages.

---

## 15. Important Design Decisions

- Used `calamine` to read XLSX input data efficiently.
- Used `BTreeMap` to automatically sort out-of-order timestamps without manual sort steps.
- Set stale threshold to 500 units (5 normal reporting intervals).
- Temperature and vibration limits override power level so safety warnings are never missed.
