use std::mem;
use std::time::{Duration, Instant};

const LIMIT: usize = 200;
const TYPING_PAUSE: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct History<T> {
    undo: Vec<T>,
    redo: Vec<T>,
    last_typing: Option<Instant>,
}

impl<T: PartialEq> History<T> {
    pub fn record(&mut self, before: T) {
        self.last_typing = None;
        self.redo.clear();
        self.undo.push(before);
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
    }

    pub fn record_typing(&mut self, before: T, now: Instant) {
        let still_typing = self
            .last_typing
            .is_some_and(|last| now.duration_since(last) < TYPING_PAUSE);
        if still_typing {
            self.redo.clear();
        } else {
            self.record(before);
        }
        self.last_typing = Some(now);
    }

    pub fn undo(&mut self, current: &mut T) -> bool {
        self.last_typing = None;
        step(&mut self.undo, &mut self.redo, current)
    }

    pub fn redo(&mut self, current: &mut T) -> bool {
        self.last_typing = None;
        step(&mut self.redo, &mut self.undo, current)
    }

    pub fn can_undo(&self, current: &T) -> bool {
        self.undo.iter().any(|version| version != current)
    }

    pub fn can_redo(&self, current: &T) -> bool {
        self.redo.iter().any(|version| version != current)
    }

    pub fn clear(&mut self) {
        self.last_typing = None;
        self.undo.clear();
        self.redo.clear();
    }
}

fn step<T: PartialEq>(from: &mut Vec<T>, to: &mut Vec<T>, current: &mut T) -> bool {
    while let Some(version) = from.pop() {
        if version != *current {
            to.push(mem::replace(current, version));
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::Lyrics;
    use std::time::Duration;

    #[test]
    fn undo_and_redo_walk_through_the_versions() {
        let mut history = History::default();
        let mut text = String::from("one");
        history.record(text.clone());
        text.push_str(" two");
        history.record(text.clone());
        text.push_str(" three");

        assert!(history.undo(&mut text));
        assert_eq!(text, "one two");
        assert!(history.undo(&mut text));
        assert_eq!(text, "one");
        assert!(!history.undo(&mut text));

        assert!(history.redo(&mut text));
        assert_eq!(text, "one two");
        assert!(history.redo(&mut text));
        assert_eq!(text, "one two three");
        assert!(!history.redo(&mut text));
    }

    #[test]
    fn tells_whether_there_is_anything_to_undo_or_redo() {
        let mut history = History::default();
        let mut number = 1;
        assert!(!history.can_undo(&number));
        history.record(number);
        number = 2;
        assert!(history.can_undo(&number));
        assert!(!history.can_redo(&number));
        history.undo(&mut number);
        assert!(!history.can_undo(&number));
        assert!(history.can_redo(&number));
    }

    #[test]
    fn a_version_equal_to_the_current_one_is_nothing_to_undo() {
        let mut history = History::default();
        let number = 1;
        history.record(number);
        assert!(!history.can_undo(&number));
    }

    #[test]
    fn typing_without_a_pause_is_undone_in_one_step() {
        let mut history = History::default();
        let start = Instant::now();
        let mut text = String::new();
        for (letter, millis) in [("a", 0), ("b", 300), ("c", 600)] {
            history.record_typing(text.clone(), start + Duration::from_millis(millis));
            text.push_str(letter);
        }
        assert!(history.undo(&mut text));
        assert_eq!(text, "");
    }

    #[test]
    fn typing_after_a_pause_is_a_new_step() {
        let mut history = History::default();
        let start = Instant::now();
        let mut text = String::new();
        history.record_typing(text.clone(), start);
        text.push('a');
        history.record_typing(text.clone(), start + TYPING_PAUSE);
        text.push('b');
        assert!(history.undo(&mut text));
        assert_eq!(text, "a");
    }

    #[test]
    fn typing_after_another_change_is_a_new_step() {
        let mut history = History::default();
        let start = Instant::now();
        let mut text = String::new();
        history.record_typing(text.clone(), start);
        text.push('a');
        history.record(text.clone());
        text.push('!');
        history.record_typing(text.clone(), start + Duration::from_millis(100));
        text.push('b');
        assert!(history.undo(&mut text));
        assert_eq!(text, "a!");
    }

    #[test]
    fn typing_after_an_undo_is_a_new_step() {
        let mut history = History::default();
        let start = Instant::now();
        let mut text = String::from("a");
        history.record_typing(String::new(), start);
        history.undo(&mut text);
        history.record_typing(text.clone(), start + Duration::from_millis(100));
        text.push('b');
        assert!(history.undo(&mut text));
        assert_eq!(text, "");
        assert!(!history.can_undo(&text));
    }

    #[test]
    fn a_new_change_forgets_what_could_be_redone() {
        let mut history = History::default();
        let mut number = 1;
        history.record(number);
        number = 2;
        history.undo(&mut number);
        history.record(number);
        number = 3;
        assert!(!history.redo(&mut number));
        assert!(history.undo(&mut number));
        assert_eq!(number, 1);
    }

    #[test]
    fn versions_equal_to_the_current_one_are_skipped() {
        let mut history = History::default();
        let mut number = 1;
        history.record(number);
        number = 2;
        history.record(number);
        assert!(history.undo(&mut number));
        assert_eq!(number, 1);
    }

    #[test]
    fn only_the_newest_versions_are_kept() {
        let mut history = History::default();
        let mut number = 0;
        for next in 1..=LIMIT + 10 {
            history.record(number);
            number = next;
        }
        while history.undo(&mut number) {}
        assert_eq!(number, 10);
    }

    #[test]
    fn clearing_forgets_everything() {
        let mut history = History::default();
        let mut number = 1;
        history.record(number);
        number = 2;
        history.clear();
        assert!(!history.undo(&mut number));
        assert_eq!(number, 2);
    }

    #[test]
    fn undoes_a_stamp_in_the_lyrics() {
        let mut history = History::default();
        let mut lyrics = Lyrics::from_text("One\nTwo");
        history.record(lyrics.clone());
        lyrics.stamp_next(Duration::from_secs(5));
        assert!(history.undo(&mut lyrics));
        assert_eq!(lyrics.lines[0].time, None);
        assert_eq!(lyrics.next(), 0);
    }
}
