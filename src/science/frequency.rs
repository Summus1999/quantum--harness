//! M08.2 的十进制坐标入口。先检查精度，再在整数域内换算。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrequencyError {
    UnknownUnit,
    InvalidDecimal,
    SubHertz,
    Overflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frequency<'a> {
    pub original: &'a str,
    pub unit: &'a str,
    pub hz: i64,
}

impl<'a> Frequency<'a> {
    /// 只接受十进制原文。允许超过 Hz 精度的尾随零，不作浮点舍入。
    pub fn parse(original: &'a str, unit: &'a str) -> Result<Self, FrequencyError> {
        let places = match unit {
            "Hz" => 0,
            "kHz" => 3,
            "MHz" => 6,
            "GHz" => 9,
            _ => return Err(FrequencyError::UnknownUnit),
        };
        let unsigned = original.strip_prefix(['+', '-']).unwrap_or(original);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        if whole.is_empty()
            || unsigned.ends_with('.')
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(FrequencyError::InvalidDecimal);
        }
        let fraction = fraction.trim_end_matches('0');
        if fraction.len() > places {
            return Err(FrequencyError::SubHertz);
        }
        let sign = if original.starts_with('-') { -1 } else { 1 };
        let mut hz = 0_i64;
        for digit in whole
            .bytes()
            .chain(fraction.bytes())
            .chain(std::iter::repeat_n(b'0', places - fraction.len()))
        {
            hz = hz
                .checked_mul(10)
                .and_then(|v| v.checked_add(sign * i64::from(digit - b'0')))
                .ok_or(FrequencyError::Overflow)?;
        }
        Ok(Self { original, unit, hz })
    }
}
