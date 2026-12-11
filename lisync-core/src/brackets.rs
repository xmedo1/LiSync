pub fn is_section_label(line: &str) -> bool {
    let Some(inside) = line
        .trim()
        .strip_prefix('[')
        .and_then(|line| line.strip_suffix(']'))
    else {
        return false;
    };
    !inside.contains(['[', ']'])
}

pub fn has_brackets(line: &str) -> bool {
    line.contains(['[', ']'])
}

pub fn remove_section_labels(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines() {
        if !is_section_label(line) {
            lines.push(line);
        } else if lines.last().is_some_and(|last| !last.trim().is_empty()) {
            lines.push("");
        }
    }
    lines.join("\n")
}

pub fn to_parentheses(text: &str) -> String {
    text.replace('[', "(").replace(']', ")")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_section_labels() {
        assert!(is_section_label("[Chorus]"));
        assert!(is_section_label("  [Verse 2: Someone & Guest]  "));
        assert!(!is_section_label("[x2] Hold on"));
        assert!(!is_section_label("Hold on [x2]"));
        assert!(!is_section_label("[a] and [b]"));
        assert!(!is_section_label("Hold on"));
        assert!(!is_section_label("["));
    }

    #[test]
    fn finds_brackets_anywhere() {
        assert!(has_brackets("Two [x2]"));
        assert!(has_brackets("odd ] one"));
        assert!(!has_brackets("Two (x2)"));
    }

    #[test]
    fn a_removed_label_leaves_one_empty_line_between_verses() {
        let text = "One\n[Chorus]\nTwo [x2]";
        assert_eq!(remove_section_labels(text), "One\n\nTwo [x2]");
        let text = "[Intro]\nOne\n\n[Chorus]\nTwo";
        assert_eq!(remove_section_labels(text), "One\n\nTwo");
    }

    #[test]
    fn brackets_become_parentheses() {
        assert_eq!(to_parentheses("[Chorus]\nTwo [x2]"), "(Chorus)\nTwo (x2)");
    }
}
