use serde::{Deserialize, Serialize};

use std::{error::Error, fs, io::ErrorKind};

#[derive(Serialize, Deserialize, Default)]
pub struct History {
    pub records: Vec<String>,
}

const HISTORY_FILEPATH: &str = "conversion.json";

fn load_history() -> Result<History, Box<dyn Error>> {
    match fs::read_to_string(HISTORY_FILEPATH) {
        Ok(data) => {
            let history: History = serde_json::from_str(&data)?;
            Ok(history)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(History::default()),
        Err(e) => Err(e.into()),
    }
}

pub fn append_history(record: String) -> Result<(), Box<dyn Error>> {
    let mut history = load_history()?;
    history.records.push(record);
    let json_string = serde_json::to_string_pretty(&history)?;
    fs::write(HISTORY_FILEPATH, json_string)?;
    Ok(())
}

pub fn print_history() -> Result<(), Box<dyn Error>> {
    let history = load_history()?;
    if history.records.is_empty() {
        println!("Belum ada riwayat konversi.");
    } else {
        println!("Riwayat Konversi:");
        for (i, record) in history.records.iter().enumerate() {
            println!("{}. {}", i + 1, record)
        }
    }
    Ok(())
}
