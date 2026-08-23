/* This file just parse the incoming data */
/* Used  calamine library for reading the xlxs file
    1. It is incredibly fast
    2. Process file row by row which makes it memory efficient
*/
use calamine::{DataType, Reader, Xlsx, open_workbook};

use crate::model::SensorMessage;
use crate::model::SensorType;
pub fn data_parser() -> Vec<SensorMessage> {
    let mut workbook: Xlsx<_> = open_workbook("./input/machine_sensor_test_cases.xlsx")
        .expect("Cannot able to the excel file");

    let range = workbook
        .worksheet_range("Sensor Messages")
        .expect("Cannot read Sheet 1 data");

    //Create a vectore where we are going to store the parse data
    let mut data: Vec<SensorMessage> = Vec::new();

    //Skip the first row because it contains the column names
    for row in range.rows().skip(1) {
        /* Important thing
           calamine library give data object , we have to extract the value from it
        */
        let message_id: i64 = row[0].get_float().expect("message_id must be an integer") as i64;
        let time_stamp: i64 = row[1].get_float().expect("time_stamp should be number") as i64;
        let sensor = match row[2].get_string() {
            Some("temperature") => SensorType::Temperature,
            Some("vibration") => SensorType::Vibration,
            Some("unknown_sensor") => SensorType::UnkownSensor,
            Some("power") => SensorType::Power,
            _ => panic!("Invalid sensor type"),
        };
        let value = row[3].get_float().expect("value must be numeric");
        let sensor_message = SensorMessage {
            message_id,
            time_stamp,
            sensor,
            value,
        };
        data.push(sensor_message);
    }
    data
}
