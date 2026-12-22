//! OTDR Auto Injector core. Parsing/injection are deliberately not faked.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("not implemented: {0}")]
    NotImplemented(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wavelength { Nm1310, Nm1550 }

#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub identity: String,
    pub wavelength: Wavelength,
    pub length_km: f64,
    pub attenuation_db_per_km: f64,
}

pub fn parse_sor(_bytes: &[u8]) -> Result<Measurement, CoreError> {
    Err(CoreError::NotImplemented("native SOR decoder; implement against vendor SOR specifications and real fixtures"))
}

pub fn inject_workbook(_template: &[u8], _measurements: &[Measurement]) -> Result<Vec<u8>, CoreError> {
    Err(CoreError::NotImplemented("Excel workbook injection and feature-preservation validation"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parser_abstains_instead_of_fabricating_measurements() {
        assert!(matches!(parse_sor(b"not a real SOR"), Err(CoreError::NotImplemented(_))));
    }
    #[test]
    fn injection_abstains_until_implemented() {
        assert!(matches!(inject_workbook(&[], &[]), Err(CoreError::NotImplemented(_))));
    }
}
