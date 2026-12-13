//! 扫频观测。保留原始顺序与整数码值，不从采样点推断器件身份。

pub mod spec;

/// 样例内联采集的来源。只保留已经给出的事实，不在这里解析时刻或推断绑定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureSource {
    pub dataset_id: String,
    pub source_ref: String,
    pub config_revision: String,
    pub binding_revision: String,
    pub path_revision: String,
    pub interval_utc: [String; 2],
    pub lo_at: Option<String>,
    pub lo_source_ref: Option<String>,
    pub conditions_source_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub id: String,
    pub source: Option<CaptureSource>,
    pub lo_readback_hz: Option<i64>,
    pub conditions: Option<Conditions>,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conditions {
    pub readout_power_dbm: Option<i32>,
    pub reference_plane: Option<String>,
    pub bias_mv: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub id: String,
    pub port: Option<String>,
    pub device_candidates: Vec<String>,
    pub if_hz: Vec<i64>,
    pub valid_mask: Vec<bool>,
    pub samples: Samples,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Samples {
    /// 缩放比例保留十进制原文，不在读取时改变整数 I/Q 的比较次序。
    Int16 {
        i: Vec<i16>,
        q: Vec<i16>,
        scale_i: String,
        scale_q: String,
    },
    /// 已生成的复响应，按 [实部, 虚部] 排列。
    Complex64(Vec<[f64; 2]>),
}
