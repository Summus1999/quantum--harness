//! M08.1。只查冻结版本中属于该通道的记录，采集和读回使用同一时间基准。

use crate::domain::{Acquisition, Capture, CaptureScope, TimedId};
use std::ops::Range;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingIssue {
    MissingScope,
    MissingSource,
    InvalidTime,
    MissingId,
    IncompleteCoverage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding<'a> {
    Matched(&'a str),
    Unknown(BindingIssue),
    Ambiguous(Vec<&'a str>),
}

pub(super) type Span = Range<OffsetDateTime>;

pub(super) fn timestamp(s: &str) -> Option<OffsetDateTime> {
    // 拒绝无法无损归一的时间，避免解析器截去亚纳秒部分或折叠闰秒。
    if s.get(17..19) == Some("60")
        || s.split_once('.').is_some_and(|(_, f)| {
            f.bytes()
                .take_while(u8::is_ascii_digit)
                .skip(9)
                .any(|b| b != b'0')
        })
    {
        return None;
    }
    OffsetDateTime::parse(s, &Rfc3339).ok()
}

fn span([start, end]: &[String; 2]) -> Option<Span> {
    let range = timestamp(start)?..timestamp(end)?;
    (!range.is_empty()).then_some(range)
}

pub(super) fn populated(s: Option<&str>) -> bool {
    s.is_some_and(|s| !s.trim().is_empty())
}

/// 只有仿真可以在没有实验时钟的情况下声明整批有效。
pub(super) fn acquisition(batch: &Capture) -> Result<Option<Span>, BindingIssue> {
    let source = batch.source.as_ref().ok_or(BindingIssue::MissingSource)?;
    match &source.acquisition {
        Acquisition::Simulation => Ok(None),
        Acquisition::Recorded(interval) if populated(batch.scope.clock_id.as_deref()) => {
            span(interval).map(Some).ok_or(BindingIssue::InvalidTime)
        }
        _ => Err(BindingIssue::InvalidTime),
    }
}

pub(super) fn device_scope(scope: &CaptureScope, simulated: bool) -> bool {
    !scope.chip_id.trim().is_empty()
        && !scope.cooldown_id.trim().is_empty()
        && !scope.namespace.trim().is_empty()
        && (simulated
            || (populated(scope.lab_id.as_deref()) && populated(scope.mount_id.as_deref())))
}

/// 整批声明与历史同时存在时必须相符。仅临时排序相交记录，保留原始证据顺序。
pub(super) fn resolve<'a>(
    during: Option<&Span>,
    declared: &'a [String],
    history: &'a [TimedId],
) -> Binding<'a> {
    let mut ids: Vec<_> = declared.iter().map(String::as_str).collect();
    let mut periods = Vec::new();
    for record in history {
        let (Some(range), Some(capture)) = (span(&record.interval), during) else {
            return Binding::Unknown(BindingIssue::InvalidTime);
        };
        let start = range.start.max(capture.start);
        let end = range.end.min(capture.end);
        if start < end {
            ids.push(&record.id);
            periods.push((start, end));
        }
    }
    if ids.is_empty() || ids.iter().any(|s| s.trim().is_empty()) {
        return Binding::Unknown(BindingIssue::MissingId);
    }
    ids.sort_unstable();
    ids.dedup();
    if ids.len() > 1 || declared.len() > 1 {
        return Binding::Ambiguous(ids);
    }
    if !history.is_empty() {
        let Some(capture) = during else {
            return Binding::Unknown(BindingIssue::InvalidTime);
        };
        periods.sort_unstable();
        let mut covered = capture.start;
        for (start, end) in periods {
            if start < covered {
                return Binding::Ambiguous(ids);
            }
            if start > covered {
                return Binding::Unknown(BindingIssue::IncompleteCoverage);
            }
            covered = end;
        }
        if covered != capture.end {
            return Binding::Unknown(BindingIssue::IncompleteCoverage);
        }
    }
    Binding::Matched(ids[0])
}
