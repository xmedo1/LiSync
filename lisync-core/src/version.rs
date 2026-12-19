pub fn is_newer(tag: &str, current: &str) -> bool {
    match (parse(tag), parse(current)) {
        (Some(tag), Some(current)) => tag > current,
        _ => false,
    }
}

fn parse(version: &str) -> Option<(u64, u64, u64)> {
    let version = version.trim().trim_start_matches('v');
    let mut numbers = version.split('.').map(|part| part.parse::<u64>().ok());
    let major = numbers.next()??;
    let minor = numbers.next()??;
    let patch = numbers.next()??;
    if numbers.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_number_is_newer() {
        assert!(is_newer("v1.2.0", "1.1.0"));
        assert!(is_newer("v1.1.1", "1.1.0"));
        assert!(is_newer("v2.0.0", "1.9.9"));
    }

    #[test]
    fn the_same_or_a_lower_number_is_not() {
        assert!(!is_newer("v1.1.0", "1.1.0"));
        assert!(!is_newer("v1.0.9", "1.1.0"));
    }

    #[test]
    fn parts_are_compared_as_numbers() {
        assert!(is_newer("v1.10.0", "1.9.0"));
    }

    #[test]
    fn a_tag_that_isnt_a_version_is_never_newer() {
        assert!(!is_newer("nightly", "1.1.0"));
        assert!(!is_newer("v1.2", "1.1.0"));
        assert!(!is_newer("v1.2.0-beta", "1.1.0"));
    }
}
