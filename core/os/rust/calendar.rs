//**************************************************************************
//  calendar.rs
//**************************************************************************
//                         This file is part of:
//                             RUSTYDOT ENGINE
//                        https://godotengine.org
//**************************************************************************
// Copyright (c) 2026-present Rustydot Engine contributors
//                                          (see RUSTYDOT_AUTHORS.md)
// Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md).
// Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
// TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//**************************************************************************

// Proleptic Gregorian calendar, including year zero. March starts the
// computational year so the leap day is always the last day of an era.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DateTime {
    year: i64,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: i32,
}

const EPOCH: DateTime = DateTime {
    year: 1970,
    month: 1,
    day: 1,
    hour: 0,
    minute: 0,
    second: 0,
};
const ERA_DAYS: i64 = 146097;
const EPOCH_OFFSET: i64 = 719468;
const DAY: i64 = 86400;

impl DateTime {
    fn days(self) -> i128 {
        let year = i128::from(self.year) - i128::from(self.month <= 2);
        let march_month = (i128::from(self.month) + 9).rem_euclid(12);
        365 * year + year.div_euclid(4) - year.div_euclid(100)
            + year.div_euclid(400)
            + (153 * march_month + 2) / 5
            + i128::from(self.day)
            - 1
            - i128::from(EPOCH_OFFSET)
    }
}

#[no_mangle]
extern "C" fn godot_os_from_unix(seconds: i64) -> DateTime {
    let days = seconds.div_euclid(DAY) + EPOCH_OFFSET;
    let era_day = days.rem_euclid(ERA_DAYS);
    let era_year = (era_day - era_day / 1460 + era_day / 36524 - era_day / 146096) / 365;
    let march_day = era_day - (365 * era_year + era_year / 4 - era_year / 100);
    let march_month = (5 * march_day + 2) / 153;
    let month = (march_month + 2) % 12 + 1;
    let clock = seconds.rem_euclid(DAY) as i32;
    DateTime {
        year: 400 * days.div_euclid(ERA_DAYS) + era_year + i64::from(month <= 2),
        month: month as i32,
        day: (march_day - (153 * march_month + 2) / 5 + 1) as i32,
        hour: clock / 3600,
        minute: (clock / 60) % 60,
        second: clock % 60,
    }
}

#[no_mangle]
extern "C" fn godot_os_weekday(dt: &DateTime) -> i32 {
    let mut date = *dt;
    // The string-to-dictionary API accepts unvalidated fields. Months before
    // January contribute no preceding months, and 13 includes the whole year.
    let overflow_days = if date.month > 12 {
        i128::from(godot_os_month_days(date.year, 12))
    } else {
        0
    };
    date.month = date.month.clamp(1, 12);
    (date.days() + overflow_days + 4).rem_euclid(7) as i32
}

#[no_mangle]
extern "C" fn godot_os_month_days(year: i64, month: i32) -> i32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    }
}

#[no_mangle]
extern "C" fn godot_os_to_unix(dt: &DateTime) -> i64 {
    (dt.days() * i128::from(DAY) + i128::from(dt.hour * 3600 + dt.minute * 60 + dt.second)) as i64
}

// Godot's split_ints skips empty parts and accepts numeric prefixes.
type ToInt = extern "C" fn(*const u32, i32) -> i32;

fn triple(input: &[u32], separator: u8, convert: ToInt) -> Option<[i32; 3]> {
    let mut parts = input
        .split(|&c| c == u32::from(separator))
        .filter(|p| !p.is_empty());
    let mut values = [0; 3];
    for value in &mut values {
        let part = parts.next()?;
        *value = convert(part.as_ptr(), part.len() as i32);
    }
    Some(values)
}

#[no_mangle]
unsafe extern "C" fn godot_os_parse_datetime(
    input: *const u32,
    len: usize,
    convert: ToInt,
    out: &mut DateTime,
) -> i32 {
    let input = std::slice::from_raw_parts(input, len);
    let has = |c: u8| {
        input
            .iter()
            .position(|&x| x == u32::from(c))
            .is_some_and(|i| i > 0)
    };
    let separator = [b'T', b' '].into_iter().find(|&c| has(c));
    let (date, time) = if let Some(sep) = separator {
        let mut parts = input.split(|&c| c == u32::from(sep));
        (parts.next(), parts.next())
    } else if input.iter().skip(1).any(|&c| c == 45) {
        (Some(input), None)
    } else if has(b':') {
        (None, Some(input))
    } else {
        (None, None)
    };
    let mut dt = EPOCH;
    if let Some(date) = date {
        let Some([year, month, day]) = triple(date, b'-', convert) else {
            return 1;
        };
        dt.year = if date.first() == Some(&45) {
            -i64::from(year)
        } else {
            i64::from(year)
        };
        dt.month = month;
        dt.day = day;
    }
    if let Some(time) = time {
        let Some([hour, minute, second]) = triple(time, b':', convert) else {
            return 2;
        };
        dt.hour = hour;
        dt.minute = minute;
        dt.second = second;
    }
    *out = dt;
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gregorian_roundtrip() {
        for seconds in [
            i64::MIN,
            -62167219200,
            -2203977600,
            -86401,
            -1,
            0,
            951782400,
            i64::MAX,
        ] {
            assert_eq!(godot_os_to_unix(&godot_os_from_unix(seconds)), seconds);
        }
        assert_eq!(godot_os_from_unix(0), EPOCH);
        assert_eq!(godot_os_from_unix(-62167219200).year, 0);
        assert_eq!(godot_os_weekday(&EPOCH), 4);
        assert_eq!(godot_os_month_days(1900, 2), 28);
        assert_eq!(godot_os_month_days(2000, 2), 29);
    }
}
