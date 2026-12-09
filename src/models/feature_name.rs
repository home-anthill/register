use std::fmt;
use std::str::FromStr;

#[derive(Debug, thiserror::Error)]
#[error("invalid feature name")]
pub struct InvalidFeatureName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureName {
    Pm1,
    Pm25,
    Pm4,
    Pm10,
    VocIndex,
    NoxIndex,
    TemperatureStatus,
    Temperature,
    Humidity,
    Light,
    Motion,
    AirQuality,
    AirPressure,
    Iaq,
    Voc,
    Eco2,
    Altitude,
    Co2,
    Level,
    Ph,
    Online,
    Mode,
    IrCapture,
}

impl FeatureName {
    pub const ALL: &[Self] = &[
        Self::Pm1,
        Self::Pm25,
        Self::Pm4,
        Self::Pm10,
        Self::VocIndex,
        Self::NoxIndex,
        Self::TemperatureStatus,
        Self::Temperature,
        Self::Humidity,
        Self::Light,
        Self::Motion,
        Self::AirQuality,
        Self::AirPressure,
        Self::Iaq,
        Self::Voc,
        Self::Eco2,
        Self::Altitude,
        Self::Co2,
        Self::Level,
        Self::Ph,
        Self::Online,
        Self::Mode,
        Self::IrCapture,
    ];

    pub fn is_float(self) -> bool {
        matches!(
            self,
            Self::Temperature
                | Self::Pm1
                | Self::Pm25
                | Self::Pm4
                | Self::Pm10
                | Self::VocIndex
                | Self::NoxIndex
                | Self::Humidity
                | Self::Light
                | Self::AirPressure
                | Self::Mode
                | Self::Iaq
                | Self::Voc
                | Self::Eco2
                | Self::Altitude
                | Self::Ph
                | Self::Co2
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pm1 => "pm1",
            Self::Pm25 => "pm25",
            Self::Pm4 => "pm4",
            Self::Pm10 => "pm10",
            Self::VocIndex => "vocIndex",
            Self::NoxIndex => "noxIndex",
            Self::TemperatureStatus => "temperatureStatus",
            Self::Temperature => "temperature",
            Self::Humidity => "humidity",
            Self::Light => "light",
            Self::Motion => "motion",
            Self::AirQuality => "airquality",
            Self::AirPressure => "airpressure",
            Self::Iaq => "iaq",
            Self::Voc => "voc",
            Self::Eco2 => "eco2",
            Self::Altitude => "altitude",
            Self::Co2 => "co2",
            Self::Level => "level",
            Self::Ph => "ph",
            Self::Online => "online",
            Self::Mode => "mode",
            Self::IrCapture => "irCapture",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FeatureName;

    #[test]
    fn ir_capture_is_a_supported_integer_feature() {
        let feature = "irCapture".parse::<FeatureName>().unwrap();
        assert_eq!(feature, FeatureName::IrCapture);
        assert!(FeatureName::ALL.contains(&feature));
        assert_eq!(feature.as_str(), "irCapture");
        assert!(!feature.is_float());
    }

    #[test]
    fn mode_is_a_float_feature() {
        assert!(FeatureName::Mode.is_float());
    }
}

impl fmt::Display for FeatureName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for FeatureName {
    type Err = InvalidFeatureName;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pm1" => Ok(Self::Pm1),
            "pm25" => Ok(Self::Pm25),
            "pm4" => Ok(Self::Pm4),
            "pm10" => Ok(Self::Pm10),
            "vocIndex" => Ok(Self::VocIndex),
            "noxIndex" => Ok(Self::NoxIndex),
            "temperatureStatus" => Ok(Self::TemperatureStatus),
            "temperature" => Ok(Self::Temperature),
            "humidity" => Ok(Self::Humidity),
            "light" => Ok(Self::Light),
            "motion" => Ok(Self::Motion),
            "airquality" => Ok(Self::AirQuality),
            "airpressure" => Ok(Self::AirPressure),
            "iaq" => Ok(Self::Iaq),
            "voc" => Ok(Self::Voc),
            "eco2" => Ok(Self::Eco2),
            "altitude" => Ok(Self::Altitude),
            "co2" => Ok(Self::Co2),
            "level" => Ok(Self::Level),
            "ph" => Ok(Self::Ph),
            "online" => Ok(Self::Online),
            "mode" => Ok(Self::Mode),
            "irCapture" => Ok(Self::IrCapture),
            _ => Err(InvalidFeatureName),
        }
    }
}
