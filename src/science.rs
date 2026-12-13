//! M08 的扫频输入、采集参照及采样特征。不裁决科学结论或发布资格。

mod binding;
mod canonical;
mod frequency;
pub mod grid_min;
mod manifest;
mod method;
mod references;

pub use crate::domain::spec::Quantity;
pub use binding::{Binding, BindingIssue};
pub use frequency::{Frequency, FrequencyError};
pub use manifest::{AnalysisError, AnalysisManifest, Environment};
pub use method::{GRID_MIN_V1, Method};
pub use references::{
    ChannelReference, FrequencyBasis, Mapping, ReferenceError, References, RequestReference,
};

use crate::domain::spec::AnalysisSpec;
use crate::domain::{Capture, Samples};

/// 受理前可编辑的输入。两批绑定必须与规格顺序一致。
#[derive(Debug, Clone, PartialEq)]
pub struct SweepInput {
    pub spec: AnalysisSpec,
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
    /// 只在导入阶段按请求标识重排整批事实。冻结时仍严格检查已绑定的次序。
    pub fn order_imports(&mut self) -> Result<(), AnalysisError> {
        let [a, b] = &self.spec.batch_order;
        let [first, second] = self.captures.each_ref().map(|c| &c.id);
        if a == b || a.trim().is_empty() || b.trim().is_empty() {
            return Err(AnalysisError::BatchOrder);
        }
        if first == b && second == a {
            self.captures.swap(0, 1);
        } else if first != a || second != b {
            return Err(AnalysisError::BatchOrder);
        }
        Ok(())
    }

    /// 返回两批复数点的总数。拒绝空轴或未对齐的数据，不以最短数组截断。
    pub fn point_count(&self) -> Result<usize, ShapeError> {
        let mut total = 0;
        for (capture, batch) in self.captures.iter().enumerate() {
            if batch.channels.is_empty() {
                return Err(ShapeError::NoChannels { capture });
            }
            for (channel, trace) in batch.channels.iter().enumerate() {
                let n = trace.axis.raw_hz().len();
                let aligned = match &trace.samples {
                    Samples::Int16 { i, q, .. } => i.len() == n && q.len() == n,
                    Samples::Complex64(points) => points.len() == n,
                    Samples::BoundedComplex64(points) => points.len() == n,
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
