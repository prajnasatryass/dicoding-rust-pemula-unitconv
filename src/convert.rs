use std::{error::Error, str::FromStr};

use crate::{history::append_history, unit::Unit};

pub fn convert_unit(from: String, to: String, value: f64) -> Result<(), Box<dyn Error>> {
    let from = Unit::from_str(&from)
        .map_err(|unit_name| format!("[ERROR] Satuan asal '{}' tidak dikenali", unit_name))?;
    let to = Unit::from_str(&to)
        .map_err(|unit_name| format!("[ERROR] Satuan tujuan '{}' tidak dikenali", unit_name))?;

    if from.get_category() != to.get_category() {
        return Err(format!(
            "[ERROR] Tidak dapat mengonversi satuan yang berbeda kategori: [{}] {} → [{}] {}",
            from.get_category().get_name(),
            from.get_name(),
            to.get_category().get_name(),
            to.get_name()
        )
        .into());
    }

    let base = from.to_base(value);
    let result = to.from_base(base);

    let record = format!(
        "{} {} = {} {}",
        value,
        from.get_symbol(),
        result,
        to.get_symbol()
    );

    println!("{}", record);

    append_history(record)?;

    Ok(())
}
