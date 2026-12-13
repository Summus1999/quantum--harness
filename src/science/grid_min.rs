//! M08.4 / NUM-01。只读取已冻结、已定位的索引窗。
//! 保留原始位置和比较证据，器件身份、RF 参照和跨批结论由其他步骤核实。
mod numeric;

use super::{AnalysisManifest, Method};
use crate::domain::{
    Acquisition, Channel, FrequencyAxis, Interval, Samples,
    spec::{Coordinate, Window},
};
use numeric::{Scales, exact};
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    OutsideRequest,
    MissingChannel,
    WindowUnresolved,
    UnverifiedAxis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityCode {
    TooFewPoints,
    InvalidPoint,
    InvalidScale,
    NonFinite,
    MissingBounds,
    InvalidBounds,
    NumericRange,
    NonIncreasingAxis,
    NegativeFrequency,
    TiedMinimum,
    PrecisionUnresolved,
    EdgeMinimum,
}

impl QualityCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TooFewPoints => "too_few_points",
            Self::InvalidPoint => "invalid_point",
            Self::InvalidScale => "invalid_scale",
            Self::NonFinite => "non_finite",
            Self::MissingBounds => "missing_bounds",
            Self::InvalidBounds => "invalid_bounds",
            Self::NumericRange => "numeric_range",
            Self::NonIncreasingAxis => "non_increasing_axis",
            Self::NegativeFrequency => "negative_frequency",
            Self::TiedMinimum => "tied_minimum",
            Self::PrecisionUnresolved => "precision_unresolved",
            Self::EdgeMinimum => "edge_minimum",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: QualityCode,
    /// 全窗问题用 None，竞争点的位置保留在 candidates 中。
    pub index: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Comparison {
    /// 未缩放的 I² + Q²。次小按第 2 个次序统计量计算，并列时等于最小值。
    Integer { minimum: i64, runner_up: i64 },
    /// 物理幅度平方的最小值和次小值各自的保守界。
    Bounded {
        minimum: Interval,
        runner_up: Interval,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
    pub index: usize,
    pub power: Interval,
}

#[derive(Debug, PartialEq)]
pub struct Statistics {
    pub comparison: Comparison,
    pub candidates: Vec<Candidate>,
    /// 精度不足时不把可能竞争的点数记成已证明的并列数。
    pub tie_count: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dip {
    pub index: usize,
    pub coordinate: Coordinate,
    pub hz: i64,
    pub power: Interval,
}

#[derive(Debug)]
pub struct GridMinimum<'a> {
    pub manifest_digest: [u8; 32],
    pub capture_id: &'a str,
    pub dataset_id: Option<&'a str>,
    pub channel_id: &'a str,
    pub window: &'a Window,
    pub method: &'static Method,
    pub valid_count: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub statistics: Option<Statistics>,
    /// 只有唯一内点且全窗质量通过才提供正式采样特征。
    pub dip: Option<Dip>,
}

impl AnalysisManifest {
    /// 只按受理时的有效窗计算。未定位的频率窗不能回退到全轴。
    pub fn grid_min(&self, capture: &str, channel: &str) -> Result<GridMinimum<'_>, GridError> {
        let window = self
            .window_for(capture, channel)
            .ok_or(GridError::OutsideRequest)?;
        if window.coordinate != Coordinate::Index {
            return Err(GridError::WindowUnresolved);
        }
        let batch = self
            .input()
            .captures
            .iter()
            .find(|c| c.id == capture)
            .ok_or(GridError::OutsideRequest)?;
        let trace = batch
            .channels
            .iter()
            .find(|c| c.id == channel)
            .ok_or(GridError::MissingChannel)?;
        let coordinate = match trace.axis {
            FrequencyAxis::UnsignedIf(_) => Coordinate::IfHz,
            FrequencyAxis::ConfirmedRf(_) => Coordinate::RfHz,
            FrequencyAxis::UnverifiedRf(_) => return Err(GridError::UnverifiedAxis),
        };
        // freeze 已验证非空、非负、上界及轴、掩码、样本的长度一致。
        let range = window.range.start as usize..window.range.end as usize;
        let stored_exact = self.input().decoder_version == "complex-f64-v1"
            && batch
                .source
                .as_ref()
                .is_some_and(|s| s.acquisition == Acquisition::Simulation);
        let mut scan = Scan::default();
        let statistics = match scan.measure(trace, range.clone(), stored_exact) {
            Ok(stats) => stats,
            Err(code) => {
                scan.issue(code, None);
                None
            }
        };
        let dip = statistics.as_ref().and_then(|stats| {
            let first = stats.candidates[0];
            if stats.tie_count.is_none() {
                scan.issue(QualityCode::PrecisionUnresolved, None);
            } else if stats.candidates.len() > 1 {
                scan.issue(QualityCode::TiedMinimum, None);
            } else if first.index == range.start || first.index + 1 == range.end {
                scan.issue(QualityCode::EdgeMinimum, Some(first.index));
            } else {
                return Some(Dip {
                    index: first.index,
                    coordinate,
                    hz: trace.axis.raw_hz()[first.index],
                    power: first.power,
                });
            }
            None
        });
        Ok(GridMinimum {
            manifest_digest: self.digest(),
            capture_id: &batch.id,
            dataset_id: batch.source.as_ref().map(|s| s.dataset_id.as_str()),
            channel_id: &trace.id,
            window,
            method: self.method(),
            valid_count: scan.valid_count,
            diagnostics: scan.diagnostics,
            statistics,
            dip,
        })
    }
}

#[derive(Default)]
struct Scan {
    diagnostics: Vec<Diagnostic>,
    valid_count: usize,
}

impl Scan {
    fn issue(&mut self, code: QualityCode, index: Option<usize>) {
        self.diagnostics.push(Diagnostic { code, index });
    }

    fn measure(
        &mut self,
        trace: &Channel,
        range: Range<usize>,
        stored_exact: bool,
    ) -> Result<Option<Statistics>, QualityCode> {
        if range.len() < 3 {
            self.issue(QualityCode::TooFewPoints, None);
        }
        let ranked = match &trace.samples {
            Samples::Int16 {
                i,
                q,
                scale_i,
                scale_q,
            } => match Scales::parse(scale_i, scale_q)? {
                Scales::Common(scale) => {
                    // 两个 -32768 的平方和为 2^31，i32 会溢出。
                    const MAX_SUM: i64 = 2 * (i16::MIN as i64).pow(2);
                    const _: () = assert!(MAX_SUM == 1 << 31);
                    if scale.upper > f64::MAX / MAX_SUM as f64 {
                        return Err(QualityCode::NumericRange);
                    }
                    let ranked = self.rank(trace, range, i64::MAX, |n| {
                        let raw = i64::from(i[n]).pow(2) + i64::from(q[n]).pow(2);
                        Ok((raw, raw))
                    });
                    return ranked.map(|r| r.integer(scale)).transpose();
                }
                Scales::Separate(si, sq) => self.rank(trace, range, f64::INFINITY, |n| {
                    let p = numeric::separate(i[n], q[n], si, sq)?;
                    Ok((p.lower, p.upper))
                }),
            },
            Samples::Complex64(values) => self.rank(trace, range, f64::INFINITY, |n| {
                let value = values[n];
                let p = numeric::power(value, stored_exact.then(|| value.map(exact)))?;
                Ok((p.lower, p.upper))
            }),
            Samples::BoundedComplex64(points) => self.rank(trace, range, f64::INFINITY, |n| {
                let p = numeric::power(points[n].value, points[n].bounds)?;
                Ok((p.lower, p.upper))
            }),
        };
        Ok(ranked.map(|r| r.bounded(&trace.samples)))
    }

    /// 分别维护上下界的前两名。U* 为最小上界，L <= U* 的点都不能排除。
    /// 仅剩一个候选等价于它的上界严格低于所有其他点的下界。
    fn rank<T: Copy + PartialOrd>(
        &mut self,
        trace: &Channel,
        range: Range<usize>,
        sentinel: T,
        mut score: impl FnMut(usize) -> Result<(T, T), QualityCode>,
    ) -> Option<Ranked<T>> {
        let mut result = Ranked {
            lower: [sentinel; 2],
            upper: [sentinel; 2],
            candidates: vec![],
        };
        let axis = trace.axis.raw_hz();
        let start = range.start;
        for index in range {
            let ordered = index == start || axis[index] > axis[index - 1];
            if !ordered {
                self.issue(QualityCode::NonIncreasingAxis, Some(index));
            }
            if axis[index] < 0 {
                self.issue(QualityCode::NegativeFrequency, Some(index));
            }
            if !trace.valid_mask[index] {
                self.issue(QualityCode::InvalidPoint, Some(index));
                continue;
            }
            if !ordered || axis[index] < 0 {
                continue;
            }
            let (low, high) = match score(index) {
                Ok(bounds) => bounds,
                Err(code) => {
                    self.issue(code, Some(index));
                    continue;
                }
            };
            self.valid_count += 1;
            if high < result.lower[0] {
                result.candidates.clear();
            }
            insert(&mut result.lower, low);
            insert(&mut result.upper, high);
            if low <= result.upper[0] {
                result.candidates.push((index, low, high));
            }
        }
        if !self.diagnostics.is_empty() {
            return None;
        }
        result.candidates.retain(|&(_, l, _)| l <= result.upper[0]);
        Some(result)
    }
}

fn insert<T: Copy + PartialOrd>(pair: &mut [T; 2], x: T) {
    if x < pair[0] {
        pair[1] = pair[0];
        pair[0] = x;
    } else if x < pair[1] {
        pair[1] = x;
    }
}

struct Ranked<T> {
    lower: [T; 2],
    upper: [T; 2],
    candidates: Vec<(usize, T, T)>,
}

impl Ranked<i64> {
    fn integer(self, scale: Interval) -> Result<Statistics, QualityCode> {
        let [minimum, runner_up] = self.lower;
        let power = numeric::scaled(minimum, scale)?;
        Ok(Statistics {
            comparison: Comparison::Integer { minimum, runner_up },
            tie_count: Some(self.candidates.len()),
            candidates: self
                .candidates
                .into_iter()
                .map(|(index, _, _)| Candidate { index, power })
                .collect(),
        })
    }
}

impl Ranked<f64> {
    fn bounded(self, samples: &Samples) -> Statistics {
        let interval = |i| Interval {
            lower: self.lower[i],
            upper: self.upper[i],
        };
        let count = self.candidates.len();
        // 点区间的竞争者必定相等。平方本身有舍入时，还可从精确、等模的分量证明。
        let proven = count == 1
            || self.candidates.iter().all(|(_, l, u)| l == u)
            || self
                .candidates
                .iter()
                .all(|&(index, _, _)| numeric::same_power(samples, self.candidates[0].0, index));
        Statistics {
            comparison: Comparison::Bounded {
                minimum: interval(0),
                runner_up: interval(1),
            },
            tie_count: proven.then_some(count),
            candidates: self
                .candidates
                .into_iter()
                .map(|(index, lower, upper)| Candidate {
                    index,
                    power: Interval { lower, upper },
                })
                .collect(),
        }
    }
}
