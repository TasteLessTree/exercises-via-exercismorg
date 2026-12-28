use time::{Duration, PlainDateTime as DateTime };

// Returns a DateTime one billion seconds after start.
pub fn after(start: DateTime) -> DateTime {
    start.saturating_add(Duration::seconds(i64::pow(10, 9)))
}