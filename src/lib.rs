#![forbid(unsafe_code)]
//! Craft 2D/3D CAD parametric sketch and DXF exporter engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CadError {
    #[error("dimension must be positive")]
    NonPositiveDimension,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CadEntity {
    Line { x1: f64, y1: f64, x2: f64, y2: f64 },
    Circle { cx: f64, cy: f64, radius: f64 },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CadDrawing {
    pub units: String,
    pub entities: Vec<CadEntity>,
}

impl CadDrawing {
    pub fn new(units: impl Into<String>) -> Self {
        Self {
            units: units.into(),
            entities: Vec::new(),
        }
    }

    pub fn add_circle(&mut self, cx: f64, cy: f64, radius: f64) -> Result<(), CadError> {
        if radius <= 0.0 {
            return Err(CadError::NonPositiveDimension);
        }
        self.entities.push(CadEntity::Circle { cx, cy, radius });
        Ok(())
    }

    pub fn add_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.entities.push(CadEntity::Line { x1, y1, x2, y2 });
    }

    pub fn to_dxf(&self) -> String {
        let mut out = String::from("0\nSECTION\n2\nENTITIES\n");
        for e in &self.entities {
            match e {
                CadEntity::Line { x1, y1, x2, y2 } => {
                    out.push_str(&format!(
                        "0\nLINE\n10\n{x1}\n20\n{y1}\n11\n{x2}\n21\n{y2}\n"
                    ));
                }
                CadEntity::Circle { cx, cy, radius } => {
                    out.push_str(&format!("0\nCIRCLE\n10\n{cx}\n20\n{cy}\n40\n{radius}\n"));
                }
            }
        }
        out.push_str("0\nENDSEC\n0\nEOF\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cad_dxf_export_aaa() {
        // Arrange
        let mut d = CadDrawing::new("mm");
        d.add_line(0.0, 0.0, 100.0, 0.0);
        d.add_circle(50.0, 50.0, 25.0).unwrap();

        // Act
        let dxf = d.to_dxf();

        // Assert
        assert!(dxf.contains("LINE"));
        assert!(dxf.contains("CIRCLE"));
        assert!(dxf.contains("EOF"));
    }

    #[test]
    fn test_non_positive_radius_fails_fast_aaa() {
        // Arrange
        let mut d = CadDrawing::new("mm");

        // Act
        let res = d.add_circle(0.0, 0.0, -5.0);

        // Assert
        assert_eq!(res, Err(CadError::NonPositiveDimension));
    }
}
