use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use thiserror::Error;

use crate::dto::{ProjectView, TaskView};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FilterError {
    #[error("Empty filter expression")]
    Empty,
    #[error("Unexpected end of filter expression")]
    UnexpectedEof,
    #[error("Unexpected token '{0}' at position {1}")]
    UnexpectedToken(String, usize),
    #[error("Unclosed backtick or quote starting at position {0}")]
    UnclosedQuote(usize),
    #[error("Unmatched '(' at position {0}")]
    UnmatchedParen(usize),
    #[error("Expected value after '{0}' at position {1}")]
    MissingValue(String, usize),
    #[error("Invalid date '{0}': {1}")]
    InvalidDate(String, String),
    #[error("Invalid number '{0}' for field '{1}'")]
    InvalidNumber(String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKey {
    Title,
    Description,
    Status,
    Completed,
    Priority,
    Project,
    Projects,
    Label,
    Assignee,
    Creator,
    Assigner,
    CompletedBy,
    Section,
    Parent,
    Due,
    Deadline,
    Start,
    Created,
    Updated,
    CompletedAt,
    Duration,
    Recurring,
    Url,
    Deleted,
}

impl FieldKey {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "title" => Some(Self::Title),
            "description" | "desc" => Some(Self::Description),
            "status" => Some(Self::Status),
            "complete" => Some(Self::Completed),
            "priority" | "p" => Some(Self::Priority),
            "project" => Some(Self::Project),
            "projects" => Some(Self::Projects),
            "label" => Some(Self::Label),
            "assignee" | "assignee_id" => Some(Self::Assignee),
            "creator" | "creator_id" => Some(Self::Creator),
            "assigner" | "assigner_id" => Some(Self::Assigner),
            "completed_by" | "completed_by_id" => Some(Self::CompletedBy),
            "section" | "section_id" => Some(Self::Section),
            "parent" | "parent_task_id" => Some(Self::Parent),
            "due" => Some(Self::Due),
            "deadline" => Some(Self::Deadline),
            "started" => Some(Self::Start),
            "created" => Some(Self::Created),
            "updated" => Some(Self::Updated),
            "completed" => Some(Self::CompletedAt),
            "duration" => Some(Self::Duration),
            "recurring" | "is_recurring" => Some(Self::Recurring),
            "url" => Some(Self::Url),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }

    pub fn is_date_field(self) -> bool {
        matches!(
            self,
            Self::Due
                | Self::Deadline
                | Self::Start
                | Self::Created
                | Self::Updated
                | Self::CompletedAt
        )
    }
}

fn parse_priority_shorthand(s: &str) -> Option<i16> {
    match s.to_ascii_lowercase().as_str() {
        "p1" => Some(1),
        "p2" => Some(2),
        "p3" => Some(3),
        "p4" => Some(4),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateQualifier {
    Before,
    After,
    On,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterExpr {
    Or(Vec<FilterExpr>),
    And(Vec<FilterExpr>),
    Not(Box<FilterExpr>),
    FieldPresent(FieldKey),
    FieldMatch {
        field: FieldKey,
        values: Vec<String>,
    },
    DateCompare {
        field: FieldKey,
        qualifier: DateQualifier,
        date_expr: String,
    },
    Overdue,
    TextQuery(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenCategory {
    Field(FieldKey),
    Text,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LexToken {
    LParen(usize),
    RParen(usize),
    And(usize),
    Or(usize),
    Bang(usize),
    Colon(usize),
    Comma(usize),
    Hash(usize),     // # (label)
    At(usize),       // @ (project)
    DoubleAt(usize), // @@ (project + descendants)
    Quoted {
        text: String,
        is_backtick: bool,
        pos: usize,
    },
    Word {
        text: String,
        pos: usize,
    },
}

impl LexToken {
    fn pos(&self) -> usize {
        match self {
            LexToken::LParen(p)
            | LexToken::RParen(p)
            | LexToken::And(p)
            | LexToken::Or(p)
            | LexToken::Bang(p)
            | LexToken::Colon(p)
            | LexToken::Comma(p)
            | LexToken::Hash(p)
            | LexToken::At(p)
            | LexToken::DoubleAt(p)
            | LexToken::Quoted { pos: p, .. }
            | LexToken::Word { pos: p, .. } => *p,
        }
    }
}

fn tokenize(input: &str) -> Result<Vec<LexToken>, FilterError> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = input[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }

        let pos = i;
        match ch {
            '(' => {
                tokens.push(LexToken::LParen(pos));
                i += 1;
            }
            ')' => {
                tokens.push(LexToken::RParen(pos));
                i += 1;
            }
            '&' => {
                tokens.push(LexToken::And(pos));
                i += 1;
            }
            '|' => {
                tokens.push(LexToken::Or(pos));
                i += 1;
            }
            '!' => {
                tokens.push(LexToken::Bang(pos));
                i += 1;
            }
            ':' => {
                tokens.push(LexToken::Colon(pos));
                i += 1;
            }
            ',' => {
                tokens.push(LexToken::Comma(pos));
                i += 1;
            }
            '@' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'@' {
                    tokens.push(LexToken::DoubleAt(pos));
                    i += 2;
                } else {
                    tokens.push(LexToken::At(pos));
                    i += 1;
                }
            }
            '#' => {
                tokens.push(LexToken::Hash(pos));
                i += 1;
            }
            '`' | '"' => {
                let delim = ch;
                let is_backtick = delim == '`';
                i += 1;
                let mut buf = String::new();
                let mut closed = false;
                while i < bytes.len() {
                    let c = input[i..].chars().next().unwrap();
                    if c == '\\' && i + 1 < bytes.len() {
                        i += 1;
                        let next_c = input[i..].chars().next().unwrap();
                        buf.push(next_c);
                        i += next_c.len_utf8();
                        continue;
                    }
                    if c == delim {
                        closed = true;
                        i += 1;
                        break;
                    }
                    buf.push(c);
                    i += c.len_utf8();
                }
                if !closed {
                    return Err(FilterError::UnclosedQuote(pos));
                }
                tokens.push(LexToken::Quoted {
                    text: buf,
                    is_backtick,
                    pos,
                });
            }
            _ => {
                let start = i;
                while i < bytes.len() {
                    let c = input[i..].chars().next().unwrap();
                    if c.is_whitespace()
                        || matches!(
                            c,
                            '(' | ')' | '&' | '|' | '!' | ':' | ',' | '#' | '@' | '`' | '"'
                        )
                    {
                        break;
                    }
                    i += c.len_utf8();
                }
                tokens.push(LexToken::Word {
                    text: input[start..i].to_string(),
                    pos: start,
                });
            }
        }
    }

    Ok(tokens)
}

struct Parser {
    tokens: Vec<LexToken>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<LexToken>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&LexToken> {
        self.tokens.get(self.pos)
    }

    fn peek_n(&self, n: usize) -> Option<&LexToken> {
        self.tokens.get(self.pos + n)
    }

    fn next(&mut self) -> Option<LexToken> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn parse_expr(&mut self) -> Result<FilterExpr, FilterError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<FilterExpr, FilterError> {
        let mut items = vec![self.parse_and()?];
        while matches!(self.peek(), Some(LexToken::Or(_))) {
            self.next();
            items.push(self.parse_and()?);
        }
        if items.len() == 1 {
            Ok(items.into_iter().next().unwrap())
        } else {
            Ok(FilterExpr::Or(items))
        }
    }

    fn parse_and(&mut self) -> Result<FilterExpr, FilterError> {
        let mut items = vec![self.parse_implicit_cluster()?];
        while matches!(self.peek(), Some(LexToken::And(_))) {
            self.next();
            items.push(self.parse_implicit_cluster()?);
        }
        if items.len() == 1 {
            Ok(items.into_iter().next().unwrap())
        } else {
            Ok(FilterExpr::And(items))
        }
    }

    /// Parses a sequence of terms without explicit `&` or `|` operators.
    /// Repeated terms of the same `TokenCategory` anywhere within the same group
    /// are joined with `|`; different clusters are joined with `&`.
    fn parse_implicit_cluster(&mut self) -> Result<FilterExpr, FilterError> {
        let mut clusters: Vec<(TokenCategory, Vec<FilterExpr>)> = Vec::new();

        while let Some(tok) = self.peek() {
            if matches!(
                tok,
                LexToken::RParen(_) | LexToken::And(_) | LexToken::Or(_)
            ) {
                break;
            }
            let (expr, cat) = self.parse_unary()?;
            if cat != TokenCategory::Group {
                if let Some((_, existing_vec)) = clusters.iter_mut().find(|(c, _)| *c == cat) {
                    existing_vec.push(expr);
                    continue;
                }
            }
            clusters.push((cat, vec![expr]));
        }

        if clusters.is_empty() {
            return match self.peek() {
                Some(t) => Err(FilterError::UnexpectedToken(format!("{t:?}"), t.pos())),
                None => Err(FilterError::UnexpectedEof),
            };
        }

        let mut and_items: Vec<FilterExpr> = clusters
            .into_iter()
            .map(|(_, mut exprs)| {
                if exprs.len() == 1 {
                    exprs.pop().unwrap()
                } else {
                    FilterExpr::Or(exprs)
                }
            })
            .collect();

        if and_items.len() == 1 {
            Ok(and_items.pop().unwrap())
        } else {
            Ok(FilterExpr::And(and_items))
        }
    }

    fn parse_unary(&mut self) -> Result<(FilterExpr, TokenCategory), FilterError> {
        if let Some(LexToken::Bang(pos)) = self.peek() {
            let bang_pos = *pos;
            self.next();
            if self.peek().is_none() {
                return Err(FilterError::MissingValue("!".into(), bang_pos));
            }
            let (inner, _) = self.parse_unary()?;
            return Ok((FilterExpr::Not(Box::new(inner)), TokenCategory::Group));
        }
        self.parse_primary()
    }

    fn parse_single_value(&mut self, context: &str, err_pos: usize) -> Result<String, FilterError> {
        match self.next() {
            Some(LexToken::Quoted { text, .. }) => Ok(text),
            Some(LexToken::Word { text, .. }) => Ok(text),
            Some(other) => Err(FilterError::UnexpectedToken(
                format!("{other:?}"),
                other.pos(),
            )),
            None => Err(FilterError::MissingValue(context.into(), err_pos)),
        }
    }

    fn parse_value_list(&mut self, context: &str, err_pos: usize) -> Result<Vec<String>, FilterError> {
        let mut values = vec![self.parse_single_value(context, err_pos)?];
        while matches!(self.peek(), Some(LexToken::Comma(_))) {
            let comma_pos = self.next().unwrap().pos();
            values.push(self.parse_single_value(",", comma_pos)?);
        }
        Ok(values)
    }

    fn is_start_of_structured_token(&self) -> bool {
        match self.peek() {
            None => true,
            Some(
                LexToken::LParen(_)
                | LexToken::RParen(_)
                | LexToken::And(_)
                | LexToken::Or(_)
                | LexToken::Bang(_)
                | LexToken::Hash(_)
                | LexToken::At(_)
                | LexToken::DoubleAt(_)
                | LexToken::Quoted { .. },
            ) => true,
            Some(LexToken::Word { text, .. }) => {
                if parse_priority_shorthand(text).is_some() || text.eq_ignore_ascii_case("overdue") {
                    return true;
                }
                if let Some(field) = FieldKey::parse(text) {
                    // Field presence, `<field>:<val>`, or `<date_field> before:/after:`
                    match self.peek_n(1) {
                        Some(LexToken::Colon(_)) => return true,
                        Some(LexToken::Word { text: q, .. })
                            if field.is_date_field()
                                && (q.eq_ignore_ascii_case("before")
                                    || q.eq_ignore_ascii_case("after"))
                                && matches!(self.peek_n(2), Some(LexToken::Colon(_))) =>
                        {
                            return true;
                        }
                        _ => return true, // known field name -> presence check
                    }
                }
                false
            }
            Some(LexToken::Colon(_) | LexToken::Comma(_)) => false,
        }
    }

    fn parse_primary(&mut self) -> Result<(FilterExpr, TokenCategory), FilterError> {
        match self.peek().cloned() {
            Some(LexToken::LParen(pos)) => {
                self.next();
                let inner = self.parse_expr()?;
                match self.next() {
                    Some(LexToken::RParen(_)) => Ok((inner, TokenCategory::Group)),
                    _ => Err(FilterError::UnmatchedParen(pos)),
                }
            }
            Some(LexToken::At(pos)) => {
                self.next();
                let val = self.parse_single_value("@", pos)?;
                Ok((
                    FilterExpr::FieldMatch {
                        field: FieldKey::Project,
                        values: vec![val],
                    },
                    TokenCategory::Field(FieldKey::Project),
                ))
            }
            Some(LexToken::DoubleAt(pos)) => {
                self.next();
                let val = self.parse_single_value("@@", pos)?;
                Ok((
                    FilterExpr::FieldMatch {
                        field: FieldKey::Projects,
                        values: vec![val],
                    },
                    TokenCategory::Field(FieldKey::Projects),
                ))
            }
            Some(LexToken::Hash(pos)) => {
                self.next();
                let val = self.parse_single_value("#", pos)?;
                Ok((
                    FilterExpr::FieldMatch {
                        field: FieldKey::Label,
                        values: vec![val],
                    },
                    TokenCategory::Field(FieldKey::Label),
                ))
            }
            Some(LexToken::Quoted { text, pos, .. }) => {
                self.next();
                if text.is_empty() {
                    return Err(FilterError::MissingValue("quote".into(), pos));
                }
                Ok((FilterExpr::TextQuery(text), TokenCategory::Text))
            }
            Some(LexToken::Word { text, pos }) => {
                if text.eq_ignore_ascii_case("overdue") {
                    self.next();
                    return Ok((FilterExpr::Overdue, TokenCategory::Field(FieldKey::Due)));
                }
                if let Some(p_val) = parse_priority_shorthand(&text) {
                    self.next();
                    return Ok((
                        FilterExpr::FieldMatch {
                            field: FieldKey::Priority,
                            values: vec![p_val.to_string()],
                        },
                        TokenCategory::Field(FieldKey::Priority),
                    ));
                }
                if let Some(field) = FieldKey::parse(&text) {
                    // Check `<date_field> before: <date>` / `<date_field> after: <date>`
                    if field.is_date_field() {
                        if let Some(LexToken::Word { text: qual, .. }) = self.peek_n(1).cloned() {
                            if (qual.eq_ignore_ascii_case("before")
                                || qual.eq_ignore_ascii_case("after"))
                                && matches!(self.peek_n(2), Some(LexToken::Colon(_)))
                            {
                                self.next(); // field
                                self.next(); // before/after
                                let colon_pos = self.next().unwrap().pos(); // :
                                let date_val = self.parse_date_value(colon_pos)?;
                                let qualifier = if qual.eq_ignore_ascii_case("before") {
                                    DateQualifier::Before
                                } else {
                                    DateQualifier::After
                                };
                                return Ok((
                                    FilterExpr::DateCompare {
                                        field,
                                        qualifier,
                                        date_expr: date_val,
                                    },
                                    TokenCategory::Field(field),
                                ));
                            }
                        }
                    }

                    // Check `<field>:<val1>,<val2>`
                    if matches!(self.peek_n(1), Some(LexToken::Colon(_))) {
                        self.next(); // field
                        let colon_pos = self.next().unwrap().pos(); // :
                        if field.is_date_field() {
                            let date_val = self.parse_date_value(colon_pos)?;
                            return Ok((
                                FilterExpr::DateCompare {
                                    field,
                                    qualifier: DateQualifier::On,
                                    date_expr: date_val,
                                },
                                TokenCategory::Field(field),
                            ));
                        }
                        let values = self.parse_value_list(&text, colon_pos)?;
                        return Ok((
                            FilterExpr::FieldMatch { field, values },
                            TokenCategory::Field(field),
                        ));
                    }

                    // Otherwise: `<field>` presence check
                    self.next();
                    return Ok((
                        FilterExpr::FieldPresent(field),
                        TokenCategory::Field(field),
                    ));
                }

                // Fallback: collect contiguous plain-text words as a single query string
                let mut parts = Vec::new();
                while let Some(LexToken::Word { .. }) = self.peek() {
                    if self.is_start_of_structured_token() {
                        break;
                    }
                    if let Some(LexToken::Word { text: w, .. }) = self.next() {
                        parts.push(w);
                    }
                }
                if parts.is_empty() {
                    return Err(FilterError::UnexpectedToken(text, pos));
                }
                Ok((
                    FilterExpr::TextQuery(parts.join(" ")),
                    TokenCategory::Text,
                ))
            }
            Some(other) => Err(FilterError::UnexpectedToken(
                format!("{other:?}"),
                other.pos(),
            )),
            None => Err(FilterError::UnexpectedEof),
        }
    }

    /// Reads a date value after `:`. Supports backtick/double-quoted values or unquoted
    /// multi-word human dates (e.g. `Jan 3`, `4 hours ago`, `+4 hours`, `in 1 minute`).
    fn parse_date_value(&mut self, colon_pos: usize) -> Result<String, FilterError> {
        match self.peek().cloned() {
            Some(LexToken::Quoted { text, .. }) => {
                self.next();
                Ok(text)
            }
            Some(LexToken::Word { .. }) => {
                let mut parts: Vec<String> = Vec::new();
                while let Some(LexToken::Word { .. }) = self.peek() {
                    if self.is_start_of_structured_token() {
                        break;
                    }
                    if let Some(LexToken::Word { text: mut w, .. }) = self.next() {
                        // Reconstruct HH:MM / HH:MMam / HH:MM:SS tokens split on ':'
                        while matches!(self.peek(), Some(LexToken::Colon(_)))
                            && matches!(self.peek_n(1), Some(LexToken::Word { .. }))
                        {
                            self.next(); // ':'
                            if let Some(LexToken::Word { text: next_w, .. }) = self.next() {
                                w.push(':');
                                w.push_str(&next_w);
                            }
                        }
                        let lower_w = w.to_ascii_lowercase();
                        parts.push(w);
                        if lower_w == "ago" {
                            break;
                        }
                        if matches!(lower_w.as_str(), "today" | "tomorrow" | "yesterday") {
                            let next_is_time = match self.peek() {
                                Some(LexToken::Word { text: nw, .. }) => {
                                    nw.eq_ignore_ascii_case("at")
                                        || parse_time_of_day(nw).is_some()
                                        || (matches!(self.peek_n(1), Some(LexToken::Colon(_)))
                                            && nw.chars().all(|c| c.is_ascii_digit()))
                                }
                                _ => false,
                            };
                            if !next_is_time {
                                break;
                            }
                        }
                    }
                }
                if parts.is_empty() {
                    Err(FilterError::MissingValue(":".into(), colon_pos))
                } else {
                    Ok(parts.join(" "))
                }
            }
            Some(other) => Err(FilterError::UnexpectedToken(
                format!("{other:?}"),
                other.pos(),
            )),
            None => Err(FilterError::MissingValue(":".into(), colon_pos)),
        }
    }
}

pub fn parse_filter(input: &str) -> Result<FilterExpr, FilterError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(FilterError::Empty);
    }
    let tokens = tokenize(trimmed)?;
    if tokens.is_empty() {
        return Err(FilterError::Empty);
    }
    let mut parser = Parser::new(tokens);
    let expr = parser.parse_expr()?;
    if let Some(extra) = parser.peek() {
        return Err(FilterError::UnexpectedToken(
            format!("{extra:?}"),
            extra.pos(),
        ));
    }
    Ok(expr)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsedDate {
    DateOnly(NaiveDate),
    Exact(DateTime<Utc>),
}

/// Parses human-readable dates and relative offsets against `now`:
/// - `today`, `tomorrow`, `yesterday`
/// - `YYYY-MM-DD`, RFC-3339
/// - `Jan 3`, `January 3`, `3 Jan`, `1/3`, `1/3/2026`
/// - `+4 hours`, `-4 hours`, `in 1 min`, `in 1 minute`, `4 hours ago`, `2 days ago`, etc.
pub fn parse_human_date(input: &str, now: DateTime<Utc>) -> Result<ParsedDate, FilterError> {
    parse_human_date_with_tz(input, now, 0)
}

/// Parses human-readable dates, times, and relative offsets against `now` and `tz_offset_minutes`:
/// - `today`, `tomorrow`, `yesterday`
/// - `YYYY-MM-DD`, `YYYY-MM-DD HH:MM`, RFC-3339
/// - `Jan 3`, `January 3`, `3 Jan`, `1/3`, `1/3/2026`
/// - Times: `3pm`, `9:30am`, `14:30`, `today at 3pm`, `Jan 3 9:30am`
/// - Relative offsets: `+4 hours`, `-4 hours`, `in 1 min`, `in 1 minute`, `4 hours ago`, `2 days ago`, etc.
pub fn parse_human_date_with_tz(
    input: &str,
    now: DateTime<Utc>,
    tz_offset_minutes: i32,
) -> Result<ParsedDate, FilterError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(FilterError::InvalidDate(
            input.to_string(),
            "empty date".into(),
        ));
    }
    let lower = s.to_ascii_lowercase();
    let tz_delta = Duration::minutes(tz_offset_minutes as i64);
    let local_now = now + tz_delta;

    // RFC-3339 (already has explicit timezone)
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(ParsedDate::Exact(dt.with_timezone(&Utc)));
    }

    if lower == "now" {
        return Ok(ParsedDate::Exact(now));
    }

    // Relative offsets ("+4 hours", "+7 days", "in 1 minute", "4 hours ago")
    if let Some(parsed) = try_parse_relative_date(&lower, now, local_now.date_naive()) {
        return Ok(parsed);
    }

    // Check for "<date> [at] <time>" or standalone "<time>"
    if let Some((date_part, time_val)) = split_date_and_time(&lower) {
        let date = if date_part.is_empty() {
            local_now.date_naive()
        } else {
            parse_date_only(date_part, local_now.date_naive()).ok_or_else(|| {
                FilterError::InvalidDate(input.to_string(), "unrecognized date part".into())
            })?
        };
        let local_ndt = date.and_time(time_val);
        let utc_dt = Utc.from_utc_datetime(&local_ndt) - tz_delta;
        return Ok(ParsedDate::Exact(utc_dt));
    }

    if let Some(d) = parse_date_only(&lower, local_now.date_naive()) {
        return Ok(ParsedDate::DateOnly(d));
    }

    Err(FilterError::InvalidDate(
        input.to_string(),
        "unrecognized date format".into(),
    ))
}

fn parse_date_only(lower: &str, local_today: NaiveDate) -> Option<NaiveDate> {
    match lower.trim() {
        "today" => Some(local_today),
        "tomorrow" => Some(local_today + Duration::days(1)),
        "yesterday" => Some(local_today - Duration::days(1)),
        other => NaiveDate::parse_from_str(other, "%Y-%m-%d")
            .ok()
            .or_else(|| try_parse_slash_date(other, local_today.year()))
            .or_else(|| try_parse_month_name_date(other, local_today.year())),
    }
}

fn parse_time_of_day(s: &str) -> Option<NaiveTime> {
    let t = s.trim();
    if let Some(rest) = t.strip_suffix("am").or_else(|| t.strip_suffix("pm")) {
        let is_pm = t.ends_with("pm");
        let rest = rest.trim();
        let (h_str, m_str) = match rest.split_once(':') {
            Some((h, m)) => (h, m),
            None => (rest, "0"),
        };
        let mut h: u32 = h_str.parse().ok()?;
        let m: u32 = m_str.parse().ok()?;
        if h == 0 || h > 12 || m >= 60 {
            return None;
        }
        if is_pm && h != 12 {
            h += 12;
        } else if !is_pm && h == 12 {
            h = 0;
        }
        return NaiveTime::from_hms_opt(h, m, 0);
    }
    NaiveTime::parse_from_str(t, "%H:%M:%S")
        .ok()
        .or_else(|| NaiveTime::parse_from_str(t, "%H:%M").ok())
}

fn split_date_and_time(lower: &str) -> Option<(&str, NaiveTime)> {
    // Standalone time, e.g. "3pm", "14:30"
    if let Some(t) = parse_time_of_day(lower) {
        return Some(("", t));
    }
    // "<date> at <time>"
    if let Some((d, t_str)) = lower.rsplit_once(" at ") {
        if let Some(t) = parse_time_of_day(t_str) {
            return Some((d.trim(), t));
        }
    }
    // "<date> <time>" (last whitespace-separated token is a time)
    if let Some((d, t_str)) = lower.rsplit_once(char::is_whitespace) {
        if let Some(t) = parse_time_of_day(t_str) {
            return Some((d.trim(), t));
        }
    }
    None
}

enum RelativeOffset {
    SubDay(Duration),
    Days(i64),
}

fn parse_unit_offset(amount: i64, unit: &str) -> Option<RelativeOffset> {
    match unit.trim_end_matches('s') {
        "sec" | "second" => Some(RelativeOffset::SubDay(Duration::seconds(amount))),
        "min" | "minute" => Some(RelativeOffset::SubDay(Duration::minutes(amount))),
        "hr" | "hour" => Some(RelativeOffset::SubDay(Duration::hours(amount))),
        "day" => Some(RelativeOffset::Days(amount)),
        "wk" | "week" => Some(RelativeOffset::Days(amount * 7)),
        "month" => Some(RelativeOffset::Days(amount * 30)),
        "yr" | "year" => Some(RelativeOffset::Days(amount * 365)),
        _ => None,
    }
}

fn apply_relative_offset(
    offset: RelativeOffset,
    now: DateTime<Utc>,
    local_today: NaiveDate,
    negate: bool,
) -> ParsedDate {
    match offset {
        RelativeOffset::SubDay(dur) => ParsedDate::Exact(if negate { now - dur } else { now + dur }),
        RelativeOffset::Days(days) => {
            let signed_days = if negate { -days } else { days };
            ParsedDate::DateOnly(local_today + Duration::days(signed_days))
        }
    }
}

fn try_parse_relative_date(
    lower: &str,
    now: DateTime<Utc>,
    local_today: NaiveDate,
) -> Option<ParsedDate> {
    let words: Vec<&str> = lower.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }

    // "in <n> <unit>"
    if words.len() == 3 && words[0] == "in" {
        let n: i64 = words[1].parse().ok()?;
        let off = parse_unit_offset(n, words[2])?;
        return Some(apply_relative_offset(off, now, local_today, false));
    }

    // "<n> <unit> ago"
    if words.len() == 3 && words[2] == "ago" {
        let n: i64 = words[0].parse().ok()?;
        let off = parse_unit_offset(n, words[1])?;
        return Some(apply_relative_offset(off, now, local_today, true));
    }

    // "+4 hours" or "-4 hours" or "+7 days"
    if words.len() == 2 && (words[0].starts_with('+') || words[0].starts_with('-')) {
        let n: i64 = words[0].parse().ok()?;
        let off = parse_unit_offset(n, words[1])?;
        return Some(apply_relative_offset(off, now, local_today, false));
    }

    // Compact "+4h" / "-30m" / "+2d"
    if words.len() == 1 && (words[0].starts_with('+') || words[0].starts_with('-')) {
        let w = words[0];
        let split_idx = w
            .char_indices()
            .skip(1)
            .find(|(_, c)| !c.is_ascii_digit())
            .map(|(idx, _)| idx)?;
        let n: i64 = w[..split_idx].parse().ok()?;
        let unit = match &w[split_idx..] {
            "s" => "second",
            "m" => "minute",
            "h" => "hour",
            "d" => "day",
            "w" => "week",
            other => other,
        };
        let off = parse_unit_offset(n, unit)?;
        return Some(apply_relative_offset(off, now, local_today, false));
    }

    None
}

fn try_parse_slash_date(s: &str, default_year: i32) -> Option<NaiveDate> {
    let parts: Vec<&str> = s.split('/').collect();
    match parts.len() {
        2 => {
            let m: u32 = parts[0].trim().parse().ok()?;
            let d: u32 = parts[1].trim().parse().ok()?;
            NaiveDate::from_ymd_opt(default_year, m, d)
        }
        3 => {
            let m: u32 = parts[0].trim().parse().ok()?;
            let d: u32 = parts[1].trim().parse().ok()?;
            let mut y: i32 = parts[2].trim().parse().ok()?;
            if y < 100 {
                y += 2000;
            }
            NaiveDate::from_ymd_opt(y, m, d)
        }
        _ => None,
    }
}

fn month_from_name(name: &str) -> Option<u32> {
    match name {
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

fn try_parse_month_name_date(lower: &str, default_year: i32) -> Option<NaiveDate> {
    let cleaned = lower.replace(',', " ");
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    match parts.len() {
        2 => {
            if let Some(m) = month_from_name(parts[0]) {
                let d: u32 = parts[1].trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()?;
                NaiveDate::from_ymd_opt(default_year, m, d)
            } else if let Some(m) = month_from_name(parts[1]) {
                let d: u32 = parts[0].trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()?;
                NaiveDate::from_ymd_opt(default_year, m, d)
            } else {
                None
            }
        }
        3 => {
            if let Some(m) = month_from_name(parts[0]) {
                let d: u32 = parts[1].trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()?;
                let y: i32 = parts[2].parse().ok()?;
                NaiveDate::from_ymd_opt(y, m, d)
            } else if let Some(m) = month_from_name(parts[1]) {
                let d: u32 = parts[0].trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()?;
                let y: i32 = parts[2].parse().ok()?;
                NaiveDate::from_ymd_opt(y, m, d)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub struct FilterContext {
    pub now: DateTime<Utc>,
    /// Offset from UTC in minutes (e.g. -480 for PST / UTC-8).
    pub tz_offset_minutes: i32,
    /// Project name (lowercase) -> list of project IDs
    project_ids_by_name: HashMap<String, Vec<String>>,
    /// Project ID -> all descendant project IDs (including itself)
    project_descendants: HashMap<String, HashSet<String>>,
    /// User handle/name (lowercase) -> user ID
    user_ids_by_name: HashMap<String, String>,
}

impl FilterContext {
    pub fn new(projects: &[ProjectView], now: DateTime<Utc>) -> Self {
        let mut project_ids_by_name: HashMap<String, Vec<String>> = HashMap::new();
        let mut children_map: HashMap<String, Vec<String>> = HashMap::new();

        for p in projects {
            if p.deleted {
                continue;
            }
            project_ids_by_name
                .entry(p.name.to_ascii_lowercase())
                .or_default()
                .push(p.id.clone());
            if let Some(parent_id) = &p.effective_parent_id {
                children_map
                    .entry(parent_id.clone())
                    .or_default()
                    .push(p.id.clone());
            }
        }

        let mut project_descendants: HashMap<String, HashSet<String>> = HashMap::new();
        for p in projects {
            if p.deleted {
                continue;
            }
            let mut set = HashSet::new();
            let mut stack = vec![p.id.clone()];
            while let Some(curr) = stack.pop() {
                if set.insert(curr.clone()) {
                    if let Some(kids) = children_map.get(&curr) {
                        for k in kids {
                            stack.push(k.clone());
                        }
                    }
                }
            }
            project_descendants.insert(p.id.clone(), set);
        }

        Self {
            now,
            tz_offset_minutes: 0,
            project_ids_by_name,
            project_descendants,
            user_ids_by_name: HashMap::new(),
        }
    }

    pub fn with_tz_offset(mut self, minutes: i32) -> Self {
        self.tz_offset_minutes = minutes;
        self
    }

    pub fn with_users(mut self, users: impl IntoIterator<Item = (String, String)>) -> Self {
        for (id, name) in users {
            self.user_ids_by_name
                .insert(name.to_ascii_lowercase(), id);
        }
        self
    }

    fn resolve_project_ids(&self, value: &str) -> HashSet<String> {
        let mut out = HashSet::new();
        let lower = value.to_ascii_lowercase();
        if let Some(ids) = self.project_ids_by_name.get(&lower) {
            for id in ids {
                out.insert(id.clone());
            }
        }
        if out.is_empty() {
            out.insert(value.to_string());
        }
        out
    }

    fn resolve_project_tree_ids(&self, value: &str) -> HashSet<String> {
        let roots = self.resolve_project_ids(value);
        let mut out = HashSet::new();
        for root in roots {
            if let Some(desc) = self.project_descendants.get(&root) {
                out.extend(desc.iter().cloned());
            } else {
                out.insert(root);
            }
        }
        out
    }

    fn matches_user(&self, field_val: Option<&str>, query: &str) -> bool {
        let Some(actual) = field_val else {
            return false;
        };
        if actual.eq_ignore_ascii_case(query) {
            return true;
        }
        let lower = query.to_ascii_lowercase();
        self.user_ids_by_name
            .get(&lower)
            .map(|uid| uid == actual)
            .unwrap_or(false)
    }
}

pub fn evaluate_filter(
    expr: &FilterExpr,
    task: &TaskView,
    ctx: &FilterContext,
) -> Result<bool, FilterError> {
    match expr {
        FilterExpr::Or(items) => {
            for item in items {
                if evaluate_filter(item, task, ctx)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        FilterExpr::And(items) => {
            for item in items {
                if !evaluate_filter(item, task, ctx)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        FilterExpr::Not(inner) => Ok(!evaluate_filter(inner, task, ctx)?),
        FilterExpr::TextQuery(q) => {
            let needle = q.to_ascii_lowercase();
            Ok(task.title.to_ascii_lowercase().contains(&needle)
                || task.description.to_ascii_lowercase().contains(&needle))
        }
        FilterExpr::FieldPresent(field) => Ok(is_field_present(*field, task)),
        FilterExpr::FieldMatch { field, values } => {
            for val in values {
                if match_field_value(*field, val, task, ctx)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        FilterExpr::DateCompare {
            field,
            qualifier,
            date_expr,
        } => {
            let target = parse_human_date_with_tz(date_expr, ctx.now, ctx.tz_offset_minutes)?;
            Ok(compare_task_date(*field, *qualifier, target, task, ctx.tz_offset_minutes))
        }
        FilterExpr::Overdue => Ok(is_task_overdue(task, ctx.now, ctx.tz_offset_minutes)),
    }
}

fn is_field_present(field: FieldKey, task: &TaskView) -> bool {
    match field {
        FieldKey::Title => !task.title.is_empty(),
        FieldKey::Description => !task.description.is_empty(),
        FieldKey::Status => !task.status.is_empty(),
        FieldKey::Completed => task.is_completed,
        FieldKey::Priority => task.priority.is_some(),
        FieldKey::Project | FieldKey::Projects => task.project_id.is_some(),
        FieldKey::Label => !task.labels.is_empty(),
        FieldKey::Assignee => task.assignee_id.is_some() || !task.assignees.is_empty(),
        FieldKey::Creator => task.creator_id.is_some(),
        FieldKey::Assigner => task.assigner_id.is_some(),
        FieldKey::CompletedBy => task.completed_by_id.is_some(),
        FieldKey::Section => task.section_id.is_some(),
        FieldKey::Parent => task.parent_task_id.is_some(),
        FieldKey::Due => task.due.is_some() || task.due_date.is_some(),
        FieldKey::Deadline => task.deadline.is_some(),
        FieldKey::Start => task.start_date.is_some(),
        FieldKey::Created => !task.created_at.is_empty(),
        FieldKey::Updated => !task.updated_at.is_empty(),
        FieldKey::CompletedAt => task.completed_at.is_some(),
        FieldKey::Duration => task.duration.is_some(),
        FieldKey::Recurring => task.due.as_ref().map(|d| d.is_recurring).unwrap_or(false),
        FieldKey::Url => task.url.as_deref().map(|u| !u.is_empty()).unwrap_or(false),
        FieldKey::Deleted => task.deleted,
    }
}

fn parse_bool_value(val: &str) -> Option<bool> {
    match val.to_ascii_lowercase().as_str() {
        "true" | "yes" | "1" => Some(true),
        "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

fn match_field_value(
    field: FieldKey,
    val: &str,
    task: &TaskView,
    ctx: &FilterContext,
) -> Result<bool, FilterError> {
    let lower = val.to_ascii_lowercase();
    match field {
        FieldKey::Title => Ok(task.title.to_ascii_lowercase().contains(&lower)),
        FieldKey::Description => Ok(task.description.to_ascii_lowercase().contains(&lower)),
        FieldKey::Status => {
            let norm_actual = task.status.to_ascii_lowercase();
            let norm_val = lower.replace(['_', '-', ' '], "");
            Ok(norm_actual == norm_val)
        }
        FieldKey::Completed => {
            let b = parse_bool_value(val)
                .ok_or_else(|| FilterError::InvalidNumber(val.to_string(), "completed".into()))?;
            Ok(task.is_completed == b)
        }
        FieldKey::Priority => {
            let cleaned = lower.strip_prefix('p').unwrap_or(&lower);
            let p: i16 = cleaned
                .parse()
                .map_err(|_| FilterError::InvalidNumber(val.to_string(), "priority".into()))?;
            Ok(task.priority.unwrap_or(4) == p)
        }
        FieldKey::Project => {
            let Some(pid) = task.project_id.as_ref() else {
                return Ok(false);
            };
            let ids = ctx.resolve_project_ids(val);
            Ok(ids.contains(pid))
        }
        FieldKey::Projects => {
            let Some(pid) = task.project_id.as_ref() else {
                return Ok(false);
            };
            let ids = ctx.resolve_project_tree_ids(val);
            Ok(ids.contains(pid))
        }
        FieldKey::Label => Ok(task.labels.iter().any(|l| l.eq_ignore_ascii_case(val))),
        FieldKey::Assignee => Ok(ctx.matches_user(task.assignee_id.as_deref(), val)
            || task
                .assignees
                .iter()
                .any(|a| ctx.matches_user(Some(a.as_str()), val))),
        FieldKey::Creator => Ok(ctx.matches_user(task.creator_id.as_deref(), val)),
        FieldKey::Assigner => Ok(ctx.matches_user(task.assigner_id.as_deref(), val)),
        FieldKey::CompletedBy => Ok(ctx.matches_user(task.completed_by_id.as_deref(), val)),
        FieldKey::Section => Ok(task
            .section_id
            .as_deref()
            .map(|s| s.eq_ignore_ascii_case(val))
            .unwrap_or(false)),
        FieldKey::Parent => Ok(task
            .parent_task_id
            .as_deref()
            .map(|p| p.eq_ignore_ascii_case(val))
            .unwrap_or(false)),
        FieldKey::Duration => {
            let Some(dur) = &task.duration else {
                return Ok(false);
            };
            let mins: u32 = lower
                .trim_end_matches(|c: char| !c.is_ascii_digit())
                .parse()
                .map_err(|_| FilterError::InvalidNumber(val.to_string(), "duration".into()))?;
            Ok(dur.amount == mins)
        }
        FieldKey::Recurring => {
            let b = parse_bool_value(val)
                .ok_or_else(|| FilterError::InvalidNumber(val.to_string(), "recurring".into()))?;
            let is_rec = task.due.as_ref().map(|d| d.is_recurring).unwrap_or(false);
            Ok(is_rec == b)
        }
        FieldKey::Url => Ok(task
            .url
            .as_deref()
            .map(|u| u.to_ascii_lowercase().contains(&lower))
            .unwrap_or(false)),
        FieldKey::Deleted => {
            let b = parse_bool_value(val)
                .ok_or_else(|| FilterError::InvalidNumber(val.to_string(), "deleted".into()))?;
            Ok(task.deleted == b)
        }
        FieldKey::Due
        | FieldKey::Deadline
        | FieldKey::Start
        | FieldKey::Created
        | FieldKey::Updated
        | FieldKey::CompletedAt => {
            let target = parse_human_date_with_tz(val, ctx.now, ctx.tz_offset_minutes)?;
            Ok(compare_task_date(field, DateQualifier::On, target, task, ctx.tz_offset_minutes))
        }
    }
}

fn parse_stored_date(
    raw: &str,
    tz_offset_minutes: i32,
    due_timezone: Option<&str>,
) -> Option<ParsedDate> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(ParsedDate::Exact(dt.with_timezone(&Utc)));
    }
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(raw, fmt) {
            let is_utc = due_timezone.is_some_and(|tz| tz.eq_ignore_ascii_case("UTC"));
            let utc_dt = if is_utc {
                Utc.from_utc_datetime(&ndt)
            } else {
                let tz_delta = Duration::minutes(tz_offset_minutes as i64);
                Utc.from_utc_datetime(&ndt) - tz_delta
            };
            return Some(ParsedDate::Exact(utc_dt));
        }
    }
    if let Ok(d) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        return Some(ParsedDate::DateOnly(d));
    }
    None
}

fn extract_task_date(
    field: FieldKey,
    task: &TaskView,
    tz_offset_minutes: i32,
) -> Option<ParsedDate> {
    match field {
        FieldKey::Created => parse_stored_date(&task.created_at, tz_offset_minutes, None),
        FieldKey::Updated => parse_stored_date(&task.updated_at, tz_offset_minutes, None),
        FieldKey::CompletedAt => task
            .completed_at
            .as_deref()
            .and_then(|s| parse_stored_date(s, tz_offset_minutes, None)),
        FieldKey::Due => task
            .due
            .as_ref()
            .and_then(|d| {
                d.datetime
                    .as_deref()
                    .and_then(|s| parse_stored_date(s, tz_offset_minutes, d.timezone.as_deref()))
                    .or_else(|| parse_stored_date(&d.date, tz_offset_minutes, d.timezone.as_deref()))
            })
            .or_else(|| {
                task.due_date
                    .as_deref()
                    .and_then(|s| parse_stored_date(s, tz_offset_minutes, None))
            }),
        FieldKey::Deadline => task
            .deadline
            .as_ref()
            .and_then(|d| parse_stored_date(&d.date, tz_offset_minutes, None)),
        FieldKey::Start => task
            .start_date
            .as_deref()
            .and_then(|s| parse_stored_date(s, tz_offset_minutes, None)),
        _ => None,
    }
}

fn is_task_overdue(task: &TaskView, now: DateTime<Utc>, tz_offset_minutes: i32) -> bool {
    let Some(actual) = extract_task_date(FieldKey::Due, task, tz_offset_minutes) else {
        return false;
    };
    let tz_delta = Duration::minutes(tz_offset_minutes as i64);
    let local_today = (now + tz_delta).date_naive();
    match actual {
        ParsedDate::Exact(a) => a < now,
        ParsedDate::DateOnly(a) => a < local_today,
    }
}

fn compare_task_date(
    field: FieldKey,
    qualifier: DateQualifier,
    target: ParsedDate,
    task: &TaskView,
    tz_offset_minutes: i32,
) -> bool {
    let Some(actual) = extract_task_date(field, task, tz_offset_minutes) else {
        return false;
    };
    let tz_delta = Duration::minutes(tz_offset_minutes as i64);

    match (actual, target, qualifier) {
        // Exact vs Exact
        (ParsedDate::Exact(a), ParsedDate::Exact(t), DateQualifier::Before) => a < t,
        (ParsedDate::Exact(a), ParsedDate::Exact(t), DateQualifier::After) => a > t,
        (ParsedDate::Exact(a), ParsedDate::Exact(t), DateQualifier::On) => {
            (a + tz_delta).date_naive() == (t + tz_delta).date_naive()
        }

        // Exact vs DateOnly (convert UTC timestamp to user's local calendar date)
        (ParsedDate::Exact(a), ParsedDate::DateOnly(t), DateQualifier::Before) => {
            (a + tz_delta).date_naive() < t
        }
        (ParsedDate::Exact(a), ParsedDate::DateOnly(t), DateQualifier::After) => {
            (a + tz_delta).date_naive() > t
        }
        (ParsedDate::Exact(a), ParsedDate::DateOnly(t), DateQualifier::On) => {
            (a + tz_delta).date_naive() == t
        }

        // DateOnly vs DateOnly
        (ParsedDate::DateOnly(a), ParsedDate::DateOnly(t), DateQualifier::Before) => a < t,
        (ParsedDate::DateOnly(a), ParsedDate::DateOnly(t), DateQualifier::After) => a > t,
        (ParsedDate::DateOnly(a), ParsedDate::DateOnly(t), DateQualifier::On) => a == t,

        // DateOnly vs Exact (user's local day boundaries converted to UTC)
        (ParsedDate::DateOnly(a), ParsedDate::Exact(t), DateQualifier::Before) => {
            let start_of_day = Utc.from_utc_datetime(&a.and_hms_opt(0, 0, 0).unwrap()) - tz_delta;
            start_of_day < t
        }
        (ParsedDate::DateOnly(a), ParsedDate::Exact(t), DateQualifier::After) => {
            let end_of_day = Utc.from_utc_datetime(&a.and_hms_opt(23, 59, 59).unwrap()) - tz_delta;
            end_of_day > t
        }
        (ParsedDate::DateOnly(a), ParsedDate::Exact(t), DateQualifier::On) => {
            a == (t + tz_delta).date_naive()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use crate::dto::{TaskDeadlineView, TaskDueView};

    fn fixed_now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-07T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn make_project(id: &str, name: &str, parent_id: Option<&str>) -> ProjectView {
        ProjectView {
            id: id.into(),
            workspace_id: "00000000-0000-0000-0000-000000000001".into(),
            raw_parent_id: parent_id.map(str::to_string),
            effective_parent_id: parent_id.map(str::to_string),
            has_cycle_conflict: false,
            name: name.into(),
            description: String::new(),
            status: "Active".into(),
            priority: None,
            sort_key: "a".into(),
            tags: vec![],
            foreign_sync_ids: BTreeMap::new(),
            deleted: false,
        }
    }

    fn make_task(id: &str, title: &str) -> TaskView {
        TaskView {
            id: id.into(),
            workspace_id: "00000000-0000-0000-0000-000000000001".into(),
            project_id: None,
            section_id: None,
            parent_task_id: None,
            title: title.into(),
            description: String::new(),
            status: "Todo".into(),
            is_completed: false,
            priority: None,
            sort_key: "a".into(),
            day_order: None,
            is_collapsed: false,
            creator_id: None,
            assignee_id: None,
            assigner_id: None,
            completed_by_id: None,
            start_date: None,
            due_date: None,
            due: None,
            deadline: None,
            duration: None,
            completed_at: None,
            tags: vec![],
            labels: vec![],
            assignees: vec![],
            foreign_sync_ids: BTreeMap::new(),
            url: None,
            created_at: "2026-12-07T06:00:00Z".into(),
            updated_at: "2026-12-07T08:00:00Z".into(),
            deleted: false,
        }
    }

    #[test]
    fn test_boolean_operators_precedence_and_grouping() {
        let ctx = FilterContext::new(&[], fixed_now());
        let mut t1 = make_task("1", "Buy milk");
        t1.priority = Some(1);
        t1.labels = vec!["errands".into()];

        let mut t2 = make_task("2", "Write docs");
        t2.priority = Some(2);
        t2.labels = vec!["work".into()];

        let expr = parse_filter("(#errands | #work) & !priority:2").unwrap();
        assert!(evaluate_filter(&expr, &t1, &ctx).unwrap());
        assert!(!evaluate_filter(&expr, &t2, &ctx).unwrap());
    }

    #[test]
    fn test_implicit_or_and_clustering() {
        // Non-adjacent tokens of the same type within the same group are OR'd
        let expr = parse_filter("#work @eng #urgent @ops").unwrap();
        assert_eq!(
            expr,
            FilterExpr::And(vec![
                FilterExpr::Or(vec![
                    FilterExpr::FieldMatch {
                        field: FieldKey::Label,
                        values: vec!["work".into()]
                    },
                    FilterExpr::FieldMatch {
                        field: FieldKey::Label,
                        values: vec!["urgent".into()]
                    },
                ]),
                FilterExpr::Or(vec![
                    FilterExpr::FieldMatch {
                        field: FieldKey::Project,
                        values: vec!["eng".into()]
                    },
                    FilterExpr::FieldMatch {
                        field: FieldKey::Project,
                        values: vec!["ops".into()]
                    },
                ]),
            ])
        );
    }

    #[test]
    fn test_priority_shorthands_and_complete_field() {
        let ctx = FilterContext::new(&[], fixed_now());
        let mut t1 = make_task("1", "High priority open");
        t1.priority = Some(1);
        t1.is_completed = false;

        let mut t2 = make_task("2", "Medium priority done");
        t2.priority = Some(2);
        t2.is_completed = true;

        let expr = parse_filter("p1 p2 & !complete").unwrap();
        assert!(evaluate_filter(&expr, &t1, &ctx).unwrap());
        assert!(!evaluate_filter(&expr, &t2, &ctx).unwrap());
    }

    #[test]
    fn test_backticks_and_comma_values() {
        let ctx = FilterContext::new(&[], fixed_now());
        let mut t = make_task("1", "Fix bug");
        t.labels = vec!["high priority".into()];
        t.priority = Some(2);

        let expr = parse_filter("label:`high priority` & priority:1, 2").unwrap();
        assert!(evaluate_filter(&expr, &t, &ctx).unwrap());
    }

    #[test]
    fn test_presence_and_absence() {
        let ctx = FilterContext::new(&[], fixed_now());
        let t1 = make_task("1", "No due date");
        let mut t2 = make_task("2", "Has due date");
        t2.due_date = Some("2026-12-08".into());
        t2.due = Some(TaskDueView {
            date: "2026-12-08".into(),
            datetime: None,
            timezone: None,
            string: None,
            lang: None,
            is_recurring: false,
        });

        let missing_due = parse_filter("!due").unwrap();
        assert!(evaluate_filter(&missing_due, &t1, &ctx).unwrap());
        assert!(!evaluate_filter(&missing_due, &t2, &ctx).unwrap());

        let has_due = parse_filter("due").unwrap();
        assert!(!evaluate_filter(&has_due, &t1, &ctx).unwrap());
        assert!(evaluate_filter(&has_due, &t2, &ctx).unwrap());
    }

    #[test]
    fn test_project_and_descendants_shorthand() {
        let p_root = make_project("00000000-0000-0000-0000-000000000010", "Engineering", None);
        let p_child = make_project(
            "00000000-0000-0000-0000-000000000011",
            "Backend",
            Some("00000000-0000-0000-0000-000000000010"),
        );
        let ctx = FilterContext::new(&[p_root, p_child], fixed_now());

        let mut t_child = make_task("1", "DB migration");
        t_child.project_id = Some("00000000-0000-0000-0000-000000000011".into());

        let direct = parse_filter("@Engineering").unwrap();
        assert!(!evaluate_filter(&direct, &t_child, &ctx).unwrap());

        let tree = parse_filter("@@Engineering").unwrap();
        assert!(evaluate_filter(&tree, &t_child, &ctx).unwrap());
    }

    #[test]
    fn test_human_dates_and_before_after() {
        let now = fixed_now(); // 2026-12-07T12:00:00Z
        let ctx = FilterContext::new(&[], now);

        assert_eq!(
            parse_human_date("Jan 3", now).unwrap(),
            ParsedDate::DateOnly(NaiveDate::from_ymd_opt(2026, 1, 3).unwrap())
        );
        assert_eq!(
            parse_human_date("1/3", now).unwrap(),
            ParsedDate::DateOnly(NaiveDate::from_ymd_opt(2026, 1, 3).unwrap())
        );
        assert_eq!(
            parse_human_date("+4 hours", now).unwrap(),
            ParsedDate::Exact(now + Duration::hours(4))
        );
        assert_eq!(
            parse_human_date("in 1 minute", now).unwrap(),
            ParsedDate::Exact(now + Duration::minutes(1))
        );
        assert_eq!(
            parse_human_date("-4 hours", now).unwrap(),
            ParsedDate::Exact(now - Duration::hours(4))
        );
        assert_eq!(
            parse_human_date("4 hours ago", now).unwrap(),
            ParsedDate::Exact(now - Duration::hours(4))
        );

        let mut t = make_task("1", "Morning task");
        t.created_at = "2026-12-07T06:00:00Z".into(); // 6 hours ago
        t.deadline = Some(TaskDeadlineView {
            date: "2026-01-02".into(),
            lang: None,
        });

        let e1 = parse_filter("created before: -4 hours").unwrap();
        assert!(evaluate_filter(&e1, &t, &ctx).unwrap());

        let e2 = parse_filter("created after: 4 hours ago").unwrap();
        assert!(!evaluate_filter(&e2, &t, &ctx).unwrap());

        let e3 = parse_filter("deadline before: Jan 3").unwrap();
        assert!(evaluate_filter(&e3, &t, &ctx).unwrap());
    }

    #[test]
    fn test_time_of_day_and_timezone_offset() {
        // 2026-12-08T02:00:00Z is 2026-12-07 18:00:00 PST (UTC-8 = -480 min)
        let utc_now = DateTime::parse_from_rfc3339("2026-12-08T02:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let ctx_pst = FilterContext::new(&[], utc_now).with_tz_offset(-480);

        let mut t = make_task("1", "Evening PST task");
        t.due_date = Some("2026-12-07".into());
        // Created at 2026-12-07 15:30 PST = 2026-12-07T23:30:00Z
        t.created_at = "2026-12-07T23:30:00Z".into();

        // In PST, "today" is 2026-12-07
        let due_today = parse_filter("due:today").unwrap();
        assert!(evaluate_filter(&due_today, &t, &ctx_pst).unwrap());

        // "created after: today at 3pm" (15:00 PST = 23:00Z) -> 23:30Z > 23:00Z
        let after_3pm = parse_filter("created after: today at 3pm").unwrap();
        assert!(evaluate_filter(&after_3pm, &t, &ctx_pst).unwrap());

        // "created before: 15:15" (15:15 PST = 23:15Z) -> 23:30Z < 23:15Z is false
        let before_1515 = parse_filter("created before: 15:15").unwrap();
        assert!(!evaluate_filter(&before_1515, &t, &ctx_pst).unwrap());
    }

    #[test]
    fn test_fallback_text_query() {
        let ctx = FilterContext::new(&[], fixed_now());
        let mut t = make_task("1", "Buy organic milk");
        t.description = "From the corner grocery".into();

        let e1 = parse_filter("organic milk").unwrap();
        assert_eq!(e1, FilterExpr::TextQuery("organic milk".into()));
        assert!(evaluate_filter(&e1, &t, &ctx).unwrap());

        let e2 = parse_filter("corner grocery").unwrap();
        assert!(evaluate_filter(&e2, &t, &ctx).unwrap());

        let e3 = parse_filter("\"organic milk\" & !@done").unwrap();
        assert!(evaluate_filter(&e3, &t, &ctx).unwrap());
    }

    #[test]
    fn test_floating_datetime_overdue_and_calendar_days() {
        // 2026-12-08 22:00 PST = 2026-12-09T06:00:00Z
        let utc_now = DateTime::parse_from_rfc3339("2026-12-09T06:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let ctx_pst = FilterContext::new(&[], utc_now).with_tz_offset(-480);

        let local_today = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        assert_eq!(
            parse_human_date_with_tz("+0 days", utc_now, -480).unwrap(),
            ParsedDate::DateOnly(local_today)
        );
        assert_eq!(
            parse_human_date_with_tz("+1 day", utc_now, -480).unwrap(),
            ParsedDate::DateOnly(local_today + Duration::days(1))
        );
        assert_eq!(
            parse_human_date_with_tz("+7 days", utc_now, -480).unwrap(),
            ParsedDate::DateOnly(local_today + Duration::days(7))
        );

        let overdue_expr = parse_filter("overdue").unwrap();

        // Floating ISO-8601 datetime without timezone from Oct 26
        let mut t_oct = make_task("oct", "Data Requirements for Inference Doc Writing");
        t_oct.due = Some(TaskDueView {
            date: "2026-10-26T09:00:00".into(),
            datetime: Some("2026-10-26T09:00:00".into()),
            timezone: Some("local".into()),
            string: Some("26 Oct 9am".into()),
            lang: None,
            is_recurring: false,
        });
        assert!(evaluate_filter(&overdue_expr, &t_oct, &ctx_pst).unwrap());

        // Floating datetime earlier today (09:00 PST < 22:00 PST) -> overdue
        let mut t_earlier_today = make_task("earlier", "Morning task");
        t_earlier_today.due = Some(TaskDueView {
            date: "2026-12-08".into(),
            datetime: Some("2026-12-08T09:00:00".into()),
            timezone: None,
            string: None,
            lang: None,
            is_recurring: false,
        });
        assert!(evaluate_filter(&overdue_expr, &t_earlier_today, &ctx_pst).unwrap());

        // Floating datetime later today (23:30 PST > 22:00 PST) -> NOT overdue
        let mut t_later_today = make_task("later", "Late night task");
        t_later_today.due = Some(TaskDueView {
            date: "2026-12-08".into(),
            datetime: Some("2026-12-08T23:30:00".into()),
            timezone: None,
            string: None,
            lang: None,
            is_recurring: false,
        });
        assert!(!evaluate_filter(&overdue_expr, &t_later_today, &ctx_pst).unwrap());

        // Date-only task today -> NOT overdue
        let mut t_today_date_only = make_task("today", "Today all day");
        t_today_date_only.due_date = Some("2026-12-08".into());
        assert!(!evaluate_filter(&overdue_expr, &t_today_date_only, &ctx_pst).unwrap());

        // 7-day range: due after: yesterday & due before: +7 days includes day +6, excludes day +7
        let range_expr = parse_filter("due after: yesterday & due before: +7 days").unwrap();
        let mut t_day6 = make_task("day6", "Day 6");
        t_day6.due_date = Some("2026-12-14".into());
        assert!(evaluate_filter(&range_expr, &t_day6, &ctx_pst).unwrap());

        let mut t_day7 = make_task("day7", "Day 7 (8th day)");
        t_day7.due_date = Some("2026-12-15".into());
        assert!(!evaluate_filter(&range_expr, &t_day7, &ctx_pst).unwrap());

        // Priority None defaults to p4 in filter evaluation
        let t_no_prio = make_task("noprio", "Default priority");
        let p4_expr = parse_filter("p4").unwrap();
        assert!(evaluate_filter(&p4_expr, &t_no_prio, &ctx_pst).unwrap());
    }
}
