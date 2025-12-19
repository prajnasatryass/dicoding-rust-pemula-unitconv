use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Category {
    Temperature,
    Length,
}

impl Category {
    pub fn get_name(&self) -> &str {
        match self {
            Category::Temperature => "Suhu",
            Category::Length => "Panjang",
        }
    }
}

const SUPPORTED_CATEGORIES: &[Category] = &[Category::Temperature, Category::Length];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
    Centimeter,
    Meter,
    Kilometer,
    Inch,
    Mile,
}

const SUPPORTED_UNITS: &[Unit] = &[
    Unit::Celsius,
    Unit::Fahrenheit,
    Unit::Kelvin,
    Unit::Centimeter,
    Unit::Meter,
    Unit::Kilometer,
    Unit::Inch,
    Unit::Mile,
];

impl Unit {
    pub fn get_name(&self) -> &str {
        match self {
            Unit::Celsius => "Celsius",
            Unit::Fahrenheit => "Fahrenheit",
            Unit::Kelvin => "Kelvin",
            Unit::Centimeter => "Centimeter",
            Unit::Meter => "Meter",
            Unit::Kilometer => "Kilometer",
            Unit::Inch => "Inch",
            Unit::Mile => "Mile",
        }
    }

    pub fn get_symbol(&self) -> &str {
        match self {
            Unit::Celsius => "°C",
            Unit::Fahrenheit => "°F",
            Unit::Kelvin => "K",
            Unit::Centimeter => "cm",
            Unit::Meter => "m",
            Unit::Kilometer => "km",
            Unit::Inch => "in",
            Unit::Mile => "mi",
        }
    }

    pub fn get_category(&self) -> Category {
        match self {
            Unit::Celsius | Unit::Fahrenheit | Unit::Kelvin => Category::Temperature,
            Unit::Centimeter | Unit::Meter | Unit::Kilometer | Unit::Inch | Unit::Mile => {
                Category::Length
            }
        }
    }

    pub fn from_base(self, base: f64) -> f64 {
        match self {
            // Temperature
            Unit::Celsius => base - 273.15,
            Unit::Fahrenheit => (base - 273.15) * 9.0 / 5.0 + 32.0,
            Unit::Kelvin => base,

            // Length
            Unit::Centimeter => base * 100.0,
            Unit::Meter => base,
            Unit::Kilometer => base / 1_000.0,
            Unit::Inch => base / 0.0254,
            Unit::Mile => base / 1_609.344,
        }
    }

    pub fn to_base(self, value: f64) -> f64 {
        match self {
            // Temperature
            Unit::Celsius => value + 273.15,
            Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0 + 273.15,
            Unit::Kelvin => value,

            // Length
            Unit::Centimeter => value / 100.0,
            Unit::Meter => value,
            Unit::Kilometer => value * 1_000.0,
            Unit::Inch => value * 0.0254,
            Unit::Mile => value * 1_609.344,
        }
    }
}

impl Display for Unit {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{} ({})", self.get_name(), self.get_symbol())
    }
}

impl FromStr for Unit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "celsius" | "celcius" | "°c" | "c" => Ok(Unit::Celsius),
            "fahrenheit" | "°f" | "f" => Ok(Unit::Fahrenheit),
            "kelvin" | "k" => Ok(Unit::Kelvin),
            "centimeter" | "centimeters" | "centimetre" | "centimetres" | "cm" => {
                Ok(Unit::Centimeter)
            }
            "meter" | "meters" | "metre" | "metres" | "m" => Ok(Unit::Meter),
            "kilometer" | "kilometers" | "kilometre" | "kilometres" | "km" => Ok(Unit::Kilometer),
            "inch" | "inches" | "in" => Ok(Unit::Inch),
            "mile" | "miles" | "mi" => Ok(Unit::Mile),
            _ => Err(s.into()),
        }
    }
}

pub fn list_supported_units() {
    println!("Satuan yang didukung:\n");
    for category in SUPPORTED_CATEGORIES {
        println!("{}", category.get_name().to_uppercase());
        println!("--------------------");

        for (i, unit) in SUPPORTED_UNITS
            .iter()
            .filter(|u| u.get_category() == *category)
            .enumerate()
        {
            println!("{}. {}", i + 1, unit)
        }

        println!();
    }
}
