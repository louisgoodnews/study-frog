use proptest::prelude::*;

use crate::civil::{Date, date_from_days, date_new};

fn d(y: i32, m: u8, day: u8) -> Date {
    date_new(y, m, day).unwrap()
}

#[test]
fn dates_and_times_parse_and_format_strictly() {
    use crate::civil::{format_date, format_minute, parse_date, parse_minute};
    assert_eq!(format_date(d(2026, 3, 9)), "2026-03-09");
    assert_eq!(parse_date("2026-03-09"), Some(d(2026, 3, 9)));
    for bad in [
        "2026-3-9",
        "2026-02-30",
        "26-03-09",
        "2026/03/09",
        "2026-03-09x",
        "",
        "2026-13-01",
        "+026-03-09",
    ] {
        assert_eq!(parse_date(bad), None, "{bad:?}");
    }
    assert_eq!(
        (
            format_minute(0),
            format_minute(9 * 60 + 5),
            format_minute(1439)
        ),
        ("00:00".into(), "09:05".into(), "23:59".into())
    );
    assert_eq!(
        (
            parse_minute("9:05"),
            parse_minute(" 23:59 "),
            parse_minute("24:00"),
            parse_minute("12:60"),
            parse_minute("noon")
        ),
        (Some(545), Some(1439), None, None, None)
    );
}

proptest! {
    #[test]
    fn date_text_round_trips(n in -300_000_i64..300_000) {
        use crate::civil::{format_date, parse_date};
        let date = date_from_days(n);
        prop_assume!((0..=9999).contains(&date.year));
        prop_assert_eq!(parse_date(&format_date(date)), Some(date));
    }
}
