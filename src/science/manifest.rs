use super::{Method, ShapeError, SweepInput, canonical, method};
use crate::domain::spec::{AnalysisSpec, Coordinate, Quantity, QuantityError, Window, WindowError};
use std::collections::{HashMap, HashSet};

/// 由引擎提供的已核实版本，独立于请求和工作身份。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    pub implementation_version: String,
    pub implementation_sha256: [u8; 32],
    pub numeric_environment: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AnalysisError {
    BatchOrder,
    Difference(String),
    EmptyRequests,
    Quantity {
        index: usize,
        reason: QuantityError,
    },
    Unauthorized {
        capture: String,
        channel: String,
    },
    DuplicateChannel {
        capture: String,
        channel: String,
    },
    Window {
        override_index: Option<usize>,
        reason: WindowError,
    },
    IndexOutOfBounds {
        capture: String,
        channel: String,
        end: i64,
        length: usize,
    },
    UnknownMethod(String),
    UnknownParameter(String),
    UnknownRule {
        field: &'static str,
        version: String,
    },
    MissingVersion {
        field: &'static str,
        capture: Option<String>,
    },
    Shape(ShapeError),
}

impl std::fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Quantity { index, reason } => {
                write!(f, "requested_quantities[{index}] {reason:?}")
            }
            Self::Window {
                override_index: Some(i),
                reason,
            } => write!(f, "window_overrides[{i}] {reason:?}"),
            Self::Window {
                override_index: None,
                reason,
            } => write!(f, "window {reason:?}"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl std::error::Error for AnalysisError {}

/// 受理后持有输入的所有权，只向下游提供共享引用。
///
/// ```compile_fail
/// use quantum_engine::science::AnalysisManifest;
/// fn rewrite(manifest: &mut AnalysisManifest) {
///     manifest.input().spec.requested_quantities.clear();
/// }
/// ```
/// ```compile_fail
/// use quantum_engine::science::AnalysisManifest;
/// fn replace(manifest: &mut AnalysisManifest) {
///     manifest.input().captures[0].channels[0].valid_mask[0] = false;
/// }
/// ```
#[derive(Debug)]
pub struct AnalysisManifest {
    input: SweepInput,
    method: &'static Method,
    environment: Environment,
    spec_digest: [u8; 32],
    bytes: Vec<u8>,
    digest: [u8; 32],
}

impl AnalysisManifest {
    /// 允许范围由调用层独立提供，按 (capture_id, channel_id) 核对。
    /// 缺失的观测、LO 或器件候选不能用来推断授权，也不删除请求。
    pub fn freeze(
        input: SweepInput,
        authorized: &[(&str, &str)],
        environment: Environment,
    ) -> Result<Self, AnalysisError> {
        let method = input.validate_spec(authorized)?;
        validate_versions(&input, &environment)?;
        let spec = canonical::spec(&input.spec);
        let bytes = canonical::manifest(&spec, &input, &environment);
        Ok(Self {
            input,
            method,
            environment,
            spec_digest: canonical::digest(&spec),
            digest: canonical::digest(&bytes),
            bytes,
        })
    }

    pub fn input(&self) -> &SweepInput {
        &self.input
    }

    pub fn method(&self) -> &'static Method {
        self.method
    }

    pub fn environment(&self) -> &Environment {
        &self.environment
    }

    pub fn spec_digest(&self) -> [u8; 32] {
        self.spec_digest
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }

    /// 只返回请求范围内的声明窗。这里不选择样本，也不替代无法定位的 RF 窗。
    pub fn window_for(&self, capture: &str, channel: &str) -> Option<&Window> {
        let spec = &self.input.spec;
        if !spec.batch_order.iter().any(|id| id == capture)
            || !spec
                .requested_quantities
                .iter()
                .flat_map(Quantity::channels)
                .any(|id| id == channel)
        {
            return None;
        }
        Some(effective_window(spec, capture, channel))
    }
}

impl SweepInput {
    /// 单独校验请求与绑定，尚未计算摘要。冻结时仍对取得所有权的输入复查。
    pub fn validate_spec(
        &self,
        authorized: &[(&str, &str)],
    ) -> Result<&'static Method, AnalysisError> {
        let method = method::resolve(&self.spec)?;
        validate_requests(self, authorized)?;
        self.point_count().map_err(AnalysisError::Shape)?;
        Ok(method)
    }
}

fn validate_versions(input: &SweepInput, environment: &Environment) -> Result<(), AnalysisError> {
    for (name, value) in [
        (
            "implementation_version",
            &environment.implementation_version,
        ),
        ("numeric_environment", &environment.numeric_environment),
        ("decoder_version", &input.decoder_version),
    ] {
        if value.trim().is_empty() {
            return Err(AnalysisError::MissingVersion {
                field: name,
                capture: None,
            });
        }
    }
    for batch in &input.captures {
        let Some(source) = &batch.source else {
            continue;
        };
        for (name, value) in [
            ("dataset_id", &source.dataset_id),
            ("source_ref", &source.source_ref),
            ("config_revision", &source.config_revision),
            ("binding_revision", &source.binding_revision),
            ("path_revision", &source.path_revision),
        ] {
            if value.trim().is_empty() {
                return Err(AnalysisError::MissingVersion {
                    field: name,
                    capture: Some(batch.id.clone()),
                });
            }
        }
    }
    Ok(())
}

fn effective_window<'a>(spec: &'a AnalysisSpec, capture: &str, channel: &str) -> &'a Window {
    spec.window_overrides
        .iter()
        .find(|o| o.capture_id == capture && o.channel_id == channel)
        .map_or(&spec.window, |o| &o.window)
}

fn validate_window(window: &Window, override_index: Option<usize>) -> Result<(), AnalysisError> {
    let reason = if window.range.is_empty() {
        WindowError::EmptyOrReversed
    } else if window.coordinate == Coordinate::Index && window.range.start < 0 {
        WindowError::NegativeIndex
    } else {
        return Ok(());
    };
    Err(AnalysisError::Window {
        override_index,
        reason,
    })
}

fn validate_requests(input: &SweepInput, authorized: &[(&str, &str)]) -> Result<(), AnalysisError> {
    let spec = &input.spec;
    let [a, b] = &spec.batch_order;
    if a == b
        || a.trim().is_empty()
        || b.trim().is_empty()
        || input.captures.each_ref().map(|c| &c.id) != [a, b]
    {
        return Err(AnalysisError::BatchOrder);
    }
    if spec.difference != "B-A" {
        return Err(AnalysisError::Difference(spec.difference.clone()));
    }
    if spec.requested_quantities.is_empty() {
        return Err(AnalysisError::EmptyRequests);
    }

    // 索引仅用于查重与授权，禁止遍历集合生成输出或清单。
    let grants: HashSet<_> = authorized.iter().copied().collect();
    let check_access = |capture: &str, channel: &str| {
        if !channel.trim().is_empty() && grants.contains(&(capture, channel)) {
            Ok(())
        } else {
            Err(AnalysisError::Unauthorized {
                capture: capture.into(),
                channel: channel.into(),
            })
        }
    };
    let mut requested = HashSet::new();
    let mut seen = HashMap::new();
    for (index, item) in spec.requested_quantities.iter().enumerate() {
        let invalid = |reason| AnalysisError::Quantity { index, reason };
        if matches!(item, Quantity::RfSpacingChange([i, j]) if i == j) {
            return Err(invalid(QuantityError::SameChannel));
        }
        if let Some(first) = seen.insert(item, index) {
            return Err(invalid(QuantityError::Duplicate { first }));
        }
        for channel in item.channels() {
            if channel.trim().is_empty() {
                return Err(invalid(QuantityError::EmptyChannel));
            }
            for capture in &spec.batch_order {
                check_access(capture, channel)?;
            }
            requested.insert(channel);
        }
    }

    validate_windows(spec, &requested)?;
    for capture in &input.captures {
        let mut channels = HashSet::new();
        for trace in &capture.channels {
            check_access(&capture.id, &trace.id)?;
            if !channels.insert(&trace.id) {
                return Err(AnalysisError::DuplicateChannel {
                    capture: capture.id.clone(),
                    channel: trace.id.clone(),
                });
            }
            if requested.contains(&trace.id) {
                let window = effective_window(spec, &capture.id, &trace.id);
                let end = window.range.end;
                let length = trace.axis.raw_hz().len();
                if window.coordinate == Coordinate::Index && end as u64 > length as u64 {
                    return Err(AnalysisError::IndexOutOfBounds {
                        capture: capture.id.clone(),
                        channel: trace.id.clone(),
                        end,
                        length,
                    });
                }
            }
        }
    }
    Ok(())
}

fn validate_windows(
    spec: &AnalysisSpec,
    requested: &HashSet<&String>,
) -> Result<(), AnalysisError> {
    validate_window(&spec.window, None)?;
    let mut targets = HashMap::new();
    for (i, item) in spec.window_overrides.iter().enumerate() {
        let invalid = |reason| AnalysisError::Window {
            override_index: Some(i),
            reason,
        };
        if !spec.batch_order.contains(&item.capture_id) || !requested.contains(&item.channel_id) {
            return Err(invalid(WindowError::OutsideRequest));
        }
        if let Some(first) = targets.insert((&item.capture_id, &item.channel_id), i) {
            return Err(invalid(WindowError::Duplicate { first }));
        }
        validate_window(&item.window, Some(i))?;
    }

    Ok(())
}
