use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    minutes_since_midnight: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        let total = hours * 60 + minutes;
        let wrapped = total.rem_euclid(24 * 60) as i32;
        
        Self { minutes_since_midnight: wrapped }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        let total = self.minutes_since_midnight + minutes;
        let wrapped = total.rem_euclid(24 * 60) as i32;

        Self { minutes_since_midnight: wrapped }
    }

    pub fn hours(&self) -> i32 {
        self.minutes_since_midnight / 60
    }

    pub fn minutes(&self) -> i32 {
        self.minutes_since_midnight % 60
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hours(), self.minutes())
    }
}