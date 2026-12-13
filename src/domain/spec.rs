//! SPEC-01 的受理前规格。请求顺序、通道顺序与采集顺序都有科学含义。

use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisSpec {
    pub batch_order: [String; 2],
    pub difference: String,
    pub requested_quantities: Vec<Quantity>,
    pub window: Window,
    pub window_overrides: Vec<WindowOverride>,
    pub algorithm_version: String,
    pub parameters: BTreeMap<String, String>,
    pub numeric_policy_version: String,
    pub quality_version: String,
    pub condition_rule_version: String,
    pub evidence_rule_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Quantity {
    RfDipChange(String),
    /// [i, j] 表示 (B_i − B_j) − (A_i − A_j)。
    RfSpacingChange([String; 2]),
}

impl Quantity {
    pub fn parse(name: &str, channels: Vec<String>) -> Result<Self, QuantityError> {
        let count = channels.len();
        match name {
            "rf_dip_change" => {
                let [id] = channels
                    .try_into()
                    .map_err(|_| QuantityError::ChannelCount {
                        expected: 1,
                        actual: count,
                    })?;
                Ok(Self::RfDipChange(id))
            }
            "rf_spacing_change" => {
                let pair = channels
                    .try_into()
                    .map_err(|_| QuantityError::ChannelCount {
                        expected: 2,
                        actual: count,
                    })?;
                Ok(Self::RfSpacingChange(pair))
            }
            _ => Err(QuantityError::Unknown(name.into())),
        }
    }

    pub fn channels(&self) -> &[String] {
        match self {
            Self::RfDipChange(id) => std::slice::from_ref(id),
            Self::RfSpacingChange(pair) => pair,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coordinate {
    Index,
    IfHz,
    RfHz,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub coordinate: Coordinate,
    /// 零起点索引或精确整数 Hz，左闭右开。
    pub range: Range<i64>,
}

impl Window {
    pub fn parse(coordinate: Option<&str>, range: Range<i64>) -> Result<Self, WindowError> {
        let coordinate = match coordinate {
            Some("index") => Coordinate::Index,
            Some("if_hz") => Coordinate::IfHz,
            Some("rf_hz") => Coordinate::RfHz,
            other => return Err(WindowError::Coordinate(other.map(str::to_owned))),
        };
        Ok(Self { coordinate, range })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowOverride {
    pub capture_id: String,
    pub channel_id: String,
    pub window: Window,
}

#[derive(Debug, PartialEq, Eq)]
pub enum QuantityError {
    Unknown(String),
    ChannelCount { expected: usize, actual: usize },
    EmptyChannel,
    SameChannel,
    Duplicate { first: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum WindowError {
    Coordinate(Option<String>),
    EmptyOrReversed,
    NegativeIndex,
    OutsideRequest,
    Duplicate { first: usize },
}
