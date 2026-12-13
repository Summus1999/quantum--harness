//! M08.1 / M08.2 的只读解析结果。频率依据与器件归属独立，尚未选点或判定质量。

use super::binding::{self, Binding, BindingIssue, Span, populated};
use super::{AnalysisManifest, Quantity, SweepInput};
use crate::domain::{Acquisition, Capture, Channel, FrequencyAxis, spec::Coordinate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceError {
    MissingChannel,
    PortUnknown(BindingIssue),
    PortConflict,
    UnverifiedAxis,
    NegativeFrequency,
    UnsupportedMixing,
    MissingSideband,
    UnsupportedSideband,
    UnconfirmedStability,
    MissingReadback,
    UnverifiedReadback,
    ReadbackOutsideCapture,
    SharedReferenceUnconfirmed,
    WindowUnresolved,
    Overflow,
    IndexOutOfBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapping {
    DirectRf,
    UpperSideband { lo_hz: i64 },
}

impl Mapping {
    pub fn rf_hz(self, raw_hz: i64) -> Result<i64, ReferenceError> {
        if raw_hz < 0 {
            return Err(ReferenceError::NegativeFrequency);
        }
        match self {
            Self::DirectRf => Ok(raw_hz),
            Self::UpperSideband { lo_hz } if lo_hz >= 0 => {
                lo_hz.checked_add(raw_hz).ok_or(ReferenceError::Overflow)
            }
            _ => Err(ReferenceError::NegativeFrequency),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrequencyBasis {
    Single(Mapping),
    /// 按 [i, j] 的顺序保留两路独立换算路径。
    RfPair([Mapping; 2]),
    /// 仅允许同批内用 IF_i − IF_j 抵消已核实的公共项。
    SharedLo,
}

#[derive(Debug, PartialEq)]
pub struct ChannelReference<'a> {
    pub capture: &'a Capture,
    pub channel: &'a Channel,
    pub device: Binding<'a>,
    pub port: Binding<'a>,
    pub mapping: Result<Mapping, ReferenceError>,
}

impl ChannelReference<'_> {
    /// 按原始索引查询通道坐标，不推断该点是否为谷底。
    pub fn rf_at(&self, index: usize) -> Result<i64, ReferenceError> {
        let &hz = self
            .channel
            .axis
            .raw_hz()
            .get(index)
            .ok_or(ReferenceError::IndexOutOfBounds)?;
        self.mapping?.rf_hz(hz)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RequestReference<'a> {
    pub quantity: &'a Quantity,
    pub batches: [Result<FrequencyBasis, ReferenceError>; 2],
    pub same_devices: bool,
}

impl RequestReference<'_> {
    /// 只检查计算前的身份及坐标依据。正式数值还需要实际选点、质量与证据审核。
    pub fn can_compare(&self) -> bool {
        self.same_devices && self.batches.iter().all(Result::is_ok)
    }
}

pub struct References<'a> {
    channels: [Vec<ChannelReference<'a>>; 2],
    /// None 表示缺少降温周期依据，不能解释为同一周期。
    pub cross_cooldown: Option<bool>,
    pub requests: Vec<RequestReference<'a>>,
}

impl<'a> References<'a> {
    pub fn channel(&self, capture: &str, channel: &str) -> Option<&ChannelReference<'a>> {
        self.channels
            .iter()
            .flatten()
            .find(|r| r.capture.id == capture && r.channel.id == channel)
    }
}

impl AnalysisManifest {
    pub fn references(&self) -> References<'_> {
        let input = self.input();
        let channels = input.captures.each_ref().map(|capture| {
            let time = binding::acquisition(capture);
            capture
                .channels
                .iter()
                .map(|c| resolve_channel(input, capture, c, time.as_ref()))
                .collect()
        });
        let [a, b] = input.captures.each_ref().map(|c| &c.scope.cooldown_id);
        let mut result = References {
            cross_cooldown: (!a.trim().is_empty() && !b.trim().is_empty()).then_some(a != b),
            channels,
            requests: Vec::new(),
        };
        for quantity in &input.spec.requested_quantities {
            let batches = input.captures.each_ref().map(|batch| {
                let path = |id: &str| {
                    let r = result
                        .channel(&batch.id, id)
                        .ok_or(ReferenceError::MissingChannel)?;
                    let window = self
                        .window_for(&batch.id, id)
                        .ok_or(ReferenceError::MissingChannel)?;
                    r.for_window(window.coordinate)
                };
                match quantity {
                    Quantity::RfDipChange(id) => path(id).map(FrequencyBasis::Single),
                    Quantity::RfSpacingChange([i, j]) => pair_basis(input, [path(i), path(j)]),
                }
            });
            let same_devices = match quantity {
                Quantity::RfDipChange(id) => result.common_device(id).is_some(),
                Quantity::RfSpacingChange([i, j]) => matches!(
                    (result.common_device(i), result.common_device(j)),
                    (Some(a), Some(b)) if a != b
                ),
            };
            result.requests.push(RequestReference {
                quantity,
                batches,
                same_devices,
            });
        }
        result
    }
}

impl References<'_> {
    fn common_device(&self, channel: &str) -> Option<&str> {
        let [Some(a), Some(b)] = self.channels.each_ref().map(|rows| {
            let r = rows.iter().find(|r| r.channel.id == channel)?;
            let Binding::Matched(id) = r.device else {
                return None;
            };
            let simulated = r.capture.source.as_ref()?.acquisition == Acquisition::Simulation;
            let scope = &r.capture.scope;
            Some((id, simulated, &scope.lab_id, &scope.chip_id))
        }) else {
            return None;
        };
        (a == b).then_some(a.0)
    }
}

impl ChannelReference<'_> {
    fn for_window(&self, coordinate: Coordinate) -> Result<Mapping, ReferenceError> {
        match (&self.channel.axis, coordinate) {
            (FrequencyAxis::ConfirmedRf(_), Coordinate::IfHz) => {
                Err(ReferenceError::WindowUnresolved)
            }
            (FrequencyAxis::UnsignedIf(_), Coordinate::RfHz) if self.mapping.is_err() => {
                Err(ReferenceError::WindowUnresolved)
            }
            _ => self.mapping,
        }
    }
}

fn resolve_channel<'a>(
    input: &SweepInput,
    capture: &'a Capture,
    channel: &'a Channel,
    time: Result<&Option<Span>, &BindingIssue>,
) -> ChannelReference<'a> {
    let (device, port) = match time {
        Err(issue) => (Binding::Unknown(*issue), Binding::Unknown(*issue)),
        Ok(span) => {
            let device = if binding::device_scope(&capture.scope, span.is_none()) {
                binding::resolve(
                    span.as_ref(),
                    &channel.device_candidates,
                    &channel.device_history,
                )
            } else {
                Binding::Unknown(BindingIssue::MissingScope)
            };
            let port = binding::resolve(
                span.as_ref(),
                channel.port.as_slice(),
                &channel.port_history,
            );
            (device, port)
        }
    };
    let mapping = match port {
        Binding::Matched(_) => {
            map_axis(input, capture, channel, time.ok().and_then(Option::as_ref))
        }
        Binding::Unknown(reason) => Err(ReferenceError::PortUnknown(reason)),
        Binding::Ambiguous(_) => Err(ReferenceError::PortConflict),
    };
    ChannelReference {
        capture,
        channel,
        device,
        port,
        mapping,
    }
}

fn map_axis(
    input: &SweepInput,
    batch: &Capture,
    channel: &Channel,
    during: Option<&Span>,
) -> Result<Mapping, ReferenceError> {
    use ReferenceError::*;
    if channel.axis.raw_hz().iter().any(|&v| v < 0) {
        return Err(NegativeFrequency);
    }
    match channel.axis {
        FrequencyAxis::ConfirmedRf(_) => return Ok(Mapping::DirectRf),
        FrequencyAxis::UnverifiedRf(_) => return Err(UnverifiedAxis),
        FrequencyAxis::UnsignedIf(_) => {}
    }
    if input.mixing_stages != Some(1) {
        return Err(UnsupportedMixing);
    }
    match input.sideband.as_deref() {
        None => return Err(MissingSideband),
        Some("upper") => {}
        Some(_) => return Err(UnsupportedSideband),
    }
    if input.lo_constant_within_capture != Some(true) {
        return Err(UnconfirmedStability);
    }
    if input.shared_lo_group != channel.lo_group {
        return Err(SharedReferenceUnconfirmed);
    }
    if let Some(span) = during {
        let source = batch.source.as_ref().ok_or(UnverifiedReadback)?;
        if let Some(at) = &source.lo_at {
            let t = binding::timestamp(at).ok_or(UnverifiedReadback)?;
            if !span.contains(&t) {
                return Err(ReadbackOutsideCapture);
            }
        }
        if batch.lo_readback_hz.is_some()
            && (source.lo_at.is_none() || !populated(source.lo_source_ref.as_deref()))
        {
            return Err(UnverifiedReadback);
        }
    }
    let lo_hz = batch.lo_readback_hz.ok_or(MissingReadback)?;
    let path = Mapping::UpperSideband { lo_hz };
    if let Some(&max) = channel.axis.raw_hz().iter().max() {
        path.rf_hz(max)?;
    }
    Ok(path)
}

fn pair_basis(
    input: &SweepInput,
    paths: [Result<Mapping, ReferenceError>; 2],
) -> Result<FrequencyBasis, ReferenceError> {
    use ReferenceError::*;
    match paths {
        [Ok(a), Ok(b)] => Ok(FrequencyBasis::RfPair([a, b])),
        [Err(MissingReadback), Err(MissingReadback)] => {
            if input.shared_lo_confirmed == Some(true)
                && populated(input.shared_lo_group.as_deref())
            {
                Ok(FrequencyBasis::SharedLo)
            } else {
                Err(SharedReferenceUnconfirmed)
            }
        }
        [Err(MissingReadback), Err(reason)] | [Err(reason), _] | [_, Err(reason)] => Err(reason),
    }
}
