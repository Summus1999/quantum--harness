//! 扫频观测。保留原始顺序与整数码值，不从采样点推断器件身份。

#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub id: String,
    pub lo_readback_hz: Option<i64>,
    pub conditions: Option<Conditions>,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conditions {
    pub readout_power_dbm: i32,
    pub reference_plane: String,
    pub bias_mv: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub id: String,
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
