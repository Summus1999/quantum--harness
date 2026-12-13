//! M08 的只读分析输入。这里只检查一维扫频形状，不裁决谷底、证据或发布资格。

use crate::domain::{Capture, Samples};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct SweepInput {
    pub chip_id: String,
    pub cooldown_id: String,
    pub shared_lo_confirmed: Option<bool>,
    pub lo_constant_within_capture: bool,
    pub sideband: Option<String>,
    pub captures: [Capture; 2],
    pub index_window: Range<usize>,
    pub requested_quantities: Vec<Quantity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Quantity {
    RfDipChange(String),
    RfSpacingChange([String; 2]),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ShapeError {
    NoChannels { capture: usize },
    InconsistentSamples { capture: usize, channel: usize },
}

impl SweepInput {
    /// 返回两批复数点的总数。拒绝空轴或未对齐的数据，不以最短数组截断。
    pub fn point_count(&self) -> Result<usize, ShapeError> {
        let mut total = 0;
        for (capture, batch) in self.captures.iter().enumerate() {
            if batch.channels.is_empty() {
                return Err(ShapeError::NoChannels { capture });
            }
            for (channel, trace) in batch.channels.iter().enumerate() {
                let n = trace.if_hz.len();
                let aligned = match &trace.samples {
                    Samples::Int16 { i, q, .. } => i.len() == n && q.len() == n,
                    Samples::Complex64(points) => points.len() == n,
                };
                if n == 0 || trace.valid_mask.len() != n || !aligned {
                    return Err(ShapeError::InconsistentSamples { capture, channel });
                }
                total += n;
            }
        }
        Ok(total)
    }
}
