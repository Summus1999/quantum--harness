//! iq-order-v2 的非负区间运算。只对已证实精确的结果保留退化区间。
use super::QualityCode;
use crate::domain::{Interval, Samples};

type Numeric = Result<Interval, QualityCode>;

pub(super) fn exact(x: f64) -> Interval {
    Interval { lower: x, upper: x }
}

// 已知精确结果位于相邻浮点数之间。按舍入残差符号只扩展必要的一侧。
fn enclose(x: f64, residual: Option<f64>) -> Numeric {
    let lower = if residual.is_some_and(|r| r >= 0.0) {
        x
    } else {
        x.next_down()
    };
    let upper = if residual.is_some_and(|r| r <= 0.0) {
        x
    } else {
        x.next_up()
    };
    if upper.is_finite() && lower >= 0.0 {
        Ok(Interval { lower, upper })
    } else {
        Err(QualityCode::NumericRange)
    }
}

fn product(a: f64, b: f64) -> Numeric {
    if a == 0.0 || b == 0.0 {
        return Ok(exact(0.0));
    }
    let p = a * b;
    if !p.is_normal() {
        return Err(QualityCode::NumericRange);
    }
    // 两个 53 位有效数相乘至多 106 位。极小乘积的残差可能下溢成零，
    // 因而在该区域不依赖 FMA 判定相等，向两侧各扩一格。
    let residual =
        (p >= f64::MIN_POSITIVE / (f64::EPSILON * f64::EPSILON)).then(|| a.mul_add(b, -p));
    enclose(p, residual)
}

fn add(a: f64, b: f64) -> Numeric {
    let sum = a + b;
    if !sum.is_finite() {
        return Err(QualityCode::NumericRange);
    }
    // FastTwoSum，绝对值较大者在前。这里两个操作数均非负。
    let residual = a.min(b) - (sum - a.max(b));
    enclose(sum, Some(residual))
}

fn square(component: Interval) -> Numeric {
    let Interval { lower, upper } = component;
    let high = lower.abs().max(upper.abs());
    let low = if lower <= 0.0 && upper >= 0.0 {
        0.0
    } else {
        lower.abs().min(upper.abs())
    };
    let mut result = product(high, high)?;
    if low != high {
        result.lower = product(low, low)?.lower;
    }
    Ok(result)
}

fn sum(i: Interval, q: Interval) -> Numeric {
    let mut result = add(i.lower, q.lower)?;
    if i.lower != i.upper || q.lower != q.upper {
        result.upper = add(i.upper, q.upper)?.upper;
    }
    Ok(result)
}

pub(super) fn power(value: [f64; 2], bounds: Option<[Interval; 2]>) -> Numeric {
    if !value.iter().all(|v| v.is_finite()) {
        return Err(QualityCode::NonFinite);
    }
    let bounds = bounds.ok_or(QualityCode::MissingBounds)?;
    for (v, b) in value.into_iter().zip(bounds) {
        if !b.lower.is_finite() || !b.upper.is_finite() || !(b.lower..=b.upper).contains(&v) {
            return Err(QualityCode::InvalidBounds);
        }
    }
    sum(square(bounds[0])?, square(bounds[1])?)
}

// 只有已经通过逐点校验的输入可到达这里。不能从两个相同的非退化界推导出并列。
pub(super) fn same_power(samples: &Samples, a: usize, b: usize) -> bool {
    if let Samples::Int16 { i, q, .. } = samples {
        // 非等比时不能交换 I 和 Q。
        return i[a].unsigned_abs() == i[b].unsigned_abs()
            && q[a].unsigned_abs() == q[b].unsigned_abs();
    }
    let components = |n: usize| {
        let value = match samples {
            Samples::Complex64(values) => values[n],
            Samples::BoundedComplex64(points)
                if points[n].bounds == Some(points[n].value.map(exact)) =>
            {
                points[n].value
            }
            _ => return None,
        };
        let [i, q] = value.map(f64::abs);
        Some([i.min(q), i.max(q)])
    };
    matches!((components(a), components(b)),(Some(x), Some(y)) if x == y)
}

// 以十进制原文判定等比，避免把两个舍入到同一 f64 的缩放合并。
#[derive(PartialEq)]
struct Decimal<'a> {
    negative: bool,
    whole: &'a str,
    fraction: &'a str,
}

impl<'a> Decimal<'a> {
    fn parse(text: &'a str) -> Result<Self, QualityCode> {
        let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        if whole.is_empty()
            || unsigned.ends_with('.')
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|c| c.is_ascii_digit())
        {
            return Err(QualityCode::InvalidScale);
        }
        let whole = whole.trim_start_matches('0');
        let fraction = fraction.trim_end_matches('0');
        if whole.is_empty() && fraction.is_empty() {
            return Err(QualityCode::InvalidScale);
        }
        Ok(Self {
            negative: text.starts_with('-'),
            whole,
            fraction,
        })
    }

    fn squared(&self, text: &str) -> Numeric {
        let value = text
            .parse::<f64>()
            .map_err(|_| QualityCode::InvalidScale)?
            .abs();
        if !value.is_normal() {
            return Err(QualityCode::NumericRange);
        }
        // 对可证明精确的二进制有理数保留原值，否则包住十进制到 f64 的舍入。
        let digits = self.fraction.len();
        let binary_exact = digits <= 18 && self.whole.len() <= 16 && {
            let numerator = self
                .whole
                .bytes()
                .chain(self.fraction.bytes())
                .fold(0_u128, |n, b| n * 10 + u128::from(b - b'0'));
            let fives = 5_u128.pow(digits as u32);
            numerator.is_multiple_of(fives) && numerator / fives <= 1 << 53
        };
        square(enclose(value, binary_exact.then_some(0.0))?)
    }
}

pub(super) enum Scales {
    Common(Interval),
    Separate(Interval, Interval),
}

impl Scales {
    pub(super) fn parse(i: &str, q: &str) -> Result<Self, QualityCode> {
        let left = Decimal::parse(i)?;
        let right = Decimal::parse(q)?;
        let scale = left.squared(i)?;
        if left == right {
            Ok(Self::Common(scale))
        } else {
            Ok(Self::Separate(scale, right.squared(q)?))
        }
    }
}

// 码值及原始平方和不超过 2^31，转换到 f64 无损。这里只计算物理量。
pub(super) fn scaled(raw: i64, scale_squared: Interval) -> Numeric {
    Ok(Interval {
        lower: product(raw as f64, scale_squared.lower)?.lower,
        upper: product(raw as f64, scale_squared.upper)?.upper,
    })
}

pub(super) fn separate(i: i16, q: i16, si: Interval, sq: Interval) -> Numeric {
    sum(
        scaled(i64::from(i).pow(2), si)?,
        scaled(i64::from(q).pow(2), sq)?,
    )
}
