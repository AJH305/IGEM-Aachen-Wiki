use regex::Regex;
use std::time::Duration;

pub(crate) trait StrExtensions {
    fn capitalize_first_letter(&self) -> String;

    fn is_valid_path(&self) -> bool;

    fn to_duration(&self) -> Option<Duration>;

    fn to_year(&self) -> Option<u32>;

    fn is_aspect_ratio(&self) -> bool;
}

impl StrExtensions for &str {
    fn capitalize_first_letter(&self) -> String {
        let mut c = self.chars();
        match c.next() {
            None => String::new(),
            Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        }
    }

    fn is_valid_path(&self) -> bool {
        let re = Regex::new(r"^(/|((/[a-z0-9]+(-[a-z0-9]+)*)+))$").unwrap();
        re.is_match(self)
    }

    fn to_duration(&self) -> Option<Duration> {
        let re = Regex::new(r"^(\d+)([a-z]+)$").unwrap();

        if let Some(captures) = re.captures(self) {
            let num_str = &captures[1];
            let unit = &captures[2];

            if let Ok(value) = num_str.parse::<u64>() {
                return match unit {
                    "ns" => Some(Duration::from_nanos(value)),
                    "us" => Some(Duration::from_micros(value)),
                    "ms" => Some(Duration::from_millis(value)),
                    "s" => Some(Duration::from_secs(value)),
                    "m" => Some(Duration::from_secs(value * 60)),
                    "h" => Some(Duration::from_secs(value * 3600)),
                    "d" => Some(Duration::from_secs(value * 86400)),
                    _ => None,
                };
            }
        }

        None
    }

    fn to_year(&self) -> Option<u32> {
        let re = Regex::new(r"(\d{4})").unwrap();

        if let Some(captures) = re.captures(self) {
            if let Some(year_match) = captures.get(1) {
                return year_match.as_str().parse::<u32>().ok();
            }
        }

        None
    }

    fn is_aspect_ratio(&self) -> bool {
        Regex::new(r"^\s*\d+\s*/\s*\d+\s*$").unwrap().is_match(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("", "")]
    #[case(" ", " ")]
    #[case("h", "H")]
    #[case("hello", "Hello")]
    #[case("heLLo", "HeLLo")]
    fn test_capitalize_first_letter(#[case] string: &str, #[case] expected: &str) {
        assert_eq!(expected, string.capitalize_first_letter());
    }

    #[rstest]
    #[case("", false)]
    #[case(" ", false)]
    #[case("/", true)]
    #[case("/foo-bar/bar-foo", true)]
    #[case("/foo/bar-foo/bar", true)]
    #[case("//team-name", false)]
    #[case("/-foo/bar", false)]
    fn test_is_valid_path(#[case] path: &str, #[case] is_valid: bool) {
        assert_eq!(is_valid, path.is_valid_path());
    }

    #[rstest]
    #[case("", None)]
    #[case("42ns", Some(Duration::from_nanos(42)))]
    #[case("100us", Some(Duration::from_micros(100)))]
    #[case("250ms", Some(Duration::from_millis(250)))]
    #[case("3s", Some(Duration::from_secs(3)))]
    #[case("5m", Some(Duration::from_secs(300)))]
    #[case("2h", Some(Duration::from_secs(7200)))]
    #[case("1d", Some(Duration::from_secs(86400)))]
    #[case("10x", None)]
    #[case("abc", None)]
    #[case("12", None)]
    fn test_to_duration(#[case] input: &str, #[case] expected: Option<Duration>) {
        assert_eq!(expected, input.to_duration());
    }

    #[rstest]
    #[case("", None)]
    #[case("June 6, 1995", Some(1995))]
    #[case("1998-09-01", Some(1998))]
    #[case("2000", Some(2000))]
    #[case("99", None)]
    fn test_to_year(#[case] input: &str, #[case] expected: Option<u32>) {
        assert_eq!(expected, input.to_year());
    }

    #[rstest]
    #[case("", false)]
    #[case(" ", false)]
    #[case("/", false)]
    #[case("16/9", true)]
    #[case("  16 / 9  ", true)]
    #[case("4/3", true)]
    fn test_is_aspect_ratio(#[case] aspect_ratio: &str, #[case] is_valid: bool) {
        assert_eq!(is_valid, aspect_ratio.is_aspect_ratio());
    }
}
