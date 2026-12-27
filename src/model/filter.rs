use super::{alerts::Limits, memory::Change, Row};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterKind {
    Standard,
    Invalid,
    Comparison,
    File,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileField {
    Company,
    Description,
    Path,
}

impl FileField {
    pub fn parse(text: &str) -> Option<(Self, &str)> {
        let (prefix, value) = text.split_once(':')?;
        let field = match prefix {
            "company" => Self::Company,
            "desc" => Self::Description,
            "path" => Self::Path,
            _ => return None,
        };
        Some((field, value.trim()))
    }
}

// The UI supplies trimmed lowercase text. Ordinary searches, including names
// with spaces, keep the direct substring path and allocate no rules.
pub(super) enum Query<'a> {
    Plain(&'a str, bool),
    Executable(&'a str),
    File(FileField, &'a str),
    Rules(Vec<Rule<'a>>),
    Invalid,
}

pub(super) enum Rule<'a> {
    Name(&'a str),
    Hung,
    Pinned,
    Alert,
    New,
    Reading(Field, Op, f64),
}

#[derive(Clone, Copy)]
pub(super) enum Field {
    Cpu,
    Peak,
    Memory,
    Private,
    RamDelta,
    PrivateDelta,
    Threads,
    Handles,
    Pid,
    Parent,
    Session,
    Age,
}

#[derive(Clone, Copy)]
pub(super) enum Op {
    Equal,
    Less,
    AtMost,
    Greater,
    AtLeast,
}

#[inline]
pub(super) fn plain_match(row: &Row, text: &str, digits: bool) -> bool {
    row.search.contains(text) || (digits && super::pid_contains(row.key.pid, text.as_bytes()))
}

impl<'a> Query<'a> {
    pub fn parse(text: &'a str) -> Self {
        if let Some((field, needle)) = FileField::parse(text) {
            return Self::File(field, needle);
        }
        if let Some(name) = text.strip_prefix("exe:") {
            return if name.is_empty() {
                Self::Invalid
            } else {
                Self::Executable(name)
            };
        }
        if !text.contains([':', '<', '>']) {
            let digits = (1..=10).contains(&text.len()) && text.bytes().all(|c| c.is_ascii_digit());
            return Self::Plain(text, digits);
        }
        match text
            .split_whitespace()
            .map(Rule::parse)
            .collect::<Option<Vec<_>>>()
        {
            Some(rules) => Self::Rules(rules),
            None => Self::Invalid,
        }
    }

    pub(super) fn uses_cpu(&self) -> bool {
        matches!(self, Self::Rules(rules) if rules.iter().any(|rule|
            matches!(rule, Rule::Reading(Field::Cpu | Field::Peak, ..))))
    }

    pub fn kind(&self) -> FilterKind {
        match self {
            Self::Invalid => FilterKind::Invalid,
            Self::File(..) => FilterKind::File,
            Self::Rules(rules)
                if rules.iter().any(|rule| {
                    matches!(
                        rule,
                        Rule::New | Rule::Reading(Field::RamDelta | Field::PrivateDelta, ..)
                    )
                }) =>
            {
                FilterKind::Comparison
            }
            _ => FilterKind::Standard,
        }
    }

    pub fn matches(&self, row: &Row) -> bool {
        self.matches_with_changes(row, None)
    }

    pub fn matches_with_changes(&self, row: &Row, changes: Option<&[Change; 2]>) -> bool {
        self.matches_in(row, changes, Limits::default())
    }

    pub fn matches_in(&self, row: &Row, changes: Option<&[Change; 2]>, limits: Limits) -> bool {
        match self {
            Self::Plain(text, digits) => plain_match(row, text, *digits),
            Self::Executable(name) => row.search == *name,
            Self::Rules(rules) => rules.iter().all(|r| r.matches(row, changes, limits)),
            Self::Invalid | Self::File(..) => false,
        }
    }
}

impl<'a> Rule<'a> {
    fn parse(token: &'a str) -> Option<Self> {
        if token == "is:alert" {
            return Some(Self::Alert);
        }
        if token == "is:pinned" {
            return Some(Self::Pinned);
        }
        if token == "is:new" {
            return Some(Self::New);
        }
        if token == "is:hung" {
            return Some(Self::Hung);
        }
        let Some(index) = token.find([':', '<', '>']) else {
            return Some(Self::Name(token));
        };
        let (key, tail) = token.split_at(index);
        let field = match key {
            "cpu" => Field::Cpu,
            "peak" => Field::Peak,
            "mem" => Field::Memory,
            "private" => Field::Private,
            "ramdelta" => Field::RamDelta,
            "privatedelta" => Field::PrivateDelta,
            "threads" => Field::Threads,
            "handles" => Field::Handles,
            "pid" => Field::Pid,
            "parent" => Field::Parent,
            "session" => Field::Session,
            "age" => Field::Age,
            _ => return None,
        };
        let (op, value) = match tail.as_bytes() {
            [b':', ..] => (Op::Equal, &tail[1..]),
            [b'>', b'=', ..] => (Op::AtLeast, &tail[2..]),
            [b'<', b'=', ..] => (Op::AtMost, &tail[2..]),
            [b'>', ..] => (Op::Greater, &tail[1..]),
            [b'<', ..] => (Op::Less, &tail[1..]),
            _ => return None,
        };
        let threshold = match field {
            Field::Age => {
                let (number, multiplier) = match value.as_bytes().last() {
                    Some(b's') => (&value[..value.len() - 1], 1),
                    Some(b'm') => (&value[..value.len() - 1], 60),
                    Some(b'h') => (&value[..value.len() - 1], 3600),
                    Some(b'd') => (&value[..value.len() - 1], 86400),
                    _ => (value, 1),
                };
                if !number.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                f64::from(number.parse::<u32>().ok()?.checked_mul(multiplier)?)
            }
            Field::Cpu | Field::Peak => {
                let v = decimal(value.strip_suffix('%').unwrap_or(value))?;
                if v > 100. {
                    return None;
                }
                v
            }
            Field::Memory | Field::Private => memory_threshold(value)?,
            Field::RamDelta | Field::PrivateDelta => {
                if let Some(n) = value.strip_prefix('-') {
                    -memory_threshold(n)?
                } else {
                    memory_threshold(value.strip_prefix('+').unwrap_or(value))?
                }
            }
            _ => {
                if !value.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                f64::from(value.parse::<u32>().ok()?)
            }
        };
        Some(Self::Reading(field, op, threshold))
    }

    fn matches(&self, row: &Row, changes: Option<&[Change; 2]>, limits: Limits) -> bool {
        let (field, op, limit) = match *self {
            Self::Hung => return row.hung,
            Self::New => return changes.is_some_and(|pair| pair[0] == Change::New),
            Self::Pinned => return row.pinned,
            Self::Alert => return limits.matches(row),
            Self::Name(s) => return row.search.contains(s),
            Self::Reading(field, op, limit) => (field, op, limit),
        };
        let current = match field {
            Field::Age => row.age.map(f64::from),
            Field::Cpu => row.cpu,
            Field::Peak => row.peak,
            Field::Memory => row.memory.map(|bytes| bytes as f64),
            Field::RamDelta => changes.and_then(|pair| pair[0].bytes()).map(|n| n as f64),
            Field::PrivateDelta => changes.and_then(|pair| pair[1].bytes()).map(|n| n as f64),
            Field::Private => row.details.map(|d| d.private_bytes as f64),
            Field::Handles => row.details.map(|d| f64::from(d.handles)),
            Field::Threads => Some(f64::from(row.threads)),
            Field::Session => row.details.map(|d| f64::from(d.session)),
            Field::Pid => Some(f64::from(row.key.pid)),
            Field::Parent => Some(f64::from(row.parent)),
        };
        current.is_some_and(|v| match op {
            Op::Equal => v == limit,
            Op::Less => v < limit,
            Op::AtMost => v <= limit,
            Op::Greater => v > limit,
            Op::AtLeast => v >= limit,
        })
    }
}

fn memory_threshold(value: &str) -> Option<f64> {
    let (number, factor) = if let Some(n) = value.strip_suffix("gib") {
        (n, 1073741824.)
    } else if let Some(n) = value.strip_suffix("kib") {
        (n, 1024.)
    } else if let Some(n) = value.strip_suffix("mib") {
        (n, 1048576.)
    } else if let Some(n) = value.strip_suffix('b') {
        (n, 1.)
    } else {
        (value, 1048576.)
    };
    Some(decimal(number)? * factor)
}

// Bounded decimal thresholds avoid floating-point special values, scientific
// notation and the overhead of a general-purpose float parser.
fn decimal(s: &str) -> Option<f64> {
    let (whole, fraction) = match s.split_once('.') {
        Some((a, b)) if !b.is_empty() && b.len() <= 3 => (a, b),
        Some(_) => return None,
        None => (s, ""),
    };
    if !whole
        .bytes()
        .chain(fraction.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let base = f64::from(whole.parse::<u32>().ok()?);
    if fraction.is_empty() {
        return Some(base);
    }
    Some(base + f64::from(fraction.parse::<u32>().ok()?) / [1., 10., 100., 1000.][fraction.len()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Details, Key};

    #[test]
    fn exact_executable_includes_spaces_and_excludes_similar_names() {
        let r = Row {
            search: "my app.exe".into(),
            ..Default::default()
        };
        assert!(Query::parse("exe:my app.exe").matches(&r));
        assert!(!Query::parse("exe:app.exe").matches(&r));
        assert!(!Query::parse("exe:").matches(&r));
    }
    #[test]
    fn age_rules_combine_units_and_unknown_ages_never_match() {
        let mut r = Row {
            age: Some(300),
            search: "sample.exe".into(),
            ..Default::default()
        };
        for q in [
            "age:300",
            "age:5m",
            "age>=300s age<1h sample",
            "age<1d age>4m",
        ] {
            assert!(Query::parse(q).matches(&r), "{q}");
        }
        assert!(!Query::parse("age<5m").matches(&r));
        r.age = Some(0);
        assert!(Query::parse("age:0s").matches(&r));
        r.age = None;
        assert!(!Query::parse("age<5m").matches(&r));
        for q in [
            "age:",
            "age>m",
            "age<+4",
            "age:-1s",
            "age<2ms",
            "age:1.5h",
            "age:50000d",
        ] {
            assert!(matches!(Query::parse(q), Query::Invalid), "{q}");
        }
    }

    #[test]
    fn memory_changes_use_signed_raw_bytes_and_require_a_known_difference() {
        let row = Row {
            search: "helper.exe".into(),
            ..Default::default()
        };
        let changes = [Change::Bytes(-524288), Change::Bytes(10 * 1048576 - 1)];
        for q in [
            "ramdelta:-512kib",
            "ramdelta<=-0.5mib helper privatedelta>+9",
            "privatedelta<10mib",
            "ramdelta:-524288b",
            "privatedelta>=0.001gib",
        ] {
            let query = Query::parse(q);
            assert_eq!(query.kind(), FilterKind::Comparison, "{q}");
            assert!(query.matches_with_changes(&row, Some(&changes)), "{q}");
            assert!(!query.matches(&row), "{q}");
        }
        for q in ["ramdelta:0", "privatedelta>=10mib", "ramdelta>0", "is:new"] {
            assert!(
                !Query::parse(q).matches_with_changes(&row, Some(&changes)),
                "{q}"
            );
        }
        for change in [Change::Missing, Change::New] {
            for q in ["ramdelta<=0", "privatedelta:0", "privatedelta>=-1"] {
                assert!(
                    !Query::parse(q).matches_with_changes(&row, Some(&[change; 2])),
                    "{q}"
                );
            }
        }
        for q in [
            "ramdelta:+",
            "ramdelta:--1",
            "ramdelta>-+1",
            "privatedelta:1mb",
            "ramdelta>1.0001",
            "private>-2",
            "mem:+1",
            "is:newx",
            "ramdelta>1 cpu>",
        ] {
            assert_eq!(Query::parse(q).kind(), FilterKind::Invalid, "{q}");
        }
        assert_eq!(
            Query::parse("exe:ramdelta>1.exe").kind(),
            FilterKind::Standard
        );
    }

    #[test]
    fn only_observed_hangs_match() {
        let q = Query::parse("is:hung helper");
        let mut row = Row {
            search: "helper.exe".into(),
            ..Default::default()
        };
        assert!(!q.matches(&row));
        row.hung = true;
        assert!(q.matches(&row));
        assert!(!Query::parse("is:hung other").matches(&row));
    }
    #[test]
    fn comparisons_use_raw_values_and_binary_memory_units() {
        let row = Row {
            key: Key { pid: 123, born: 2 },
            parent: 11,
            search: "app helper.exe".into(),
            threads: 42,
            memory: Some(512 << 20),
            cpu: Some(2.75),
            peak: Some(10.01),
            details: Some(Details {
                handles: 140,
                session: 3,
                private_bytes: 1 << 30,
            }),
            ..Default::default()
        };
        for text in [
            "app cpu>=2.75% peak>10",
            "private:1gib mem:0.5gib",
            "mem>=512 mem<=512mib",
            "threads:42 handles<141 session:3",
            "pid:123 parent:11 helper",
            "cpu<2.8",
        ] {
            assert!(Query::parse(text).matches(&row), "{text}");
        }
        for text in [
            "app cpu>2.75",
            "peak<10.01",
            "mem>512",
            "private<1024mib",
            "threads:41",
            "handles>=141",
            "parent:1",
            "pid:12",
            "other cpu>=1",
        ] {
            assert!(!Query::parse(text).matches(&row), "{text}");
        }
    }

    #[test]
    fn missing_readings_never_match_zero_and_invalid_rules_fail_closed() {
        let row = Row::default();
        for text in [
            "mem<1",
            "cpu:0",
            "private<=1",
            "peak<1",
            "session:0",
            "handles:0",
        ] {
            assert!(!Query::parse(text).matches(&row), "{text}");
        }
        for text in [
            "cpu>",
            "cpu>101",
            "cpu>nan",
            "cpu>=-1",
            "cpu>1.2.3",
            "mem>2x",
            "pid:4294967296",
            "pid:2.5",
            "cpu>1% foo:2",
            "peak:0.",
            "threads>=1%",
        ] {
            assert!(matches!(Query::parse(text), Query::Invalid), "{text}");
        }
    }
}
