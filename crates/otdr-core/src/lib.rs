//! Deterministic OTDR identity and profile foundation.
//! Parsing native SOR and workbook injection remain deliberately unimplemented.

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wavelength {
    Nm1310,
    Nm1550,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Identity {
    Feeder { tube: u16, core: u16 },
    Cluster { line: String, fat: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution<T> {
    Resolved(T),
    Review { reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub identity: String,
    pub wavelength: Wavelength,
    pub length_km: f64,
    pub attenuation_db_per_km: f64,
}

pub fn resolve_identity(filename: &str, metadata_identity: Option<&str>) -> Resolution<Identity> {
    let from_name = parse_identity(filename);
    let from_meta = match metadata_identity {
        Some(identity) => match parse_identity_text(identity) {
            Some(identity) => Some(identity),
            None => {
                return Resolution::Review {
                    reason: "metadata identity not recognized; manual review required".into(),
                }
            }
        },
        None => None,
    };

    match (from_name, from_meta) {
        (Some(a), Some(b)) if a != b => Resolution::Review {
            reason: format!("identity conflict: filename={a:?}, metadata={b:?}"),
        },
        (Some(a), _) | (_, Some(a)) => Resolution::Resolved(a),
        _ => Resolution::Review {
            reason: "identity not recognized; manual review required".into(),
        },
    }
}

fn parse_identity(filename: &str) -> Option<Identity> {
    parse_identity_text(filename)
}

fn parse_identity_text(text: &str) -> Option<Identity> {
    let feeder =
        Regex::new(r"(?i)(?:^|[^A-Z0-9])T\s*(\d{1,3})\s*C\s*(\d{1,4})(?:$|[^A-Z0-9])").ok()?;
    if let Some(c) = feeder.captures(text) {
        return Some(Identity::Feeder {
            tube: c.get(1)?.as_str().parse().ok()?,
            core: c.get(2)?.as_str().parse().ok()?,
        });
    }

    let cluster = Regex::new(r"(?i)\b([A-Z][A-Z0-9_.-]*?)\s*FAT\s*A?\s*[-_ ]?(\d{1,2})\b").ok()?;
    if let Some(c) = cluster.captures(text) {
        let fat: u8 = c.get(2)?.as_str().parse().ok()?;
        if (1..=40).contains(&fat) {
            return Some(Identity::Cluster {
                line: c
                    .get(1)?
                    .as_str()
                    .trim_matches(|ch: char| matches!(ch, '-' | '_' | '.' | ' '))
                    .to_ascii_uppercase(),
                fat,
            });
        }
    }
    None
}

pub fn resolve_wavelength(filename: &str, metadata_nm: Option<u16>) -> Resolution<Wavelength> {
    let filename = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    let from_1310 = contains_numeric_token(filename, "1310");
    let from_1550 = contains_numeric_token(filename, "1550");
    let from_name = match (from_1310, from_1550) {
        (true, false) => Some(Wavelength::Nm1310),
        (false, true) => Some(Wavelength::Nm1550),
        (false, false) => None,
        (true, true) => {
            return Resolution::Review {
                reason: "multiple wavelengths found in filename".into(),
            }
        }
    };
    let from_meta = match metadata_nm {
        Some(1310) => Some(Wavelength::Nm1310),
        Some(1550) => Some(Wavelength::Nm1550),
        Some(v) => {
            return Resolution::Review {
                reason: format!("unsupported wavelength metadata: {v}"),
            }
        }
        None => None,
    };
    match (from_name, from_meta) {
        (Some(a), Some(b)) if a != b => Resolution::Review {
            reason: "wavelength conflict between filename and metadata".into(),
        },
        (Some(a), _) | (_, Some(a)) => Resolution::Resolved(a),
        _ => Resolution::Review {
            reason: "wavelength unknown; manual review required".into(),
        },
    }
}

fn contains_numeric_token(text: &str, token: &str) -> bool {
    let bytes = text.as_bytes();
    let token = token.as_bytes();
    bytes
        .windows(token.len())
        .enumerate()
        .any(|(index, window)| {
            window == token
                && !index
                    .checked_sub(1)
                    .and_then(|previous| bytes.get(previous))
                    .is_some_and(u8::is_ascii_digit)
                && !bytes
                    .get(index + token.len())
                    .is_some_and(u8::is_ascii_digit)
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub label_row: u32,
    pub label_col: u32,
    pub length_1310: (u32, u32),
    pub loss_1310: (u32, u32),
    pub length_1550: (u32, u32),
    pub loss_1550: (u32, u32),
}

pub fn cluster_fat_cell(fat: u8) -> Result<Cell, CoreError> {
    if !(1..=40).contains(&fat) {
        return Err(CoreError::InvalidInput(format!(
            "FAT must be 1..=40, got {fat}"
        )));
    }
    let t = u32::from((fat - 1) / 5) + 1;
    let f = u32::from((fat - 1) % 5);
    let col = if t <= 4 { 5 } else { 13 };
    let row = if t <= 4 {
        12 + (t - 1) * 12 + f * 2
    } else {
        12 + (t - 5) * 12 + f * 2
    };
    Ok(Cell {
        label_row: row,
        label_col: col,
        length_1310: (row, col + 1),
        loss_1310: (row, col + 2),
        length_1550: (row + 1, col + 1),
        loss_1550: (row + 1, col + 3),
    })
}

pub fn parse_sor(_bytes: &[u8]) -> Result<Measurement, CoreError> {
    Err(CoreError::NotImplemented(
        "native SOR decoder requires genuine vendor SOR fixtures and format-specific validation",
    ))
}

pub fn inject_workbook(
    _template: &[u8],
    _measurements: &[Measurement],
) -> Result<Vec<u8>, CoreError> {
    Err(CoreError::NotImplemented(
        "XLSX injection requires template scanning, style-preservation and round-trip validation",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeder_identity_from_filename() {
        assert_eq!(
            resolve_identity("SEG02_T12C034_1310.sor", None),
            Resolution::Resolved(Identity::Feeder { tube: 12, core: 34 })
        );
    }

    #[test]
    fn cluster_identity_from_filename() {
        assert_eq!(
            resolve_identity("KNRN01-1.047 FAT A10 1550.sor", None),
            Resolution::Resolved(Identity::Cluster {
                line: "KNRN01-1.047".into(),
                fat: 10
            })
        );
    }

    #[test]
    fn identity_conflict_requires_review() {
        assert!(matches!(
            resolve_identity("T1C2.sor", Some("T1C3")),
            Resolution::Review { .. }
        ));
    }

    #[test]
    fn unrecognized_metadata_identity_requires_review() {
        assert!(matches!(
            resolve_identity("T1C2.sor", Some("unrecognized")),
            Resolution::Review { .. }
        ));
    }

    #[test]
    fn unknown_identity_requires_review() {
        assert!(matches!(
            resolve_identity("unknown.sor", None),
            Resolution::Review { .. }
        ));
    }

    #[test]
    fn wavelength_conflict_requires_review() {
        assert!(matches!(
            resolve_wavelength("1310.sor", Some(1550)),
            Resolution::Review { .. }
        ));
    }

    #[test]
    fn wavelength_filename_requires_unambiguous_numeric_token() {
        assert_eq!(
            resolve_wavelength("trace_1310nm.sor", None),
            Resolution::Resolved(Wavelength::Nm1310)
        );
        assert!(matches!(
            resolve_wavelength("trace_13100nm.sor", None),
            Resolution::Review { .. }
        ));
        assert!(matches!(
            resolve_wavelength("trace_1310_1550.sor", None),
            Resolution::Review { .. }
        ));
        assert_eq!(
            resolve_wavelength("/1310/trace_1550.sor", None),
            Resolution::Resolved(Wavelength::Nm1550)
        );
    }

    #[test]
    fn fat_40_mapping() {
        let c = cluster_fat_cell(40).unwrap();
        assert_eq!(c.label_row, 56);
        assert_eq!(c.label_col, 13);
    }

    #[test]
    fn fat_out_of_range_is_rejected() {
        assert!(cluster_fat_cell(41).is_err());
    }

    #[test]
    fn parser_does_not_fake_measurements() {
        assert!(matches!(parse_sor(&[]), Err(CoreError::NotImplemented(_))));
    }

    #[test]
    fn workbook_injection_remains_unimplemented() {
        assert!(matches!(
            inject_workbook(&[], &[]),
            Err(CoreError::NotImplemented(_))
        ));
    }
}
