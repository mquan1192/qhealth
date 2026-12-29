//! What is said in a video: caption files (SRT, WebVTT, or lines of
//! `m:ss text`) and Whisper's SRT, joined into one line per sentence.

/// A stretch of speech; seconds from the start of the video.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// A line longer than this many letters ends at the next cue.
const LONG_LINE: usize = 220;
/// A silence this long (seconds) ends a line.
const PAUSE: f64 = 2.5;

/// What Whisper writes over music when nobody speaks: sentences it learned
/// from the end of YouTube videos. Compared without diacritics.
const INVENTED: [&str; 7] = [
    "subscribe cho kenh",
    "ghien mi go",
    "de khong bo lo nhung video",
    "dang ky kenh de",
    "cam on cac ban da theo doi va hen gap lai",
    "phu de thuc hien boi",
    "amara.org",
];

/// The cues of a caption file, whichever of the three forms it has.
pub fn parse(text: &str) -> Vec<Cue> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let cues = if text.contains("-->") {
        timed(&text)
    } else {
        plain(&text)
    };
    roll_up(cues)
}

fn timed(text: &str) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    let mut open = false;
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some((a, b)) = line.split_once("-->") {
            let end = b.split_whitespace().next().and_then(clock);
            open = false;
            if let (Some(start), Some(end)) = (clock(a.trim()), end) {
                out.push(Cue {
                    start,
                    end,
                    text: String::new(),
                });
                open = true;
            }
        } else if line.trim().is_empty() {
            // YouTube's automatic captions have cues with a blank first line;
            // the cue is over when a number or a time follows.
            open = open && lines.peek().is_some_and(|n| !starts_cue(n));
        } else if open && let Some(c) = out.last_mut() {
            c.text.push(' ');
            c.text.push_str(line);
        }
    }
    out
}

fn starts_cue(line: &str) -> bool {
    line.contains("-->") || line.trim().parse::<u32>().is_ok()
}

fn plain(text: &str) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    for line in text.lines() {
        let (time, said) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        let Some(start) = clock(time) else { continue };
        if let Some(last) = out.last_mut() {
            last.end = start;
        }
        out.push(Cue {
            start,
            end: start + 5.0,
            text: said.to_owned(),
        });
    }
    out
}

/// `1:02:03,5`, `02:03.5` or `2:03`, in seconds; also a plain number.
pub fn clock(s: &str) -> Option<f64> {
    let s = s.replace(',', ".");
    let mut total = 0.0;
    for (i, part) in s.split(':').enumerate() {
        if i > 2 || !part.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        total = total * 60.0 + part.parse::<f64>().ok()?;
    }
    Some(total)
}

/// Drops tags, sounds in brackets, invented sentences and the words that
/// rolling captions repeat from the line before.
fn roll_up(cues: Vec<Cue>) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    for mut c in cues {
        let said = clean(&c.text);
        let folded = qhealth_content::text::fold(&said);
        if said.is_empty() || INVENTED.iter().any(|i| folded.contains(i)) {
            continue;
        }
        let mut words: Vec<&str> = said.split_whitespace().collect();
        if let Some(last) = out.last_mut() {
            let before: Vec<&str> = last.text.split_whitespace().collect();
            // One word alone may really be said twice.
            let most = before.len().min(words.len());
            let same = (2..=most)
                .rev()
                .find(|&n| before[before.len() - n..] == words[..n]);
            if let Some(n) = same.or((before == words).then_some(words.len())) {
                words.drain(..n);
            }
            if words.is_empty() {
                last.end = last.end.max(c.end);
                continue;
            }
        }
        c.text = words.join(" ");
        out.push(c);
    }
    out
}

fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut close = None;
    for c in s.chars() {
        match (close, c) {
            (Some(end), c) if c == end => {
                close = None;
                out.push(' ');
            }
            (Some(_), _) => {}
            (None, '<') => close = Some('>'),
            (None, '[') => close = Some(']'),
            (None, '♪' | '♫') => {}
            (None, c) => out.push(c),
        }
    }
    // Tags sit inside words; a space there would split them, so tags leave
    // none: `<c>` pieces already carry their own spaces.
    let text = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Joins cues into sentences.
pub fn sentences(cues: &[Cue]) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    let mut open = false;
    for c in cues {
        match out.last_mut() {
            Some(last)
                if open && c.start - last.end < PAUSE && last.text.chars().count() < LONG_LINE =>
            {
                last.text.push(' ');
                last.text.push_str(&c.text);
                last.end = c.end;
            }
            _ => out.push(c.clone()),
        }
        open = !c.text.ends_with(['.', '!', '?', '…']);
    }
    out
}

/// The text file: `m:ss words`, one sentence a line.
pub fn render(cues: &[Cue]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for c in cues {
        let s = c.start as u64;
        let _ = writeln!(out, "{}:{:02} {}", s / 60, s % 60, c.text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!(clock("00:01:02,500"), Some(62.5));
        assert_eq!(clock("7:16"), Some(436.0));
        assert_eq!(clock("436"), Some(436.0));
        assert_eq!(clock("xong"), None);
        assert_eq!(clock("inf"), None);
        assert_eq!(clock("-3"), None);
    }

    #[test]
    fn srt_becomes_sentences() {
        let srt = "1\r\n00:00:01,000 --> 00:00:03,000\r\nHôm nay Diễm làm\r\n\r\n2\r\n00:00:03,000 --> 00:00:05,000\r\nbò tái chanh.\r\n\r\n3\r\n00:00:06,000 --> 00:00:08,000\r\n[âm nhạc]\r\n\r\n4\r\n00:01:06,000 --> 00:01:08,000\r\nCắt thịt\r\n\r\n5\r\n00:02:00,000 --> 00:02:08,000\r\nHãy subscribe cho kênh Ghiền Mì Gõ\r\n";
        let got = render(&sentences(&parse(srt)));
        assert_eq!(got, "0:01 Hôm nay Diễm làm bò tái chanh.\n1:06 Cắt thịt\n");
    }

    #[test]
    fn rolling_captions_say_things_once() {
        let vtt = "WEBVTT\nKind: captions\n\n00:00:01.000 --> 00:00:03.000 align:start position:0%\n \nxin<00:00:01.500><c> chào</c><c> các bạn</c>\n\n00:00:03.000 --> 00:00:03.010 align:start\nxin chào các bạn\n \n\n00:00:03.010 --> 00:00:06.000 align:start\nxin chào các bạn\nhôm<c> nay</c>\n";
        assert_eq!(
            render(&sentences(&parse(vtt))),
            "0:01 xin chào các bạn hôm nay\n"
        );
    }

    #[test]
    fn lines_copied_from_youtube() {
        let got = parse("0:00 Hello everyone!\n0:22 [music]\n0:24\n0:28 Here this is\n0:36 1kg");
        assert_eq!(
            render(&sentences(&got)),
            "0:00 Hello everyone!\n0:28 Here this is 1kg\n"
        );
    }
}
