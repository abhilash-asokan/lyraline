//! Keys for the game. Plain terminals only send key presses (plus auto-repeat);
//! terminals with the kitty keyboard protocol also tell us when a key goes up,
//! which makes ducking and short hops feel right.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Jump,
    Slash,
    Star,
    Duck,
    Pause,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Press,
    Repeat,
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ev {
    pub act: Act,
    pub edge: Edge,
}

fn by_char(c: u32, ctrl: bool) -> Option<Act> {
    let c = char::from_u32(c)?.to_ascii_lowercase();
    if ctrl {
        return matches!(c, 'c' | 'd').then_some(Act::Quit);
    }
    Some(match c {
        ' ' | 'w' | '\r' => Act::Jump,
        'x' | 'j' => Act::Slash,
        'c' | 'k' => Act::Star,
        's' => Act::Duck,
        'p' => Act::Pause,
        'q' | '\x1b' => Act::Quit,
        _ => return None,
    })
}

fn by_arrow(f: u8) -> Option<Act> {
    match f {
        b'A' => Some(Act::Jump),
        b'B' => Some(Act::Duck),
        b'C' => Some(Act::Slash),
        _ => None,
    }
}

fn edge(code: Option<&str>) -> Edge {
    match code {
        Some("2") => Edge::Repeat,
        Some("3") => Edge::Release,
        _ => Edge::Press,
    }
}

/// Parse as many whole key events as `buf` holds. Returns them and how many
/// bytes were used; a half-received escape sequence is left for next time.
pub fn parse(buf: &[u8]) -> (Vec<Ev>, usize) {
    let mut out = Vec::new();
    let mut i = 0;
    let press = |act| Ev { act, edge: Edge::Press };
    while i < buf.len() {
        let b = buf[i];
        if b == 0x1b {
            match buf.get(i + 1) {
                None => {
                    out.push(press(Act::Quit));
                    i += 1;
                }
                Some(b'O') => {
                    let Some(&f) = buf.get(i + 2) else { break };
                    if let Some(a) = by_arrow(f) {
                        out.push(press(a));
                    }
                    i += 3;
                }
                Some(b'[') => {
                    let mut j = i + 2;
                    while j < buf.len() && (0x20..0x40).contains(&buf[j]) {
                        j += 1;
                    }
                    let Some(&f) = buf.get(j) else { break };
                    let params = std::str::from_utf8(&buf[i + 2..j]).unwrap_or("");
                    let mut fields = params.split(';');
                    let key = fields.next().unwrap_or("");
                    let mods = fields.next().unwrap_or("1");
                    let mut m = mods.split(':');
                    let modbits: u32 = m.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                    let ev = edge(m.next());
                    let act = match f {
                        b'u' => key.split(':').next().and_then(|k| k.parse().ok()).and_then(|k| by_char(k, (modbits.saturating_sub(1)) & 4 != 0)),
                        f => by_arrow(f),
                    };
                    if let Some(act) = act {
                        out.push(Ev { act, edge: ev });
                    }
                    i = j + 1;
                }
                Some(_) => {
                    // Alt+key or a stray Esc: treat as Esc.
                    out.push(press(Act::Quit));
                    i += 1;
                }
            }
        } else {
            if let Some(a) = by_char(b as u32, false) {
                out.push(press(a));
            } else if b == 0x03 || b == 0x04 {
                out.push(press(Act::Quit));
            }
            i += 1;
        }
    }
    (out, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acts(b: &[u8]) -> Vec<(Act, Edge)> {
        parse(b).0.into_iter().map(|e| (e.act, e.edge)).collect()
    }

    #[test]
    fn plain_keys() {
        assert_eq!(acts(b" xC"), vec![(Act::Jump, Edge::Press), (Act::Slash, Edge::Press), (Act::Star, Edge::Press)]);
        assert_eq!(acts(b"\x1b[A\x1b[B\x1bOC"), vec![(Act::Jump, Edge::Press), (Act::Duck, Edge::Press), (Act::Slash, Edge::Press)]);
        assert_eq!(acts(b"\x03"), vec![(Act::Quit, Edge::Press)]);
        assert_eq!(acts(b"\x1b"), vec![(Act::Quit, Edge::Press)]);
    }

    #[test]
    fn kitty_protocol_reports_releases() {
        assert_eq!(acts(b"\x1b[32;1:3u"), vec![(Act::Jump, Edge::Release)]);
        assert_eq!(acts(b"\x1b[1;1:3B"), vec![(Act::Duck, Edge::Release)]);
        assert_eq!(acts(b"\x1b[1;1:2B"), vec![(Act::Duck, Edge::Repeat)]);
        assert_eq!(acts(b"\x1b[99;5u"), vec![(Act::Quit, Edge::Press)]);
        assert_eq!(acts(b"\x1b[27u"), vec![(Act::Quit, Edge::Press)]);
    }

    #[test]
    fn half_a_sequence_waits() {
        let (ev, used) = parse(b"x\x1b[1;1");
        assert_eq!(ev.len(), 1);
        assert_eq!(used, 1);
    }
}
