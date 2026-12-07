use jiff::fmt::{
    StdFmtWrite,
    friendly::{SpanParser, SpanPrinter},
};
use std::{fmt, time::Duration};

/// `Duration` wrapper with Display impl in a human/friendly format.
pub struct HumanDuration(pub Duration);

impl fmt::Display for HumanDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        SpanPrinter::new()
            .print_unsigned_duration(&self.0, StdFmtWrite(f))
            .map_err(|_| fmt::Error)
    }
}

pub fn parse_duration(s: &str) -> Result<Duration, jiff::Error> {
    SpanParser::new().parse_unsigned_duration(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_duration_display() {
        assert_eq!(
            format!("{}", HumanDuration(Duration::from_secs(90))),
            "1m 30s"
        );
    }

    #[test]
    fn parse_duration_ok() {
        assert_eq!(parse_duration("2m").unwrap(), Duration::from_secs(120));
    }
}
