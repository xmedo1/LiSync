use std::fs;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use similar::{Algorithm, capture_diff_slices};

use crate::error::{Error, Result};
use crate::settings::HeaderTags;
use crate::text_file;

const REWIND: Duration = Duration::from_secs(3);

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub text: String,
    pub time: Option<Duration>,
    pub edited: bool,
}

impl Line {
    pub fn is_break(&self) -> bool {
        self.text.is_empty()
    }

    fn change_text(&mut self, text: &str) {
        let text = text.trim();
        if text != self.text {
            self.edited |= self.time.is_some();
            self.text = text.to_string();
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub lyricist: String,
    pub synced_by: String,
}

#[derive(Clone, Default)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    next: usize,
    details: Details,
}

impl PartialEq for Lyrics {
    fn eq(&self, other: &Self) -> bool {
        self.lines == other.lines && self.details == other.details
    }
}

impl Lyrics {
    pub fn from_text(text: &str) -> Lyrics {
        let mut lines: Vec<Line> = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() && lines.last().is_none_or(Line::is_break) {
                continue;
            }
            lines.push(Line {
                text: line.to_string(),
                time: None,
                edited: false,
            });
        }
        if lines.last().is_some_and(Line::is_break) {
            lines.pop();
        }
        Lyrics {
            lines,
            ..Lyrics::default()
        }
    }

    pub fn from_lrc(text: &str) -> Lyrics {
        let mut lines: Vec<Line> = Vec::new();
        let mut details = Details::default();
        let mut offset = 0;
        let mut sung_again = false;
        for raw in text.lines() {
            let (times, text) = split_times(raw.trim());
            let text = remove_word_times(text);
            if times.is_empty() {
                if let Some((key, value)) = tag(&text) {
                    read_tag(&key, value, &mut details, &mut offset);
                    continue;
                }
                if text.is_empty() && lines.last().is_none_or(Line::is_break) {
                    continue;
                }
                lines.push(Line {
                    text,
                    time: None,
                    edited: false,
                });
            } else {
                sung_again |= times.len() > 1;
                for time in times {
                    lines.push(Line {
                        text: text.clone(),
                        time: Some(time),
                        edited: false,
                    });
                }
            }
        }
        while lines
            .last()
            .is_some_and(|line| line.is_break() && line.time.is_none())
        {
            lines.pop();
        }
        if sung_again {
            lines.sort_by_key(|line| line.time.unwrap_or(Duration::MAX));
        }
        for line in &mut lines {
            line.time = line.time.map(|time| shift(time, offset));
        }
        let next = lines
            .iter()
            .position(|line| line.time.is_none())
            .unwrap_or(lines.len());
        Lyrics {
            lines,
            next,
            details,
        }
    }

    pub fn from_parts(lines: Vec<Line>, details: Details, next: usize) -> Lyrics {
        let mut lyrics = Lyrics {
            lines,
            ..Lyrics::default()
        };
        lyrics.set_details(details);
        lyrics.set_next(next);
        lyrics
    }

    pub fn load(path: &Path) -> Result<Lyrics> {
        let text = fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let is_lrc = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lrc"));
        if is_lrc {
            Ok(Lyrics::from_lrc(text))
        } else {
            Ok(Lyrics::from_text(text))
        }
    }

    pub fn next(&self) -> usize {
        self.next
    }

    pub fn stamp_next(&mut self, time: Duration) -> bool {
        match self.lines.get_mut(self.next) {
            Some(line) => {
                line.time = Some(time);
                line.edited = false;
                self.next += 1;
                true
            }
            None => false,
        }
    }

    pub fn unstamp(&mut self) -> Option<Duration> {
        let index = self.next.checked_sub(1)?;
        self.next = index;
        self.lines[index].edited = false;
        let time = self.lines[index].time.take()?;
        Some(time.saturating_sub(REWIND))
    }

    pub fn move_next(&mut self, forward: bool) {
        if !forward {
            self.next = self.next.saturating_sub(1);
        } else if self.next < self.lines.len() {
            self.next += 1;
        }
    }

    pub fn set_next(&mut self, index: usize) {
        self.next = index.min(self.lines.len());
    }

    pub fn nudge(&mut self, index: usize, later: bool, step: Duration) {
        if let Some(line) = self.lines.get_mut(index)
            && let Some(time) = line.time
        {
            line.time = Some(nudged(time, later, step));
            line.edited = false;
        }
    }

    pub fn shift_from(&mut self, index: usize, later: bool, step: Duration) {
        for line in self.lines.iter_mut().skip(index) {
            if let Some(time) = line.time {
                line.time = Some(nudged(time, later, step));
            }
        }
    }

    pub fn set_time(&mut self, index: usize, time: Duration) {
        if self.lines.get(index).and_then(|line| line.time).is_none() {
            return;
        }

        let mut earliest = Duration::ZERO;
        for line in self.lines[..index].iter().rev() {
            if let Some(line_time) = line.time {
                earliest = line_time;
                break;
            }
        }

        let mut latest = Duration::MAX;
        for line in &self.lines[index + 1..] {
            if let Some(line_time) = line.time {
                latest = line_time;
                break;
            }
        }

        self.lines[index].time = Some(time.max(earliest).min(latest));
        self.lines[index].edited = false;
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.next = 0;
    }

    pub fn set_text(&mut self, text: &str) {
        let mut lines = Lyrics::from_text(text).lines;
        let old_texts: Vec<&str> = self.lines.iter().map(|line| line.text.as_str()).collect();
        let new_texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        let changes = capture_diff_slices(Algorithm::Myers, &old_texts, &new_texts);

        let mut next = None;
        for change in changes {
            for (old, new) in change.old_range().zip(change.new_range()) {
                let old_line = &self.lines[old];
                let changed = old_line.time.is_some() && old_line.text != lines[new].text;
                lines[new].time = old_line.time;
                lines[new].edited = old_line.edited || changed;
                if old == self.next {
                    next = Some(new);
                }
            }
        }

        self.next = match next {
            Some(next) => next,
            None => lines
                .iter()
                .position(|line| line.time.is_none())
                .unwrap_or(lines.len()),
        };
        self.lines = lines;
    }

    pub fn remove_breaks(&mut self) {
        let breaks_before_next = self.lines[..self.next]
            .iter()
            .filter(|line| line.is_break())
            .count();
        self.lines.retain(|line| !line.is_break());
        self.next -= breaks_before_next;
    }

    pub fn edit_line(&mut self, index: usize, text: &str) {
        if let Some(line) = self.lines.get_mut(index) {
            line.change_text(text);
        }
    }

    pub fn insert_line(&mut self, index: usize) {
        let index = index.min(self.lines.len());
        let line = Line {
            text: String::new(),
            time: None,
            edited: false,
        };
        self.lines.insert(index, line);
        self.next = index;
    }

    pub fn delete_line(&mut self, index: usize) {
        if index >= self.lines.len() {
            return;
        }
        self.lines.remove(index);
        if index < self.next {
            self.next -= 1;
        }
        self.next = self.next.min(self.lines.len());
    }

    pub fn split_line(&mut self, index: usize, first: &str, second: &str) {
        if index >= self.lines.len() {
            return;
        }
        if first.trim().is_empty() || second.trim().is_empty() {
            self.edit_line(index, &format!("{first}{second}"));
            return;
        }
        self.lines[index].change_text(first);
        let line = Line {
            text: second.trim().to_string(),
            time: None,
            edited: false,
        };
        self.lines.insert(index + 1, line);
        if index < self.next {
            self.next += 1;
        }
    }

    pub fn join_with_next(&mut self, index: usize) {
        if index + 1 >= self.lines.len() {
            return;
        }
        let next = self.lines.remove(index + 1);
        let line = &mut self.lines[index];
        line.time = line.time.or(next.time);
        line.change_text(&format!("{} {}", line.text, next.text));
        if index < self.next {
            self.next -= 1;
        }
    }

    pub fn line_at(&self, time: Duration) -> Option<usize> {
        let mut current = None;
        for (index, line) in self.lines.iter().enumerate() {
            if let Some(line_time) = line.time
                && line_time <= time
            {
                current = Some(index);
            }
        }
        current
    }

    pub fn lines_without_time(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.time.is_none() && !line.is_break())
            .count()
    }

    pub fn lines_out_of_order(&self) -> usize {
        let mut count = 0;
        let mut previous = None;
        for time in self.lines.iter().filter_map(|line| line.time) {
            if previous.is_some_and(|previous| time < previous) {
                count += 1;
            }
            previous = Some(time);
        }
        count
    }

    pub fn details(&self) -> &Details {
        &self.details
    }

    pub fn set_details(&mut self, details: Details) {
        self.details = Details {
            title: detail_text(&details.title),
            artist: detail_text(&details.artist),
            album: detail_text(&details.album),
            lyricist: detail_text(&details.lyricist),
            synced_by: detail_text(&details.synced_by),
        };
    }

    pub fn fill_details(&mut self, from: &Details) {
        let current = &self.details;
        let details = Details {
            title: song_detail(&current.title, "", &from.title),
            artist: song_detail(&current.artist, "", &from.artist),
            album: song_detail(&current.album, "", &from.album),
            lyricist: song_detail(&current.lyricist, "", &from.lyricist),
            synced_by: song_detail(&current.synced_by, "", &from.synced_by),
        };
        self.set_details(details);
    }

    pub fn replace_song_details(&mut self, previous: &Details, new: &Details) {
        let synced_by = song_detail(&self.details.synced_by, &previous.synced_by, &new.synced_by);
        self.set_details(Details {
            synced_by,
            ..new.clone()
        });
    }

    pub fn to_lrc(&self) -> String {
        self.to_lrc_with(&HeaderTags::default(), None)
    }

    pub fn to_lrc_with(&self, tags: &HeaderTags, length: Option<Duration>) -> String {
        let mut lrc = self.lrc_header(tags, length);
        for line in &self.lines {
            if let Some(time) = line.time {
                lrc.push_str(&format!("[{}]{}\n", format_time(time), line.text));
            }
        }
        lrc
    }

    pub fn lrc_header(&self, tags: &HeaderTags, length: Option<Duration>) -> String {
        let mut header = String::new();
        if !tags.enabled {
            return header;
        }
        let details = [
            ("ti", tags.title, &self.details.title),
            ("ar", tags.artist, &self.details.artist),
            ("al", tags.album, &self.details.album),
            ("au", tags.lyricist, &self.details.lyricist),
            ("by", tags.synced_by, &self.details.synced_by),
        ];
        for (key, wanted, value) in details {
            if wanted && !value.is_empty() {
                header.push_str(&format!("[{key}:{value}]\n"));
            }
        }
        if tags.length
            && let Some(length) = length
        {
            header.push_str(&format!("[length:{}]\n", format_time(length)));
        }
        if tags.program {
            let version = env!("CARGO_PKG_VERSION");
            header.push_str(&format!("[re:LiSync]\n[ve:{version}]\n"));
        }
        header
    }

    pub fn save_lrc(&self, path: &Path, tags: &HeaderTags, length: Option<Duration>) -> Result<()> {
        text_file::save(path, &self.to_lrc_with(tags, length))
    }
}

fn nudged(time: Duration, later: bool, step: Duration) -> Duration {
    if later {
        time.saturating_add(step)
    } else {
        time.saturating_sub(step)
    }
}

fn detail_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn song_detail(current: &str, previous: &str, new: &str) -> String {
    if current.is_empty() || current == detail_text(previous) {
        new.to_string()
    } else {
        current.to_string()
    }
}

fn tag(line: &str) -> Option<(String, &str)> {
    let inside = line.strip_prefix('[')?.strip_suffix(']')?;
    let (key, value) = inside.split_once(':')?;
    let key = key.trim();
    if key.is_empty() || key.len() > 10 || !key.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((key.to_ascii_lowercase(), value))
}

fn read_tag(key: &str, value: &str, details: &mut Details, offset: &mut i64) {
    match key {
        "ar" => details.artist = detail_text(value),
        "ti" => details.title = detail_text(value),
        "al" => details.album = detail_text(value),
        "au" => details.lyricist = detail_text(value),
        "by" => details.synced_by = detail_text(value),
        "offset" => *offset = value.trim().parse::<i64>().unwrap_or(0).saturating_neg(),
        _ => {}
    }
}

fn shift(time: Duration, millis: i64) -> Duration {
    let by = Duration::from_millis(millis.unsigned_abs());
    if millis < 0 {
        time.saturating_sub(by)
    } else {
        time.saturating_add(by)
    }
}

fn remove_word_times(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('>') {
            Some(end) if parse_time(&after[..end]).is_some() => rest = &after[end + 1..],
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    detail_text(&out)
}

fn split_times(mut line: &str) -> (Vec<Duration>, &str) {
    let mut times = Vec::new();
    while let Some(rest) = line.strip_prefix('[')
        && let Some((tag, after)) = rest.split_once(']')
        && let Some(time) = parse_time(tag)
    {
        times.push(time);
        line = after.trim_start();
    }
    (times, line)
}

fn parse_time(tag: &str) -> Option<Duration> {
    let (minutes, rest) = tag.split_once(':')?;
    let (seconds, fraction) = rest.split_once(['.', ':']).unwrap_or((rest, ""));
    let minutes: u64 = minutes.parse().ok()?;
    let seconds: u64 = seconds.parse().ok()?;
    if seconds >= 60 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let millis = format!("{fraction:0<3}");
    let millis: u64 = millis.get(..3)?.parse().ok()?;
    let whole = minutes.checked_mul(60)?.checked_add(seconds)?;
    Duration::from_secs(whole).checked_add(Duration::from_millis(millis))
}

pub fn format_time(time: Duration) -> String {
    let seconds = time.as_secs();
    let hundredths = time.subsec_millis() / 10;
    format!("{:02}:{:02}.{hundredths:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lyrics: &Lyrics) -> Vec<&str> {
        let mut texts = Vec::new();
        for line in &lyrics.lines {
            texts.push(line.text.as_str());
        }
        texts
    }

    fn secs(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    const TENTH: Duration = Duration::from_millis(100);

    #[test]
    fn trims_lines() {
        let lyrics = Lyrics::from_text("  One  \n\tTwo\n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
    }

    #[test]
    fn empty_lines_between_verses_become_one_break() {
        let lyrics = Lyrics::from_text("One\n\nTwo\n\n \n\nThree");
        assert_eq!(texts(&lyrics), ["One", "", "Two", "", "Three"]);
        assert!(lyrics.lines[1].is_break());
    }

    #[test]
    fn empty_lines_at_the_start_and_end_are_left_out() {
        let lyrics = Lyrics::from_text("\n\nOne\nTwo\n\n\n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
    }

    #[test]
    fn reads_windows_line_endings() {
        let lyrics = Lyrics::from_text("One\r\nTwo\r\n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
    }

    #[test]
    fn empty_text_has_no_lines() {
        assert!(Lyrics::from_text("").lines.is_empty());
        assert!(Lyrics::from_text("\n  \n").lines.is_empty());
    }

    #[test]
    fn stamping_gives_the_next_line_its_time_and_moves_on() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        assert!(lyrics.stamp_next(secs(5)));
        assert_eq!(lyrics.lines[0].time, Some(secs(5)));
        assert_eq!(lyrics.lines[1].time, None);
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn stamping_past_the_end_changes_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        assert!(lyrics.stamp_next(secs(1)));
        assert!(!lyrics.stamp_next(secs(5)));
        assert_eq!(lyrics.lines[0].time, Some(secs(1)));
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn unstamping_takes_back_the_line_above_and_rewinds_before_it() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        assert_eq!(lyrics.unstamp(), Some(secs(7)));
        assert_eq!(lyrics.lines[0].time, Some(secs(5)));
        assert_eq!(lyrics.lines[1].time, None);
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn unstamping_near_the_start_rewinds_to_zero() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        assert_eq!(lyrics.unstamp(), Some(Duration::ZERO));
    }

    #[test]
    fn unstamping_at_the_first_line_does_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        assert_eq!(lyrics.unstamp(), None);
        assert_eq!(Lyrics::from_text("").unstamp(), None);
    }

    #[test]
    fn unstamping_a_line_without_a_time_moves_back_without_rewinding() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.move_next(true);
        assert_eq!(lyrics.unstamp(), None);
        assert_eq!(lyrics.next(), 0);
    }

    #[test]
    fn moving_next_keeps_all_times_and_stamping_overwrites() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        lyrics.stamp_next(secs(15));
        lyrics.move_next(false);
        lyrics.move_next(false);
        assert_eq!(lyrics.next(), 1);
        assert!(lyrics.stamp_next(secs(11)));
        assert_eq!(lyrics.lines[0].time, Some(secs(5)));
        assert_eq!(lyrics.lines[1].time, Some(secs(11)));
        assert_eq!(lyrics.lines[2].time, Some(secs(15)));
        assert_eq!(lyrics.next(), 2);
    }

    #[test]
    fn moving_next_stops_at_both_ends() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.move_next(false);
        assert_eq!(lyrics.next(), 0);
        lyrics.move_next(true);
        lyrics.move_next(true);
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn moving_next_is_not_a_change() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        let before = lyrics.clone();
        lyrics.set_next(1);
        assert!(lyrics == before);
        lyrics.stamp_next(secs(1));
        assert!(lyrics != before);
    }

    #[test]
    fn any_line_can_be_made_next_and_its_time_stays() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.set_next(0);
        assert_eq!(lyrics.next(), 0);
        assert_eq!(lyrics.lines[0].time, Some(secs(1)));
        lyrics.set_next(99);
        assert_eq!(lyrics.next(), 3);
    }

    #[test]
    fn nudging_moves_a_time_by_a_tenth_of_a_second() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        lyrics.nudge(0, true, TENTH);
        lyrics.nudge(1, false, TENTH);
        assert_eq!(lyrics.lines[0].time, Some(Duration::from_millis(5_100)));
        assert_eq!(lyrics.lines[1].time, Some(Duration::from_millis(9_900)));
    }

    #[test]
    fn nudging_moves_by_the_step_given() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        lyrics.nudge(0, true, Duration::from_millis(50));
        lyrics.shift_from(0, false, secs(1));
        assert_eq!(
            times(&lyrics),
            [Some(Duration::from_millis(4_050)), Some(secs(9))]
        );
    }

    #[test]
    fn nudging_stops_at_zero() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(Duration::from_millis(50));
        lyrics.nudge(0, false, TENTH);
        assert_eq!(lyrics.lines[0].time, Some(Duration::ZERO));
    }

    #[test]
    fn nudging_a_line_without_a_time_changes_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.nudge(0, true, TENTH);
        lyrics.nudge(5, true, TENTH);
        assert_eq!(lyrics.lines[0].time, None);
    }

    #[test]
    fn shifting_moves_this_and_every_later_time() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree\nFour");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.move_next(true);
        lyrics.stamp_next(secs(4));
        lyrics.shift_from(1, true, TENTH);
        assert_eq!(
            times(&lyrics),
            [
                Some(secs(1)),
                Some(Duration::from_millis(2_100)),
                None,
                Some(Duration::from_millis(4_100))
            ]
        );
    }

    #[test]
    fn shifting_earlier_stops_at_zero() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(Duration::from_millis(50));
        lyrics.stamp_next(secs(1));
        lyrics.shift_from(0, false, TENTH);
        assert_eq!(
            times(&lyrics),
            [Some(Duration::ZERO), Some(Duration::from_millis(900))]
        );
    }

    #[test]
    fn shifting_past_the_end_changes_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        lyrics.shift_from(5, true, TENTH);
        assert_eq!(times(&lyrics), [Some(secs(1))]);
    }

    #[test]
    fn setting_a_time_moves_the_line() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        lyrics.stamp_next(secs(15));
        lyrics.set_time(1, secs(12));
        assert_eq!(lyrics.lines[1].time, Some(secs(12)));
    }

    #[test]
    fn setting_a_time_stops_at_the_synced_lines_around() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree\nFour");
        lyrics.stamp_next(secs(5));
        lyrics.stamp_next(secs(10));
        lyrics.move_next(true);
        lyrics.stamp_next(secs(15));
        lyrics.set_time(1, secs(2));
        assert_eq!(lyrics.lines[1].time, Some(secs(5)));
        lyrics.set_time(1, secs(20));
        assert_eq!(lyrics.lines[1].time, Some(secs(15)));
        lyrics.set_time(0, Duration::ZERO);
        assert_eq!(lyrics.lines[0].time, Some(Duration::ZERO));
    }

    #[test]
    fn setting_a_time_of_a_line_without_one_changes_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.set_time(0, secs(5));
        lyrics.set_time(5, secs(5));
        assert_eq!(lyrics.lines[0].time, None);
    }

    #[test]
    fn setting_a_time_between_lines_out_of_order_does_not_panic() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(20));
        lyrics.stamp_next(secs(10));
        lyrics.stamp_next(secs(15));
        lyrics.set_time(1, secs(12));
        assert_eq!(lyrics.lines[1].time, Some(secs(15)));
    }

    #[test]
    fn clearing_removes_every_line_but_keeps_the_details() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(secs(5));
        lyrics.set_details(Details {
            title: String::from("Song"),
            ..Details::default()
        });
        lyrics.clear();
        assert!(lyrics.lines.is_empty());
        assert_eq!(lyrics.next(), 0);
        assert_eq!(lyrics.details().title, "Song");
    }

    #[test]
    fn new_text_keeps_the_times_of_lines_that_stay() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.set_text("Zero\nOne\nTwo\nThree");
        assert_eq!(texts(&lyrics), ["Zero", "One", "Two", "Three"]);
        assert_eq!(times(&lyrics), [None, Some(secs(1)), Some(secs(2)), None]);
    }

    #[test]
    fn new_text_keeps_the_time_of_a_line_changed_in_place() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.set_text("One\nTwo, fixed\nThree");
        assert_eq!(times(&lyrics), [Some(secs(1)), Some(secs(2)), None]);
    }

    #[test]
    fn new_text_drops_the_times_of_removed_lines() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.set_text("Two\nThree");
        assert_eq!(times(&lyrics), [Some(secs(2)), None]);
    }

    #[test]
    fn new_text_keeps_the_next_line_where_it_is() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.set_text("New\nOne\nTwo\nThree");
        assert_eq!(lyrics.lines[lyrics.next()].text, "Two");
    }

    #[test]
    fn new_text_without_the_next_line_makes_the_first_line_without_a_time_next() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.set_text("One\nThree");
        assert_eq!(lyrics.lines[lyrics.next()].text, "Three");
    }

    #[test]
    fn removing_breaks_keeps_the_next_line() {
        let mut lyrics = Lyrics::from_text("One\n\nTwo\n\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.stamp_next(secs(3));
        lyrics.remove_breaks();
        assert_eq!(texts(&lyrics), ["One", "Two", "Three"]);
        assert_eq!(times(&lyrics), [Some(secs(1)), Some(secs(3)), None]);
        assert_eq!(lyrics.lines[lyrics.next()].text, "Three");
    }

    #[test]
    fn removing_breaks_with_the_next_line_on_a_break_moves_it_to_the_line_after() {
        let mut lyrics = Lyrics::from_text("One\n\nTwo");
        lyrics.stamp_next(secs(1));
        lyrics.remove_breaks();
        assert_eq!(lyrics.lines[lyrics.next()].text, "Two");
    }

    #[test]
    fn editing_a_synced_line_marks_it_edited() {
        let mut lyrics = Lyrics::from_text("Helo\nWorld");
        lyrics.stamp_next(secs(1));
        lyrics.edit_line(0, "  Hello ");
        lyrics.edit_line(1, "Earth");
        lyrics.edit_line(5, "Nothing");
        assert_eq!(texts(&lyrics), ["Hello", "Earth"]);
        assert_eq!(edited(&lyrics), [true, false]);
        assert_eq!(lyrics.lines[0].time, Some(secs(1)));
    }

    #[test]
    fn an_inserted_line_is_empty_and_next() {
        let mut lyrics = Lyrics::from_text("One\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.insert_line(1);
        lyrics.insert_line(99);
        assert_eq!(texts(&lyrics), ["One", "", "Three", ""]);
        assert_eq!(times(&lyrics), [Some(secs(1)), None, None, None]);
        assert_eq!(lyrics.next(), 3);
    }

    #[test]
    fn deleting_a_line_keeps_the_next_line() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.delete_line(0);
        assert_eq!(texts(&lyrics), ["Two", "Three"]);
        assert_eq!(lyrics.lines[lyrics.next()].text, "Three");
        lyrics.delete_line(1);
        lyrics.delete_line(5);
        assert_eq!(texts(&lyrics), ["Two"]);
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn splitting_keeps_the_time_on_the_first_part() {
        let mut lyrics = Lyrics::from_text("One two\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.split_line(0, "One ", "two");
        assert_eq!(texts(&lyrics), ["One", "two", "Three"]);
        assert_eq!(times(&lyrics), [Some(secs(1)), None, None]);
        assert_eq!(edited(&lyrics), [true, false, false]);
        assert_eq!(lyrics.lines[lyrics.next()].text, "Three");
    }

    #[test]
    fn splitting_at_an_end_only_saves_the_text() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.split_line(0, "One more", " ");
        assert_eq!(texts(&lyrics), ["One more"]);
    }

    #[test]
    fn joining_takes_the_first_time_there_is() {
        let mut lyrics = Lyrics::from_text("One\ntwo\nThree\nfour");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(2));
        lyrics.move_next(true);
        lyrics.stamp_next(secs(4));
        lyrics.join_with_next(0);
        lyrics.join_with_next(1);
        lyrics.join_with_next(1);
        assert_eq!(texts(&lyrics), ["One two", "Three four"]);
        assert_eq!(times(&lyrics), [Some(secs(1)), Some(secs(4))]);
        assert_eq!(lyrics.next(), 2);
    }

    #[test]
    fn new_text_keeps_one_break_between_verses() {
        let mut lyrics = Lyrics::default();
        lyrics.set_text("One\n\n\n\nTwo\n");
        assert_eq!(texts(&lyrics), ["One", "", "Two"]);
    }

    fn edited(lyrics: &Lyrics) -> Vec<bool> {
        let mut edited = Vec::new();
        for line in &lyrics.lines {
            edited.push(line.edited);
        }
        edited
    }

    #[test]
    fn changing_a_synced_line_marks_it_edited() {
        let mut lyrics = Lyrics::from_text("Helo\nWorld");
        lyrics.stamp_next(secs(1));
        lyrics.set_text("Hello\nWorld");
        assert_eq!(edited(&lyrics), [true, false]);
        lyrics.set_text("Hello\nWorld\nAgain");
        assert_eq!(edited(&lyrics), [true, false, false]);
    }

    #[test]
    fn changing_a_line_without_a_time_is_no_edit() {
        let mut lyrics = Lyrics::from_text("One\nTow");
        lyrics.stamp_next(secs(1));
        lyrics.set_text("One\nTwo");
        assert_eq!(edited(&lyrics), [false, false]);
    }

    #[test]
    fn a_new_time_clears_the_edited_mark() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree\nFour");
        for second in 1..=4 {
            lyrics.stamp_next(secs(second));
        }
        lyrics.set_text("One!\nTwo!\nThree!\nFour!");
        lyrics.nudge(0, true, TENTH);
        lyrics.set_time(1, secs(2));
        lyrics.unstamp();
        lyrics.move_next(false);
        lyrics.stamp_next(secs(3));
        assert_eq!(edited(&lyrics), [false, false, false, false]);
    }

    #[test]
    fn built_from_parts_the_details_and_next_line_stay_valid() {
        let line = Line {
            text: "One".to_string(),
            time: None,
            edited: false,
        };
        let lyrics = Lyrics::from_parts(vec![line], details("  The\nSong ", "", ""), 5);
        assert_eq!(lyrics.details().title, "The Song");
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn reads_the_times_and_the_text_of_an_lrc() {
        let lyrics = Lyrics::from_lrc("[00:12.34]One\n[01:05.50] Two \n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
        assert_eq!(lyrics.lines[0].time, Some(Duration::from_millis(12_340)));
        assert_eq!(lyrics.lines[1].time, Some(Duration::from_millis(65_500)));
        assert_eq!(lyrics.next(), 2);
    }

    #[test]
    fn reads_every_kind_of_fraction() {
        let lyrics = Lyrics::from_lrc("[00:01]A\n[00:02.5]B\n[00:03.05]C\n[00:04.005]D");
        let mut millis = Vec::new();
        for line in &lyrics.lines {
            millis.push(line.time.map(|time| time.as_millis()));
        }
        assert_eq!(millis, [Some(1000), Some(2500), Some(3050), Some(4005)]);
    }

    #[test]
    fn skips_tags_and_empty_lines() {
        let lyrics = Lyrics::from_lrc("[ar:Someone]\n[ti:Song]\n\n[00:01.00]One\n");
        assert_eq!(texts(&lyrics), ["One"]);
    }

    #[test]
    fn a_bare_time_is_a_break() {
        let lyrics = Lyrics::from_lrc("[00:01.00]One\n[00:05.00]\n[00:09.00]Two");
        assert_eq!(texts(&lyrics), ["One", "", "Two"]);
        assert_eq!(lyrics.lines[1].time, Some(secs(5)));
    }

    #[test]
    fn a_synced_break_is_saved_as_a_bare_time() {
        let mut lyrics = Lyrics::from_text("One\n\nTwo");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(5));
        assert_eq!(lyrics.to_lrc(), "[00:01.00]One\n[00:05.00]\n");
        assert!(Lyrics::from_lrc(&lyrics.to_lrc()).lines[1].is_break());
    }

    fn times(lyrics: &Lyrics) -> Vec<Option<Duration>> {
        let mut times = Vec::new();
        for line in &lyrics.lines {
            times.push(line.time);
        }
        times
    }

    #[test]
    fn reads_other_ways_of_writing_a_time() {
        let lyrics = Lyrics::from_lrc("[00:01:50]A\n[00:02.123456]B");
        assert_eq!(
            times(&lyrics),
            [
                Some(Duration::from_millis(1_500)),
                Some(Duration::from_millis(2_123))
            ]
        );
    }

    #[test]
    fn an_offset_moves_every_time() {
        let lyrics = Lyrics::from_lrc("[offset:+200]\n[00:01.00]One\n[00:00.10]Early");
        assert_eq!(
            times(&lyrics),
            [Some(Duration::from_millis(800)), Some(Duration::ZERO)]
        );
        let lyrics = Lyrics::from_lrc("[offset:-500]\n[00:01.00]One");
        assert_eq!(times(&lyrics), [Some(Duration::from_millis(1_500))]);
    }

    #[test]
    fn a_huge_offset_does_not_overflow() {
        let lyrics = Lyrics::from_lrc("[offset:-9223372036854775808]\n[00:01.00]One");
        assert!(lyrics.lines[0].time > Some(secs(1)));
    }

    #[test]
    fn word_times_are_taken_out() {
        let lyrics = Lyrics::from_lrc("[00:01.00]<00:01.00>Hold <00:01.50>on <tight>");
        assert_eq!(texts(&lyrics), ["Hold on <tight>"]);
    }

    #[test]
    fn a_section_name_in_brackets_stays_in_the_lyrics() {
        let lyrics = Lyrics::from_lrc("[Chorus]\n[00:01.00][Verse 2: Someone]");
        assert_eq!(texts(&lyrics), ["[Chorus]", "[Verse 2: Someone]"]);
        assert_eq!(times(&lyrics), [None, Some(secs(1))]);
    }

    #[test]
    fn empty_lines_without_a_time_become_one_break() {
        let lyrics = Lyrics::from_lrc("\nOne\n\n\nTwo\n[00:05.00]\n\n\n[00:09.00]Three\n\n");
        assert_eq!(texts(&lyrics), ["One", "", "Two", "", "Three"]);
        assert_eq!(
            times(&lyrics),
            [None, None, None, Some(secs(5)), Some(secs(9))]
        );
    }

    #[test]
    fn lines_out_of_order_stay_where_they_are() {
        let lyrics = Lyrics::from_lrc("[00:05.00]B\n[00:01.00]A");
        assert_eq!(texts(&lyrics), ["B", "A"]);
    }

    #[test]
    fn lines_without_a_time_are_left_to_sync() {
        let lyrics = Lyrics::from_lrc("[00:01.00]One\nTwo\nThree");
        assert_eq!(texts(&lyrics), ["One", "Two", "Three"]);
        assert_eq!(lyrics.lines[1].time, None);
        assert_eq!(lyrics.next(), 1);
    }

    #[test]
    fn a_line_with_several_times_is_repeated_in_order() {
        let lyrics = Lyrics::from_lrc("[00:01.00][00:05.00]Chorus\n[00:03.00]Verse");
        assert_eq!(texts(&lyrics), ["Chorus", "Verse", "Chorus"]);
        assert_eq!(lyrics.lines[2].time, Some(secs(5)));
    }

    #[test]
    fn a_broken_time_stays_in_the_text() {
        let lyrics = Lyrics::from_lrc(
            "[00:61.00]Oops\n[99999999999999999999:00]Big\n[307445734561825861:00]Huge",
        );
        assert_eq!(
            texts(&lyrics),
            [
                "[00:61.00]Oops",
                "[99999999999999999999:00]Big",
                "[307445734561825861:00]Huge"
            ]
        );
        assert_eq!(lyrics.lines[0].time, None);
    }

    #[test]
    fn reads_back_what_it_saves() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        lyrics.stamp_next(Duration::from_millis(1_230));
        lyrics.stamp_next(Duration::from_millis(61_500));
        assert!(Lyrics::from_lrc(&lyrics.to_lrc()) == lyrics);
    }

    #[test]
    fn loads_an_lrc_file_with_a_byte_order_mark() {
        let path = std::env::temp_dir().join("lisync-test-byte-order-mark.LRC");
        fs::write(&path, "\u{feff}[00:01.00]One\n").unwrap();
        let lyrics = Lyrics::load(&path);
        fs::remove_file(&path).unwrap();
        let lyrics = lyrics.unwrap();
        assert_eq!(texts(&lyrics), ["One"]);
        assert_eq!(lyrics.lines[0].time, Some(secs(1)));
    }

    fn details(title: &str, artist: &str, album: &str) -> Details {
        Details {
            title: title.to_string(),
            artist: artist.to_string(),
            album: album.to_string(),
            ..Details::default()
        }
    }

    #[test]
    fn reads_the_details_of_an_lrc() {
        let lyrics = Lyrics::from_lrc("[ti:Song]\n[AR: Some  one ]\n[al:Album]\n[00:01.00]One");
        assert!(*lyrics.details() == details("Song", "Some one", "Album"));
        assert_eq!(texts(&lyrics), ["One"]);
    }

    #[test]
    fn reads_who_wrote_and_who_synced_the_lyrics() {
        let lyrics = Lyrics::from_lrc("[au:Writer]\n[by: Me ]\n[00:01.00]One");
        assert_eq!(lyrics.details().lyricist, "Writer");
        assert_eq!(lyrics.details().synced_by, "Me");
    }

    #[test]
    fn saves_who_wrote_and_who_synced_the_lyrics_after_the_album() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        lyrics.set_details(Details {
            album: String::from("Album"),
            lyricist: String::from("Writer"),
            synced_by: String::from("Me"),
            ..Details::default()
        });
        assert_eq!(
            lyrics.to_lrc(),
            "[al:Album]\n[au:Writer]\n[by:Me]\n[00:01.00]One\n"
        );
    }

    #[test]
    fn saves_the_details_before_the_lines() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        lyrics.set_details(details("Song", "Someone", ""));
        assert_eq!(lyrics.to_lrc(), "[ti:Song]\n[ar:Someone]\n[00:01.00]One\n");
    }

    #[test]
    fn details_are_kept_on_one_line() {
        let mut lyrics = Lyrics::default();
        lyrics.set_details(details(" Two\nlines   here ", "", ""));
        assert_eq!(lyrics.details().title, "Two lines here");
    }

    #[test]
    fn filling_details_keeps_the_ones_already_set() {
        let mut lyrics = Lyrics::default();
        lyrics.set_details(details("Own title", "", ""));
        lyrics.fill_details(&details("Tag title", "Tag artist", ""));
        assert!(*lyrics.details() == details("Own title", "Tag artist", ""));
    }

    #[test]
    fn filling_details_takes_the_lyricist_and_who_synced() {
        let mut lyrics = Lyrics::default();
        lyrics.fill_details(&Details {
            lyricist: String::from("Writer"),
            synced_by: String::from("Someone"),
            ..Details::default()
        });
        assert_eq!(lyrics.details().lyricist, "Writer");
        assert_eq!(lyrics.details().synced_by, "Someone");
    }

    #[test]
    fn another_song_brings_its_own_details() {
        let old = details("Old title", "Old artist", "Old album");
        let mut lyrics = Lyrics::default();
        lyrics.fill_details(&old);
        lyrics.set_details(details("Old title", "Typed artist", "Old album"));
        lyrics.replace_song_details(&old, &details("New title", "New artist", ""));
        assert!(*lyrics.details() == details("New title", "New artist", ""));
    }

    #[test]
    fn another_song_keeps_a_typed_synced_by() {
        let old = Details {
            synced_by: String::from("Me"),
            ..details("Old title", "", "")
        };
        let mut lyrics = Lyrics::default();
        lyrics.fill_details(&old);
        lyrics.set_details(Details {
            synced_by: String::from("Typed"),
            ..old.clone()
        });
        lyrics.replace_song_details(&old, &old);
        assert_eq!(lyrics.details().synced_by, "Typed");
    }

    fn synced_song() -> Lyrics {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        lyrics.set_details(Details {
            synced_by: String::from("Me"),
            ..details("Song", "Someone", "")
        });
        lyrics
    }

    #[test]
    fn the_header_has_only_the_chosen_tags() {
        let tags = HeaderTags {
            artist: false,
            length: true,
            program: true,
            ..HeaderTags::default()
        };
        let lrc = synced_song().to_lrc_with(&tags, Some(Duration::from_millis(201_500)));
        let version = env!("CARGO_PKG_VERSION");
        assert_eq!(
            lrc,
            format!(
                "[ti:Song]\n[by:Me]\n[length:03:21.50]\n[re:LiSync]\n[ve:{version}]\n[00:01.00]One\n"
            )
        );
    }

    #[test]
    fn tags_switched_off_leave_only_the_lyrics() {
        let tags = HeaderTags {
            enabled: false,
            program: true,
            ..HeaderTags::default()
        };
        let lrc = synced_song().to_lrc_with(&tags, Some(secs(200)));
        assert_eq!(lrc, "[00:01.00]One\n");
    }

    #[test]
    fn reads_back_the_details_it_saves() {
        let mut lyrics = Lyrics::from_text("One");
        lyrics.stamp_next(secs(1));
        lyrics.set_details(details("Song [Live]", "A: B", "Album"));
        assert!(Lyrics::from_lrc(&lyrics.to_lrc()) == lyrics);
    }

    #[test]
    fn finds_the_line_being_sung() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(secs(1));
        lyrics.stamp_next(secs(5));
        assert_eq!(lyrics.line_at(Duration::ZERO), None);
        assert_eq!(lyrics.line_at(secs(1)), Some(0));
        assert_eq!(lyrics.line_at(secs(3)), Some(0));
        assert_eq!(lyrics.line_at(secs(60)), Some(1));
    }

    #[test]
    fn no_line_is_sung_in_unsynced_lyrics() {
        let lyrics = Lyrics::from_text("One\nTwo");
        assert_eq!(lyrics.line_at(secs(60)), None);
    }

    #[test]
    fn formats_minutes_seconds_and_hundredths() {
        assert_eq!(format_time(Duration::ZERO), "00:00.00");
        assert_eq!(format_time(Duration::from_millis(1_234)), "00:01.23");
        assert_eq!(format_time(Duration::from_millis(75_500)), "01:15.50");
        assert_eq!(format_time(Duration::from_millis(59_999)), "00:59.99");
        assert_eq!(format_time(Duration::from_secs(3600)), "60:00.00");
    }

    #[test]
    fn lrc_has_the_synced_lines_only() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp_next(Duration::from_millis(1_230));
        lyrics.move_next(true);
        lyrics.stamp_next(Duration::from_millis(75_500));
        assert_eq!(lyrics.to_lrc(), "[00:01.23]One\n[01:15.50]Three\n");
    }

    #[test]
    fn lrc_of_unsynced_lyrics_is_empty() {
        assert_eq!(Lyrics::from_text("One").to_lrc(), "");
    }

    #[test]
    fn counts_lines_to_look_at_before_saving() {
        let lrc = "[00:02.00]One\n[00:01.00]Two\nThree\n\n[00:03.00]Four\n[00:02.50]Five";
        let lyrics = Lyrics::from_lrc(lrc);
        assert_eq!(lyrics.lines_without_time(), 1);
        assert_eq!(lyrics.lines_out_of_order(), 2);
    }
}
