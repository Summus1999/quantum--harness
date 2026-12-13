//! M08 的扫频输入与受理边界。不裁决谷底、证据或发布资格。

mod canonical;
mod manifest;
mod method;

pub use crate::domain::spec::Quantity;
pub use manifest::{AnalysisError, AnalysisManifest, Environment};
pub use method::{GRID_MIN_V1, Method};

use crate::domain::spec::AnalysisSpec;
use crate::domain::{Capture, Samples};

/// 受理前可编辑的输入。两批绑定必须与规格顺序一致。
#[derive(Debug, Clone, PartialEq)]
pub struct SweepInput {
    pub spec: AnalysisSpec,
    pub lab_id: Option<String>,
    pub chip_id: String,
    pub mount_id: Option<String>,
    pub cooldown_id: String,
    pub namespace: String,
    pub clock_id: Option<String>,
    pub condition_scope: Option<String>,
    pub shared_lo_group: Option<String>,
    pub shared_lo_confirmed: Option<bool>,
    pub lo_constant_within_capture: Option<bool>,
    pub sideband: Option<String>,
    pub mixing_stages: Option<u32>,
    pub decoder_version: String,
    pub captures: [Capture; 2],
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
