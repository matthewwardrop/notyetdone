use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Weekday};
use serde::{Deserialize, Serialize};
use crate::document::TaskDue;

fn default_interval() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecurrenceFrequency {
    Daily {
        #[serde(default = "default_interval")]
        interval: u32,
    },
    Weekdays, // Mon-Fri
    Weekends, // Sat, Sun
    Weekly {
        #[serde(default = "default_interval")]
        interval: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        days_of_week: Vec<Weekday>,
    },
    Monthly {
        #[serde(default = "default_interval")]
        interval: u32,
    },
    MonthlyDay {
        #[serde(default = "default_interval")]
        interval: u32,
        day: u32,
    },
    MonthlyLastDay {
        #[serde(default = "default_interval")]
        interval: u32,
    },
    MonthlyNthWeekday {
        #[serde(default = "default_interval")]
        interval: u32,
        nth: i8,
        weekday: Weekday,
    },
    Yearly {
        #[serde(default = "default_interval")]
        interval: u32,
    },
    YearlyMonthDay {
        #[serde(default = "default_interval")]
        interval: u32,
        month: u32,
        day: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceRule {
    #[serde(flatten)]
    pub frequency: RecurrenceFrequency,
    /// If true (`every! ...`), advance relative to completion date.
    /// If false (`every ...`), advance strictly from original due date.
    #[serde(default)]
    pub is_relative: bool,
    /// Optional cutoff date (`until YYYY-MM-DD` or `ending YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<NaiveDate>,
}

impl RecurrenceRule {
    pub fn from_json(json_str: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json_str)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Formats the recurrence rule as a human-readable string (also compatible with Todoist).
    pub fn to_display_string(&self) -> String {
        let prefix = if self.is_relative { "every!" } else { "every" };
        let base = match &self.frequency {
            RecurrenceFrequency::Daily { interval } => {
                if *interval == 1 {
                    format!("{prefix} day")
                } else {
                    format!("{prefix} {interval} days")
                }
            }
            RecurrenceFrequency::Weekdays => format!("{prefix} weekday"),
            RecurrenceFrequency::Weekends => format!("{prefix} weekend"),
            RecurrenceFrequency::Weekly {
                interval,
                days_of_week,
            } => {
                let unit = if *interval == 1 {
                    prefix.to_string()
                } else {
                    format!("{prefix} {interval} weeks")
                };
                if days_of_week.is_empty() {
                    if *interval == 1 {
                        format!("{prefix} week")
                    } else {
                        unit
                    }
                } else {
                    let days: Vec<&'static str> = days_of_week
                        .iter()
                        .map(|d| match d {
                            Weekday::Mon => "Mon",
                            Weekday::Tue => "Tue",
                            Weekday::Wed => "Wed",
                            Weekday::Thu => "Thu",
                            Weekday::Fri => "Fri",
                            Weekday::Sat => "Sat",
                            Weekday::Sun => "Sun",
                        })
                        .collect();
                    if *interval == 1 {
                        format!("{prefix} {}", days.join(", "))
                    } else {
                        format!("{prefix} {interval} weeks on {}", days.join(", "))
                    }
                }
            }
            RecurrenceFrequency::Monthly { interval } => {
                if *interval == 1 {
                    format!("{prefix} month")
                } else {
                    format!("{prefix} {interval} months")
                }
            }
            RecurrenceFrequency::MonthlyDay { interval, day } => {
                let suffix = ordinal_suffix(*day);
                if *interval == 1 {
                    format!("{prefix} {day}{suffix}")
                } else {
                    format!("{prefix} {interval} months on the {day}{suffix}")
                }
            }
            RecurrenceFrequency::MonthlyLastDay { interval } => {
                if *interval == 1 {
                    format!("{prefix} last day")
                } else {
                    format!("{prefix} {interval} months on the last day")
                }
            }
            RecurrenceFrequency::MonthlyNthWeekday {
                interval,
                nth,
                weekday,
            } => {
                let nth_str = match nth {
                    1 => "1st",
                    2 => "2nd",
                    3 => "3rd",
                    4 => "4th",
                    _ => "last",
                };
                let wd_str = match weekday {
                    Weekday::Mon => "Monday",
                    Weekday::Tue => "Tuesday",
                    Weekday::Wed => "Wednesday",
                    Weekday::Thu => "Thursday",
                    Weekday::Fri => "Friday",
                    Weekday::Sat => "Saturday",
                    Weekday::Sun => "Sunday",
                };
                if *interval == 1 {
                    format!("{prefix} {nth_str} {wd_str}")
                } else {
                    format!("{prefix} {interval} months on the {nth_str} {wd_str}")
                }
            }
            RecurrenceFrequency::Yearly { interval } => {
                if *interval == 1 {
                    format!("{prefix} year")
                } else {
                    format!("{prefix} {interval} years")
                }
            }
            RecurrenceFrequency::YearlyMonthDay {
                interval,
                month,
                day,
            } => {
                let m_str = match month {
                    1 => "Jan",
                    2 => "Feb",
                    3 => "Mar",
                    4 => "Apr",
                    5 => "May",
                    6 => "Jun",
                    7 => "Jul",
                    8 => "Aug",
                    9 => "Sep",
                    10 => "Oct",
                    11 => "Nov",
                    12 => "Dec",
                    _ => "Jan",
                };
                let suffix = ordinal_suffix(*day);
                if *interval == 1 {
                    format!("{prefix} {day}{suffix} {m_str}")
                } else {
                    format!("{prefix} {interval} years on {day}{suffix} {m_str}")
                }
            }
        };

        if let Some(until) = self.until {
            format!("{base} until {}", until.format("%Y-%m-%d"))
        } else {
            base
        }
    }

    /// Parses natural-language recurrence syntax or iCalendar RRULE format.
    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return None;
        }

        // 1. iCalendar RRULE format: e.g. "RRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE"
        if trimmed.starts_with("RRULE:") || trimmed.starts_with("FREQ=") {
            return parse_rrule(trimmed);
        }

        // 2. Natural language format: e.g. "every day", "every! 2 weeks", "every weekday"
        parse_natural_language(trimmed)
    }

    /// Computes the next occurrence date after `original_date` given `completed_date`.
    pub fn next_date(&self, original_date: NaiveDate, completed_date: NaiveDate) -> NaiveDate {
        if self.is_relative {
            // Relative recurrence: compute next step strictly after `completed_date`
            self.step_forward(completed_date, 1)
        } else {
            // Strict recurrence: compute step-by-step from original_date until > completed_date
            let mut candidate = original_date;
            // Always advance at least one step from original_date
            candidate = self.step_forward(candidate, 1);
            while candidate <= completed_date {
                let next = self.step_forward(candidate, 1);
                if next <= candidate {
                    // Safety check against zero-duration infinite loops
                    break;
                }
                candidate = next;
            }
            candidate
        }
    }

    fn step_forward(&self, from: NaiveDate, count: u32) -> NaiveDate {
        match &self.frequency {
            RecurrenceFrequency::Daily { interval } => {
                let days = (interval * count) as i64;
                from + Duration::days(days)
            }
            RecurrenceFrequency::Weekdays => {
                let mut current = from;
                for _ in 0..count {
                    loop {
                        current += Duration::days(1);
                        let wd = current.weekday();
                        if wd != Weekday::Sat && wd != Weekday::Sun {
                            break;
                        }
                    }
                }
                current
            }
            RecurrenceFrequency::Weekends => {
                let mut current = from;
                for _ in 0..count {
                    loop {
                        current += Duration::days(1);
                        let wd = current.weekday();
                        if wd == Weekday::Sat || wd == Weekday::Sun {
                            break;
                        }
                    }
                }
                current
            }
            RecurrenceFrequency::Weekly {
                interval,
                days_of_week,
            } => {
                if days_of_week.is_empty() {
                    let days = (interval * 7 * count) as i64;
                    from + Duration::days(days)
                } else {
                    let mut current = from;
                    for _ in 0..count {
                        current = next_day_in_week(current, *interval, days_of_week);
                    }
                    current
                }
            }
            RecurrenceFrequency::Monthly { interval } => {
                let total_months = Months::new(interval * count);
                from.checked_add_months(total_months).unwrap_or_else(|| {
                    clamp_to_month_end(from.year(), from.month() + (interval * count), from.day())
                })
            }
            RecurrenceFrequency::MonthlyDay { interval, day } => {
                let mut year = from.year();
                let mut month = from.month() + (interval * count);
                while month > 12 {
                    month -= 12;
                    year += 1;
                }
                clamp_to_month_end(year, month, *day)
            }
            RecurrenceFrequency::MonthlyLastDay { interval } => {
                let mut year = from.year();
                let mut month = from.month() + (interval * count);
                while month > 12 {
                    month -= 12;
                    year += 1;
                }
                last_day_of_month(year, month)
            }
            RecurrenceFrequency::MonthlyNthWeekday { interval, nth, weekday } => {
                let mut year = from.year();
                let mut month = from.month() + (interval * count);
                while month > 12 {
                    month -= 12;
                    year += 1;
                }
                nth_weekday_of_month(year, month, *nth, *weekday)
            }
            RecurrenceFrequency::Yearly { interval } => {
                let target_year = from.year() + (interval * count) as i32;
                clamp_to_month_end(target_year, from.month(), from.day())
            }
            RecurrenceFrequency::YearlyMonthDay { interval, month, day } => {
                let mut candidate = clamp_to_month_end(from.year(), *month, *day);
                if candidate <= from {
                    let target_year = from.year() + (*interval) as i32;
                    candidate = clamp_to_month_end(target_year, *month, *day);
                }
                for _ in 1..count {
                    let target_year = candidate.year() + (*interval) as i32;
                    candidate = clamp_to_month_end(target_year, *month, *day);
                }
                candidate
            }
        }
    }
}

fn clamp_to_month_end(mut year: i32, mut month: u32, mut day: u32) -> NaiveDate {
    while month > 12 {
        month -= 12;
        year += 1;
    }
    while day > 28 && NaiveDate::from_ymd_opt(year, month, day).is_none() {
        day -= 1;
    }
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or_else(|| NaiveDate::from_ymd_opt(year, month, 1).unwrap())
}

fn last_day_of_month(year: i32, month: u32) -> NaiveDate {
    let next_month_start = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };
    next_month_start - Duration::days(1)
}

fn nth_weekday_of_month(year: i32, month: u32, nth: i8, target_wd: Weekday) -> NaiveDate {
    if nth == -1 {
        // Last matching weekday of month
        let mut curr = last_day_of_month(year, month);
        while curr.weekday() != target_wd {
            curr -= Duration::days(1);
        }
        return curr;
    }

    // 1st, 2nd, 3rd, 4th matching weekday
    let mut curr = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    while curr.weekday() != target_wd {
        curr += Duration::days(1);
    }

    let offset = ((nth.max(1) - 1) * 7) as i64;
    let candidate = curr + Duration::days(offset);
    if candidate.month() == month {
        candidate
    } else {
        curr
    }
}

fn next_day_in_week(from: NaiveDate, interval_weeks: u32, target_days: &[Weekday]) -> NaiveDate {
    if target_days.is_empty() {
        return from + Duration::days((interval_weeks * 7) as i64);
    }

    // Check remaining days in current week (after `from`)
    for day_offset in 1..=7 {
        let cand = from + Duration::days(day_offset);
        if target_days.contains(&cand.weekday()) {
            if cand.weekday().number_from_monday() > from.weekday().number_from_monday() {
                return cand;
            } else if interval_weeks <= 1 {
                return cand;
            }
        }
    }

    // Need to jump (interval_weeks - 1) weeks ahead to the first matching target day
    let start_of_next_week = from + Duration::days((8 - from.weekday().number_from_monday()) as i64);
    let target_week_start = if interval_weeks > 1 {
        start_of_next_week + Duration::days(((interval_weeks - 1) * 7) as i64)
    } else {
        start_of_next_week
    };

    for day_offset in 0..7 {
        let cand = target_week_start + Duration::days(day_offset);
        if target_days.contains(&cand.weekday()) {
            return cand;
        }
    }

    from + Duration::days((interval_weeks * 7) as i64)
}

fn parse_natural_language(input: &str) -> Option<RecurrenceRule> {
    let mut lower = input.to_lowercase();
    let mut until = None;

    // Check for "until <date>" or "ending <date>"
    if let Some(pos) = lower.find(" until ").or_else(|| lower.find(" ending ")) {
        let until_str = &lower[pos + 7..].trim();
        if let Some(d) = parse_date_string(until_str) {
            until = Some(d);
        }
        lower = lower[..pos].trim().to_string();
    }

    let parts: Vec<&str> = lower.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }

    if parts[0] == "daily" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Daily { interval: 1 },
            is_relative: false,
            until,
        });
    }
    if parts[0] == "weekly" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Weekly {
                interval: 1,
                days_of_week: vec![],
            },
            is_relative: false,
            until,
        });
    }
    if parts[0] == "monthly" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Monthly { interval: 1 },
            is_relative: false,
            until,
        });
    }
    if parts[0] == "yearly" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Yearly { interval: 1 },
            is_relative: false,
            until,
        });
    }

    if !parts[0].starts_with("every") {
        return None;
    }

    let is_relative = parts[0].ends_with('!') || lower.contains("every!");
    let rest_parts = &parts[1..];
    if rest_parts.is_empty() {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Daily { interval: 1 },
            is_relative,
            until,
        });
    }

    let joined_rest = rest_parts.join(" ");

    if joined_rest == "day" || joined_rest == "days" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Daily { interval: 1 },
            is_relative,
            until,
        });
    }
    if joined_rest == "weekday" || joined_rest == "weekdays" || joined_rest == "workday" || joined_rest == "workdays" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Weekdays,
            is_relative,
            until,
        });
    }
    if joined_rest == "weekend" || joined_rest == "weekends" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Weekends,
            is_relative,
            until,
        });
    }
    if joined_rest == "week" || joined_rest == "weeks" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Weekly {
                interval: 1,
                days_of_week: vec![],
            },
            is_relative,
            until,
        });
    }
    if joined_rest == "month" || joined_rest == "months" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Monthly { interval: 1 },
            is_relative,
            until,
        });
    }
    if joined_rest == "last day" || joined_rest == "last day of the month" || joined_rest == "month on the last day" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::MonthlyLastDay { interval: 1 },
            is_relative,
            until,
        });
    }
    if joined_rest == "year" || joined_rest == "years" {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Yearly { interval: 1 },
            is_relative,
            until,
        });
    }
    if rest_parts.len() > 1 && (rest_parts[0] == "year" || rest_parts[0] == "years") {
        let remaining = rest_parts[1..].join(" ");
        if let Some((month, day)) = parse_yearly_month_day(&remaining) {
            return Some(RecurrenceRule {
                frequency: RecurrenceFrequency::YearlyMonthDay {
                    interval: 1,
                    month,
                    day,
                },
                is_relative,
                until,
            });
        }
    }

    // Numbered patterns: "every 2 days", "every! 3 weeks", "every 6 months"
    if let Ok(num) = rest_parts[0].parse::<u32>() {
        let unit = rest_parts.get(1).copied().unwrap_or("");
        if unit.starts_with("day") {
            return Some(RecurrenceRule {
                frequency: RecurrenceFrequency::Daily { interval: num },
                is_relative,
                until,
            });
        }
        if unit.starts_with("week") {
            let remaining = if rest_parts.len() > 2 {
                rest_parts[2..].join(" ")
            } else {
                String::new()
            };
            let days = parse_days_of_week(&remaining);
            return Some(RecurrenceRule {
                frequency: RecurrenceFrequency::Weekly {
                    interval: num,
                    days_of_week: days,
                },
                is_relative,
                until,
            });
        }
        if unit.starts_with("month") {
            let remaining = if rest_parts.len() > 2 {
                rest_parts[2..].join(" ")
            } else {
                String::new()
            };
            if let Some((nth, wd)) = parse_ordinal_weekday(&remaining) {
                return Some(RecurrenceRule {
                    frequency: RecurrenceFrequency::MonthlyNthWeekday { interval: num, nth, weekday: wd },
                    is_relative,
                    until,
                });
            }
            if remaining.contains("last day") {
                return Some(RecurrenceRule {
                    frequency: RecurrenceFrequency::MonthlyLastDay { interval: num },
                    is_relative,
                    until,
                });
            }
            if let Some(day_num) = parse_day_of_month(&remaining) {
                return Some(RecurrenceRule {
                    frequency: RecurrenceFrequency::MonthlyDay { interval: num, day: day_num },
                    is_relative,
                    until,
                });
            }
            return Some(RecurrenceRule {
                frequency: RecurrenceFrequency::Monthly { interval: num },
                is_relative,
                until,
            });
        }
        if unit.starts_with("year") {
            let remaining = if rest_parts.len() > 2 {
                rest_parts[2..].join(" ")
            } else {
                String::new()
            };
            if let Some((month, day)) = parse_yearly_month_day(&remaining) {
                return Some(RecurrenceRule {
                    frequency: RecurrenceFrequency::YearlyMonthDay {
                        interval: num,
                        month,
                        day,
                    },
                    is_relative,
                    until,
                });
            }
            return Some(RecurrenceRule {
                frequency: RecurrenceFrequency::Yearly { interval: num },
                is_relative,
                until,
            });
        }
    }

    // Ordinal weekday in month: "every 1st monday", "every last friday"
    if let Some((nth, wd)) = parse_ordinal_weekday(&joined_rest) {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::MonthlyNthWeekday { interval: 1, nth, weekday: wd },
            is_relative,
            until,
        });
    }

    // Yearly month + day patterns: "every April 1", "every 1st Apr", "every 1 Apr"
    if let Some((month, day)) = parse_yearly_month_day(&joined_rest) {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::YearlyMonthDay {
                interval: 1,
                month,
                day,
            },
            is_relative,
            until,
        });
    }

    // Day of month: "every 15th", "every month on the 15th"
    if let Some(day_num) = parse_day_of_month(&joined_rest) {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::MonthlyDay { interval: 1, day: day_num },
            is_relative,
            until,
        });
    }

    // Day of week patterns: "every monday", "every mon, wed, fri", "every mon and thu"
    let days = parse_days_of_week(&joined_rest);
    if !days.is_empty() {
        return Some(RecurrenceRule {
            frequency: RecurrenceFrequency::Weekly {
                interval: 1,
                days_of_week: days,
            },
            is_relative,
            until,
        });
    }

    // Default fallback if "every ..." is specified
    Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Daily { interval: 1 },
        is_relative,
        until,
    })
}

fn parse_ordinal_weekday(s: &str) -> Option<(i8, Weekday)> {
    let mut parts: Vec<&str> = s.split_whitespace().collect();
    while !parts.is_empty() && (parts[0] == "on" || parts[0] == "the") {
        parts.remove(0);
    }
    if parts.len() < 2 {
        return None;
    }

    let nth = match parts[0] {
        "1st" | "first" => 1,
        "2nd" | "second" => 2,
        "3rd" | "third" => 3,
        "4th" | "fourth" => 4,
        "last" => -1,
        _ => return None,
    };

    let wd = parse_single_weekday(parts[1])?;
    Some((nth, wd))
}

fn parse_month_name(token: &str) -> Option<u32> {
    let cleaned = token.trim_matches(|c: char| !c.is_ascii_alphabetic());
    match cleaned {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

fn parse_day_number(token: &str) -> Option<u32> {
    let trimmed = token.trim();
    let num_str: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
    if num_str.is_empty() {
        return None;
    }
    let rest = &trimmed[num_str.len()..];
    if !rest.is_empty() && !matches!(rest, "st" | "nd" | "rd" | "th" | ",") {
        return None;
    }
    let n = num_str.parse::<u32>().ok()?;
    if (1..=31).contains(&n) {
        Some(n)
    } else {
        None
    }
}

fn parse_yearly_month_day(s: &str) -> Option<(u32, u32)> {
    let parts: Vec<&str> = s
        .split_whitespace()
        .filter(|t| !matches!(*t, "on" | "the" | "of"))
        .collect();
    if parts.len() != 2 {
        return None;
    }
    if let (Some(month), Some(day)) = (parse_month_name(parts[0]), parse_day_number(parts[1])) {
        return Some((month, day));
    }
    if let (Some(day), Some(month)) = (parse_day_number(parts[0]), parse_month_name(parts[1])) {
        return Some((month, day));
    }
    None
}

fn parse_day_of_month(s: &str) -> Option<u32> {
    let mut parts: Vec<&str> = s.split_whitespace().collect();
    while !parts.is_empty() && (parts[0] == "month" || parts[0] == "on" || parts[0] == "the") {
        parts.remove(0);
    }
    if parts.is_empty() {
        return None;
    }

    let num_str: String = parts[0]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();

    if let Ok(n) = num_str.parse::<u32>() {
        if (1..=31).contains(&n) {
            return Some(n);
        }
    }
    None
}

fn parse_days_of_week(s: &str) -> Vec<Weekday> {
    let cleaned = s.replace(',', " ").replace(" and ", " ");
    let mut out = Vec::new();
    for token in cleaned.split_whitespace() {
        if let Some(wd) = parse_single_weekday(token) {
            if !out.contains(&wd) {
                out.push(wd);
            }
        }
    }
    out
}

fn parse_single_weekday(token: &str) -> Option<Weekday> {
    match token.trim() {
        "mon" | "monday" | "mondays" => Some(Weekday::Mon),
        "tue" | "tues" | "tuesday" | "tuesdays" => Some(Weekday::Tue),
        "wed" | "wednesday" | "wednesdays" => Some(Weekday::Wed),
        "thu" | "thur" | "thurs" | "thursday" | "thursdays" => Some(Weekday::Thu),
        "fri" | "friday" | "fridays" => Some(Weekday::Fri),
        "sat" | "saturday" | "saturdays" => Some(Weekday::Sat),
        "sun" | "sunday" | "sundays" => Some(Weekday::Sun),
        _ => None,
    }
}

fn parse_rrule(s: &str) -> Option<RecurrenceRule> {
    let clean = s.trim_start_matches("RRULE:");
    let mut freq = "DAILY";
    let mut interval: u32 = 1;
    let mut by_days = Vec::new();
    let mut until = None;

    for part in clean.split(';') {
        let mut kv = part.split('=');
        let key = kv.next()?.trim().to_uppercase();
        let val = kv.next()?.trim().to_uppercase();
        match key.as_str() {
            "FREQ" => freq = if val == "WEEKLY" {
                "WEEKLY"
            } else if val == "MONTHLY" {
                "MONTHLY"
            } else if val == "YEARLY" {
                "YEARLY"
            } else {
                "DAILY"
            },
            "INTERVAL" => {
                if let Ok(n) = val.parse::<u32>() {
                    interval = n.max(1);
                }
            }
            "UNTIL" => {
                until = parse_date_string(&val);
            }
            "BYDAY" => {
                for code in val.split(',') {
                    match code.trim() {
                        "MO" => by_days.push(Weekday::Mon),
                        "TU" => by_days.push(Weekday::Tue),
                        "WE" => by_days.push(Weekday::Wed),
                        "TH" => by_days.push(Weekday::Thu),
                        "FR" => by_days.push(Weekday::Fri),
                        "SA" => by_days.push(Weekday::Sat),
                        "SU" => by_days.push(Weekday::Sun),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    let frequency = match freq {
        "WEEKLY" => RecurrenceFrequency::Weekly {
            interval,
            days_of_week: by_days,
        },
        "MONTHLY" => RecurrenceFrequency::Monthly { interval },
        "YEARLY" => RecurrenceFrequency::Yearly { interval },
        _ => RecurrenceFrequency::Daily { interval },
    };

    Some(RecurrenceRule {
        frequency,
        is_relative: false,
        until,
    })
}

/// Parses an RFC-3339 timestamp or `YYYY-MM-DD` string into a `NaiveDate`.
pub fn parse_date_string(date_str: &str) -> Option<NaiveDate> {
    let trimmed = date_str.trim();
    if trimmed.len() >= 10 {
        if let Ok(d) = NaiveDate::parse_from_str(&trimmed[..10], "%Y-%m-%d") {
            return Some(d);
        }
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S") {
        return Some(dt.date());
    }
    None
}

fn ordinal_suffix(day: u32) -> &'static str {
    if (11..=13).contains(&(day % 100)) {
        "th"
    } else {
        match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}

/// Calculates the next occurrence `TaskDue` for a recurring task.
/// Returns `None` if the task has no parseable due date or has passed its `until` cutoff date.
pub fn calculate_next_occurrence(
    due: &TaskDue,
    rule: &RecurrenceRule,
    completed_at_iso: &str,
) -> Option<TaskDue> {
    let original_date = parse_date_string(&due.date)?;
    let completed_date = parse_date_string(completed_at_iso).unwrap_or(original_date);

    let next_date = rule.next_date(original_date, completed_date);

    // If there is an until/ending cutoff and next occurrence is past it, recurrence ends!
    if let Some(until) = rule.until {
        if next_date > until {
            return None;
        }
    }

    let next_date_str = next_date.format("%Y-%m-%d").to_string();

    // Preserve exact time of day if datetime was present
    let next_datetime_str = due.datetime.as_ref().map(|dt_str| {
        if dt_str.len() > 10 {
            let time_part = &dt_str[10..];
            format!("{}{}", next_date_str, time_part)
        } else {
            format!("{}T00:00:00Z", next_date_str)
        }
    });

    let next_due_date = if due.date.contains('T') && next_datetime_str.is_some() {
        next_datetime_str.clone().unwrap()
    } else {
        next_date_str
    };

    Some(TaskDue {
        date: next_due_date,
        datetime: next_datetime_str,
        timezone: due.timezone.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_daily_recurrence_strict_and_relative() {
        let orig = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let comp = NaiveDate::from_ymd_opt(2026, 11, 3).unwrap();

        // Strict: steps from Nov 1 -> Nov 2 -> Nov 3 -> Nov 4
        let strict_rule = RecurrenceRule::parse("every day").unwrap();
        assert_eq!(
            strict_rule.next_date(orig, comp),
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap()
        );

        // Relative: steps from Nov 3 (comp) -> Nov 4
        let rel_rule = RecurrenceRule::parse("every! day").unwrap();
        assert_eq!(
            rel_rule.next_date(orig, comp),
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap()
        );

        // Multi-day strict: due Nov 1, every 3 days. Completed Nov 3.
        // Nov 1 + 3 days = Nov 4 (> Nov 3).
        let rule_3d = RecurrenceRule::parse("every 3 days").unwrap();
        assert_eq!(
            rule_3d.next_date(orig, comp),
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap()
        );

        // Multi-day relative: completed Nov 3. Nov 3 + 3 days = Nov 6.
        let rel_3d = RecurrenceRule::parse("every! 3 days").unwrap();
        assert_eq!(
            rel_3d.next_date(orig, comp),
            NaiveDate::from_ymd_opt(2026, 11, 6).unwrap()
        );
    }

    #[test]
    fn test_weekday_and_weekend_recurrence() {
        // Friday Nov 6, 2026
        let friday = NaiveDate::from_ymd_opt(2026, 11, 6).unwrap();
        let rule = RecurrenceRule::parse("every weekday").unwrap();
        // Next weekday after Friday is Monday Nov 9, 2026
        assert_eq!(
            rule.next_date(friday, friday),
            NaiveDate::from_ymd_opt(2026, 11, 9).unwrap()
        );

        // Weekend: after Friday is Saturday Nov 7
        let weekend_rule = RecurrenceRule::parse("every weekend").unwrap();
        assert_eq!(
            weekend_rule.next_date(friday, friday),
            NaiveDate::from_ymd_opt(2026, 11, 7).unwrap()
        );
    }

    #[test]
    fn test_weekly_specific_days() {
        // Monday Nov 2, 2026
        let mon = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        let rule = RecurrenceRule::parse("every mon, wed, fri").unwrap();
        // Next after Mon is Wed Nov 4
        assert_eq!(
            rule.next_date(mon, mon),
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap()
        );
        // Next after Wed is Fri Nov 6
        let wed = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        assert_eq!(
            rule.next_date(wed, wed),
            NaiveDate::from_ymd_opt(2026, 11, 6).unwrap()
        );
    }

    #[test]
    fn test_monthly_and_yearly_recurrence() {
        let jan31 = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let monthly = RecurrenceRule::parse("every month").unwrap();
        // Month end clamped
        assert_eq!(
            monthly.next_date(jan31, jan31),
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
        );

        let yearly = RecurrenceRule::parse("every year").unwrap();
        assert_eq!(
            yearly.next_date(jan31, jan31),
            NaiveDate::from_ymd_opt(2027, 1, 31).unwrap()
        );
    }

    #[test]
    fn test_monthly_specific_day_and_last_day() {
        let nov15 = NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        let rule_15th = RecurrenceRule::parse("every 15th").unwrap();
        assert_eq!(
            rule_15th.next_date(nov15, nov15),
            NaiveDate::from_ymd_opt(2026, 12, 15).unwrap()
        );

        let rule_last = RecurrenceRule::parse("every last day").unwrap();
        let nov30 = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        assert_eq!(
            rule_last.next_date(nov30, nov30),
            NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()
        );

        let rule_2m_15th = RecurrenceRule::parse("every 2 months on the 15th").unwrap();
        assert_eq!(
            rule_2m_15th.next_date(nov15, nov15),
            NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()
        );

        let rule_3m_last = RecurrenceRule::parse("every 3 months on the last day").unwrap();
        assert_eq!(
            rule_3m_last.next_date(nov30, nov30),
            NaiveDate::from_ymd_opt(2027, 2, 28).unwrap()
        );
    }

    #[test]
    fn test_monthly_ordinal_weekdays() {
        // First Monday of month
        let rule_1st_mon = RecurrenceRule::parse("every 1st monday").unwrap();
        let nov2 = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(); // 1st monday of Nov 2026
        // Next should be 1st monday of Dec 2026 -> Dec 7
        assert_eq!(
            rule_1st_mon.next_date(nov2, nov2),
            NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
        );

        // Last Friday of month
        let rule_last_fri = RecurrenceRule::parse("every last friday").unwrap();
        let nov27 = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(); // Last Friday of Nov 2026
        // Next is last Friday of Dec 2026 -> Dec 25
        assert_eq!(
            rule_last_fri.next_date(nov27, nov27),
            NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()
        );
    }

    #[test]
    fn test_until_cutoff_ends_recurrence() {
        let due = TaskDue {
            date: "2026-11-10".into(),
            datetime: None,
            timezone: None,
        };
        let rule = RecurrenceRule::parse("every day until 2026-11-12").unwrap();

        // Completed Nov 10 -> next is Nov 11 (before Nov 12 cutoff)
        let next1 = calculate_next_occurrence(&due, &rule, "2026-11-10").unwrap();
        assert_eq!(next1.date, "2026-11-11");

        // Completed Nov 11 -> next is Nov 12 (at cutoff)
        let mut due2 = due.clone();
        due2.date = "2026-11-11".into();
        let next2 = calculate_next_occurrence(&due2, &rule, "2026-11-11").unwrap();
        assert_eq!(next2.date, "2026-11-12");

        // Completed Nov 12 -> next would be Nov 13, which is > 2026-11-12 -> None!
        let mut due3 = due.clone();
        due3.date = "2026-11-12".into();
        assert!(calculate_next_occurrence(&due3, &rule, "2026-11-12").is_none());
    }

    #[test]
    fn test_calculate_next_occurrence_with_datetime() {
        let due = TaskDue {
            date: "2026-11-10".into(),
            datetime: Some("2026-11-10T14:30:00Z".into()),
            timezone: Some("America/Los_Angeles".into()),
        };
        let rule = RecurrenceRule::parse("every! 2 weeks").unwrap();

        let next = calculate_next_occurrence(&due, &rule, "2026-11-10T15:00:00Z").unwrap();
        assert_eq!(next.date, "2026-11-24");
        assert_eq!(next.datetime, Some("2026-11-24T14:30:00Z".into()));
    }

    #[test]
    fn test_rrule_parsing() {
        let rrule = RecurrenceRule::parse("RRULE:FREQ=WEEKLY;INTERVAL=2").unwrap();
        let orig = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        assert_eq!(
            rrule.next_date(orig, orig),
            NaiveDate::from_ymd_opt(2026, 11, 15).unwrap()
        );
    }

    #[test]
    fn test_yearly_month_day_patterns() {
        let apr1_2027 = NaiveDate::from_ymd_opt(2027, 4, 1).unwrap();
        let dec9_2026 = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();

        for pattern in [
            "every 1st Apr",
            "every 1 Apr",
            "every April 1",
            "every April 1st",
            "every 1st of April",
            "every year on Apr 1",
        ] {
            let rule = RecurrenceRule::parse(pattern).unwrap();
            assert_eq!(
                rule.next_date(apr1_2027, dec9_2026),
                NaiveDate::from_ymd_opt(2028, 4, 1).unwrap(),
                "failed for pattern: {pattern}"
            );
        }

        let two_year = RecurrenceRule::parse("every 2 years on Apr 1").unwrap();
        assert_eq!(
            two_year.next_date(apr1_2027, dec9_2026),
            NaiveDate::from_ymd_opt(2029, 4, 1).unwrap()
        );

        let relative = RecurrenceRule::parse("every! Apr 1").unwrap();
        assert_eq!(
            relative.next_date(apr1_2027, dec9_2026),
            NaiveDate::from_ymd_opt(2027, 4, 1).unwrap()
        );
    }
}
