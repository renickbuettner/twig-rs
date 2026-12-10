use std::borrow::Cow;

use super::{Decimal, Options, Rounding};
use crate::locale::Locale;

pub(in crate::number) struct Fixed<'a> {
    pub(in crate::number) digits: Cow<'a, str>,
    zero_whole: bool,
    whole_start: usize,
    whole_len: usize,
    whole_padding: usize,
    fraction_leading_zeros: usize,
    fraction_len: usize,
}

pub(in crate::number) fn fixed<'a>(decimal: &'a Decimal, options: &Options) -> Fixed<'a> {
    fixed_at(decimal, decimal.position, decimal.negative, options)
}

pub(in crate::number) fn fixed_at<'a>(
    decimal: &'a Decimal,
    position: i32,
    negative: bool,
    options: &Options,
) -> Fixed<'a> {
    let power = position
        .saturating_add(options.max_fraction as i32)
        .saturating_sub(decimal.digits.len() as i32);
    let digits = if power >= 0 {
        if power == 0 {
            Cow::Borrowed(decimal.digits.as_str())
        } else {
            let zeros = power as usize;
            let mut scaled = String::with_capacity(decimal.digits.len().saturating_add(zeros));
            scaled.push_str(&decimal.digits);
            scaled.extend(std::iter::repeat_n('0', zeros));
            Cow::Owned(scaled)
        }
    } else {
        let cut = power.unsigned_abs() as usize;
        let kept = decimal.digits.len().saturating_sub(cut);
        let source = decimal.digits.as_bytes();
        let (first, rest_nonzero) = if cut > source.len() {
            (b'0', source.iter().any(|digit| *digit != b'0'))
        } else {
            let discarded = source.len() - cut;
            (
                source[discarded],
                source[discarded + 1..].iter().any(|digit| *digit != b'0'),
            )
        };
        let base = if kept == 0 {
            "0"
        } else {
            &decimal.digits[..kept]
        };
        let last = base.as_bytes().last().copied().unwrap_or(b'0');
        if should_round(options.rounding, negative, first, rest_nonzero, last) {
            Cow::Owned(increment(base))
        } else if kept == 0 {
            Cow::Borrowed("0")
        } else {
            Cow::Borrowed(&decimal.digits[..kept])
        }
    };

    let max_fraction = options.max_fraction;
    let zero_whole = max_fraction != 0 && digits.len() <= max_fraction;
    let raw_whole_len = if zero_whole {
        1
    } else {
        digits.len() - max_fraction
    };
    let whole_len = if options.max_integer == 0 {
        raw_whole_len
    } else {
        raw_whole_len.min(options.max_integer)
    };
    let whole_start = raw_whole_len - whole_len;
    let whole_padding = options.min_integer.saturating_sub(whole_len);
    let fraction_leading_zeros = if zero_whole {
        max_fraction - digits.len()
    } else {
        0
    };
    let mut fraction_len = max_fraction;
    while fraction_len > options.min_fraction
        && fraction_digit(
            &digits,
            max_fraction,
            fraction_leading_zeros,
            fraction_len - 1,
        ) == b'0'
    {
        fraction_len -= 1;
    }

    Fixed {
        digits,
        zero_whole,
        whole_start,
        whole_len,
        whole_padding,
        fraction_leading_zeros,
        fraction_len,
    }
}

fn fraction_digit(digits: &str, max_fraction: usize, leading_zeros: usize, index: usize) -> u8 {
    if index < leading_zeros {
        b'0'
    } else {
        let digit_index = if digits.len() <= max_fraction {
            index - leading_zeros
        } else {
            digits.len() - max_fraction + index
        };
        digits.as_bytes()[digit_index]
    }
}

fn should_round(mode: Rounding, negative: bool, first: u8, rest: bool, last: u8) -> bool {
    let any = first != b'0' || rest;
    match mode {
        Rounding::Ceiling => !negative && any,
        Rounding::Floor => negative && any,
        Rounding::Down => false,
        Rounding::Up => any,
        Rounding::HalfEven => first > b'5' || first == b'5' && (rest || (last - b'0') % 2 == 1),
        Rounding::HalfDown => first > b'5' || first == b'5' && rest,
        Rounding::HalfUp => first >= b'5',
    }
}

fn increment(digits: &str) -> String {
    let bytes = digits.as_bytes();
    let mut unchanged = bytes.len();
    while unchanged > 0 && bytes[unchanged - 1] == b'9' {
        unchanged -= 1;
    }
    let mut rounded = String::with_capacity(digits.len() + usize::from(unchanged == 0));
    if unchanged == 0 {
        rounded.push('1');
        rounded.extend(std::iter::repeat_n('0', digits.len()));
    } else {
        rounded.push_str(&digits[..unchanged - 1]);
        rounded.push(char::from(bytes[unchanged - 1] + 1));
        rounded.extend(std::iter::repeat_n('0', digits.len() - unchanged));
    }
    rounded
}

pub(in crate::number) fn write_fixed(
    out: &mut String,
    fixed: &Fixed<'_>,
    locale: &Locale,
    options: &Options,
    currency: bool,
    allow_grouping: bool,
) {
    let number = &locale.data().number;
    let (decimal, grouping) = if currency {
        (number.currency_decimal, number.currency_grouping)
    } else {
        (number.decimal, number.grouping)
    };
    let whole_output_len = fixed.whole_padding + fixed.whole_len;
    let grouped = allow_grouping
        && options.grouping
        && whole_output_len >= 3 + usize::from(number.min_grouping_digits);
    for index in 0..whole_output_len {
        if grouped && index != 0 && (whole_output_len - index).is_multiple_of(3) {
            out.push(grouping);
        }
        let digit = if index < fixed.whole_padding || fixed.zero_whole {
            b'0'
        } else {
            fixed.digits.as_bytes()[fixed.whole_start + index - fixed.whole_padding]
        };
        out.push(char::from(digit));
    }
    if fixed.fraction_len != 0 || options.decimal_always {
        out.push(decimal);
        for index in 0..fixed.fraction_len {
            let digit = if index < fixed.fraction_leading_zeros {
                b'0'
            } else {
                let digit_index = if fixed.zero_whole {
                    index - fixed.fraction_leading_zeros
                } else {
                    fixed.digits.len() - options.max_fraction + index
                };
                fixed.digits.as_bytes()[digit_index]
            };
            out.push(char::from(digit));
        }
    }
}

pub(in crate::number) fn write_number(
    out: &mut String,
    value: &Decimal,
    locale: &Locale,
    options: &Options,
    currency: bool,
    write_sign: bool,
) {
    if write_sign && value.negative {
        out.push_str(locale.data().number.minus);
    }
    let fixed = fixed(value, options);
    write_fixed(out, &fixed, locale, options, currency, true);
}
