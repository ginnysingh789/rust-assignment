mod model;
mod parser;
mod processor;
mod state;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

fn main() {
    println!("--- Machine Monitoring System ---");
    println!("Parsing sensor data and determining machine state history...");

    let results = processor::run_processing_pipeline();
    println!("Processed {} distinct timestamps.", results.len());

    // Print summary breakdown of machine states across the dataset.
    let mut state_counts = HashMap::new();
    for res in &results {
        *state_counts.entry(res.state).or_insert(0) += 1;
        println!(
            "Timestamp: {:4} | State: {:8} | Temp: {:<4?} | Vib: {:<4?} | Power: {:<4?}",
            res.time_stamp, res.state, res.temperature, res.vibration, res.power
        );
    }

    println!("\nState Summary:");
    for (state, count) in &state_counts {
        println!("  - {:8}: {} timestamps", state, count);
    }

    let output_file = "./output/states.csv";
    match processor::export_states_csv(&results, output_file) {
        Ok(_) => println!("\nSuccessfully generated output state report at: {}", output_file),
        Err(e) => eprintln!("\nFailed to write output state report: {}", e),
    }
}
