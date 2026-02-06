use unicode_width::UnicodeWidthChar;

use crate::terminal::screen::{CellAttributes, Color};

pub fn char_display_width(ch: char) -> usize {
    match UnicodeWidthChar::width(ch) {
        Some(0) | None => 1,
        Some(width) => width,
    }
}

/// Calculate display width of a line, skipping ANSI escape sequences
pub fn line_display_width(line: &str) -> usize {
    let mut width = 0;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Skip ANSI escape sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                // Skip until we hit a letter (the final byte of the escape sequence)
                while let Some(&c) = chars.peek() {
                    chars.next();
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            width += char_display_width(ch);
        }
    }

    width
}

/// A character with its associated color and attributes
#[derive(Clone, Debug)]
pub struct StyledChar {
    pub character: char,
    pub fg_color: Color,
    pub bg_color: Color,
    pub attributes: CellAttributes,
}

/// Parse a line containing ANSI escape sequences into styled characters
pub fn parse_ansi_line(line: &str) -> Vec<StyledChar> {
    let mut result = Vec::new();
    let mut current_fg = Color::Default;
    let mut current_bg = Color::Default;
    let mut current_attr = CellAttributes::empty();

    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Parse ANSI escape sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['

                // Collect the parameters
                let mut params = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_alphabetic() {
                        chars.next(); // consume the final byte
                        break;
                    }
                    params.push(c);
                    chars.next();
                }

                // Parse SGR (Select Graphic Rendition) parameters
                parse_sgr(&params, &mut current_fg, &mut current_bg, &mut current_attr);
            }
        } else {
            result.push(StyledChar {
                character: ch,
                fg_color: current_fg,
                bg_color: current_bg,
                attributes: current_attr,
            });
        }
    }

    result
}

/// Parse SGR (Select Graphic Rendition) parameters
fn parse_sgr(params: &str, fg: &mut Color, bg: &mut Color, attr: &mut CellAttributes) {
    let parts: Vec<&str> = params.split(';').collect();
    let mut i = 0;

    while i < parts.len() {
        let code: u16 = parts[i].parse().unwrap_or(0);

        match code {
            0 => {
                // Reset
                *fg = Color::Default;
                *bg = Color::Default;
                *attr = CellAttributes::empty();
            }
            1 => *attr |= CellAttributes::BOLD,
            2 => *attr |= CellAttributes::DIM,
            3 => *attr |= CellAttributes::ITALIC,
            4 => *attr |= CellAttributes::UNDERLINE,
            5 => *attr |= CellAttributes::BLINK,
            7 => *attr |= CellAttributes::REVERSE,
            8 => *attr |= CellAttributes::HIDDEN,
            9 => *attr |= CellAttributes::STRIKE,
            22 => *attr &= !(CellAttributes::BOLD | CellAttributes::DIM),
            23 => *attr &= !CellAttributes::ITALIC,
            24 => *attr &= !CellAttributes::UNDERLINE,
            25 => *attr &= !CellAttributes::BLINK,
            27 => *attr &= !CellAttributes::REVERSE,
            28 => *attr &= !CellAttributes::HIDDEN,
            29 => *attr &= !CellAttributes::STRIKE,
            30..=37 => *fg = Color::Indexed((code - 30) as u8),
            38 => {
                // Extended foreground color
                if i + 1 < parts.len() {
                    let mode: u16 = parts[i + 1].parse().unwrap_or(0);
                    if mode == 5 && i + 2 < parts.len() {
                        // 256-color mode
                        if let Ok(n) = parts[i + 2].parse::<u8>() {
                            *fg = Color::Indexed(n);
                        }
                        i += 2;
                    }
                }
            }
            39 => *fg = Color::Default,
            40..=47 => *bg = Color::Indexed((code - 40) as u8),
            48 => {
                // Extended background color
                if i + 1 < parts.len() {
                    let mode: u16 = parts[i + 1].parse().unwrap_or(0);
                    if mode == 5 && i + 2 < parts.len() {
                        // 256-color mode
                        if let Ok(n) = parts[i + 2].parse::<u8>() {
                            *bg = Color::Indexed(n);
                        }
                        i += 2;
                    }
                }
            }
            49 => *bg = Color::Default,
            90..=97 => *fg = Color::Indexed((code - 90 + 8) as u8),
            100..=107 => *bg = Color::Indexed((code - 100 + 8) as u8),
            _ => {}
        }

        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_display_width_no_ansi() {
        assert_eq!(line_display_width("hello"), 5);
    }

    #[test]
    fn test_line_display_width_with_ansi() {
        // Red "hello"
        assert_eq!(line_display_width("\x1b[31mhello\x1b[0m"), 5);
    }

    #[test]
    fn test_line_display_width_256_color() {
        // 256-color foreground
        assert_eq!(line_display_width("\x1b[38;5;231mABC\x1b[0m"), 3);
    }

    #[test]
    fn test_parse_ansi_line_colors() {
        let styled = parse_ansi_line("\x1b[38;5;196mR\x1b[38;5;46mG\x1b[0mX");
        assert_eq!(styled.len(), 3);
        assert_eq!(styled[0].character, 'R');
        assert_eq!(styled[0].fg_color, Color::Indexed(196));
        assert_eq!(styled[1].character, 'G');
        assert_eq!(styled[1].fg_color, Color::Indexed(46));
        assert_eq!(styled[2].character, 'X');
        assert_eq!(styled[2].fg_color, Color::Default);
    }
}
