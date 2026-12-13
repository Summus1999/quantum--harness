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
    pub acquisition: Acquisition,
    pub lo_at: Option<String>,
    pub lo_source_ref: Option<String>,
    pub conditions_source_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Acquisition {
    /// 有采集记录，但采集时间未提供，不能用文件创建时间补齐。
    Missing,
    /// 保留带时区的原文，按实际时刻比较半开区间。
    Recorded([String; 2]),
    /// 由生成器明确声明整批有效，不为仿真虚构实验时钟。
    Simulation,
}

/// 在当前采集的绑定或链路修订下，按通道精确查询得到的历史记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedId {
    pub id: String,
    pub interval: [String; 2],
}

/// 每批独立保留别名的查询范围。换装或换降温周期不改变器件的稳定标识。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureScope {
    pub lab_id: Option<String>,
    pub chip_id: String,
    pub mount_id: Option<String>,
    pub cooldown_id: String,
    pub namespace: String,
    pub clock_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub id: String,
    pub scope: CaptureScope,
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
    /// 该通道在本批次实际接入的本振组。只有组归属也匹配才能使用共用证明。
    pub lo_group: Option<String>,
    pub device_candidates: Vec<String>,
    /// 有历史记录时还要与整批声明交叉核对，禁止用最近的一条补全缺口。
    pub device_history: Vec<TimedId>,
    pub port_history: Vec<TimedId>,
    pub axis: FrequencyAxis,
    pub valid_mask: Vec<bool>,
    pub samples: Samples,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrequencyAxis {
    UnsignedIf(Vec<i64>),
    ConfirmedRf(Vec<i64>),
    /// 上游换算依据未核实，只能查阅原始刻度。
    UnverifiedRf(Vec<i64>),
}

impl FrequencyAxis {
    pub fn raw_hz(&self) -> &[i64] {
        match self {
            Self::UnsignedIf(axis) | Self::ConfirmedRf(axis) | Self::UnverifiedRf(axis) => axis,
        }
    }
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
    /// 已生成的复响应，按 [实部, 虚部] 排列。仿真在存储的二进制刻度上比较。
    Complex64(Vec<[f64; 2]>),
    /// 其他已解码的复响应。每点另附包含表示、解码和预处理误差的分量界。
    BoundedComplex64(Vec<BoundedIq>),
}

/// 闭区间。端点随输入冻结，科学模块在使用前核对有限性和次序。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub lower: f64,
    pub upper: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundedIq {
    pub value: [f64; 2],
    /// 缺失表示没有可靠界，不能解释为零误差。
    pub bounds: Option<[Interval; 2]>,
}
