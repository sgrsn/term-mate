use vte::{Params, Perform};

use crate::terminal::screen::{CellAttributes, Color, Screen};

pub struct ScreenPerformer<'a> {
    screen: &'a mut Screen,
}

impl<'a> ScreenPerformer<'a> {
    pub fn new(screen: &'a mut Screen) -> Self {
        Self { screen }
    }
}

impl<'a> Perform for ScreenPerformer<'a> {
    fn print(&mut self, c: char) {
        self.screen.write_char(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            0x07 => {} // Bell - ignore
            0x08 => self.screen.backspace(),
            0x09 => self.screen.tab(),
            0x0A | 0x0B | 0x0C => self.screen.linefeed(),
            0x0D => self.screen.carriage_return(),
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _ignore: bool, action: char) {
        let params: Vec<u16> = params.iter().map(|p| p[0]).collect();

        // Check for private mode sequences
        let is_private = intermediates.first() == Some(&b'?');

        match action {
            'A' => {
                // Cursor Up
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_up(n);
            }
            'B' => {
                // Cursor Down
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_down(n);
            }
            'C' => {
                // Cursor Forward
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_forward(n);
            }
            'D' => {
                // Cursor Back
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_back(n);
            }
            'E' => {
                // Cursor Next Line
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_down(n);
                self.screen.carriage_return();
            }
            'F' => {
                // Cursor Previous Line
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.move_cursor_up(n);
                self.screen.carriage_return();
            }
            'G' => {
                // Cursor Horizontal Absolute
                let col = params.first().copied().unwrap_or(1).max(1) as usize - 1;
                self.screen.cursor.col = col.min(self.screen.cols.saturating_sub(1));
            }
            'H' | 'f' => {
                // Cursor Position
                let row = params.first().copied().unwrap_or(1).max(1) as usize - 1;
                let col = params.get(1).copied().unwrap_or(1).max(1) as usize - 1;
                self.screen.move_cursor(row, col);
            }
            'J' => {
                // Erase in Display
                let mode = params.first().copied().unwrap_or(0);
                self.screen.erase_display(mode);
            }
            'K' => {
                // Erase in Line
                let mode = params.first().copied().unwrap_or(0);
                self.screen.erase_line(mode);
            }
            'L' => {
                // Insert Lines
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.insert_lines(n);
            }
            'M' => {
                // Delete Lines
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.delete_lines(n);
            }
            'P' => {
                // Delete Characters
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.delete_chars(n);
            }
            'S' => {
                // Scroll Up
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.scroll_up(n);
            }
            'T' => {
                // Scroll Down
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.scroll_down(n);
            }
            '@' => {
                // Insert Characters
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.screen.insert_chars(n);
            }
            'd' => {
                // Vertical Position Absolute
                let row = params.first().copied().unwrap_or(1).max(1) as usize - 1;
                self.screen.cursor.row = row.min(self.screen.rows.saturating_sub(1));
            }
            'h' => {
                // Set Mode
                if is_private {
                    for &param in &params {
                        match param {
                            25 => self.screen.cursor.visible = true,
                            1049 | 47 | 1047 => self.screen.enter_alternate_screen(),
                            _ => {}
                        }
                    }
                }
            }
            'l' => {
                // Reset Mode
                if is_private {
                    for &param in &params {
                        match param {
                            25 => self.screen.cursor.visible = false,
                            1049 | 47 | 1047 => self.screen.exit_alternate_screen(),
                            _ => {}
                        }
                    }
                }
            }
            'm' => {
                // SGR (Select Graphic Rendition)
                self.handle_sgr(&params);
            }
            'r' => {
                // Set Scrolling Region (DECSTBM)
                let top = params.first().copied().unwrap_or(1).max(1) as usize - 1;
                let bottom = params.get(1).copied().unwrap_or(self.screen.rows as u16) as usize - 1;
                self.screen.scroll_region = (
                    top.min(self.screen.rows.saturating_sub(1)),
                    bottom.min(self.screen.rows.saturating_sub(1)),
                );
            }
            's' => {
                // Save Cursor Position
                self.screen.save_cursor();
            }
            'u' => {
                // Restore Cursor Position
                self.screen.restore_cursor();
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, byte: u8) {
        match byte {
            b'7' => self.screen.save_cursor(),
            b'8' => self.screen.restore_cursor(),
            b'D' => self.screen.linefeed(),
            b'E' => self.screen.newline(),
            b'M' => {
                // Reverse Index
                if self.screen.cursor.row == self.screen.scroll_region.0 {
                    self.screen.scroll_down(1);
                } else {
                    self.screen.move_cursor_up(1);
                }
            }
            b'c' => {
                // Reset terminal
                let (rows, cols) = (self.screen.rows, self.screen.cols);
                *self.screen = Screen::new(rows, cols);
            }
            _ => {}
        }
    }

    fn hook(&mut self, _params: &Params, _intermediates: &[u8], _ignore: bool, _action: char) {}
    fn put(&mut self, _byte: u8) {}
    fn unhook(&mut self) {}
    fn osc_dispatch(&mut self, _params: &[&[u8]], _bell_terminated: bool) {}
}

impl<'a> ScreenPerformer<'a> {
    fn handle_sgr(&mut self, params: &[u16]) {
        let params = if params.is_empty() { &[0u16][..] } else { params };
        let mut i = 0;

        while i < params.len() {
            match params[i] {
                0 => self.screen.reset_attributes(),
                1 => self.screen.current_attr.insert(CellAttributes::BOLD),
                2 => self.screen.current_attr.insert(CellAttributes::DIM),
                3 => self.screen.current_attr.insert(CellAttributes::ITALIC),
                4 => self.screen.current_attr.insert(CellAttributes::UNDERLINE),
                5 => self.screen.current_attr.insert(CellAttributes::BLINK),
                7 => self.screen.current_attr.insert(CellAttributes::REVERSE),
                8 => self.screen.current_attr.insert(CellAttributes::HIDDEN),
                9 => self.screen.current_attr.insert(CellAttributes::STRIKE),
                21 => self.screen.current_attr.remove(CellAttributes::BOLD),
                22 => {
                    self.screen.current_attr.remove(CellAttributes::BOLD);
                    self.screen.current_attr.remove(CellAttributes::DIM);
                }
                23 => self.screen.current_attr.remove(CellAttributes::ITALIC),
                24 => self.screen.current_attr.remove(CellAttributes::UNDERLINE),
                25 => self.screen.current_attr.remove(CellAttributes::BLINK),
                27 => self.screen.current_attr.remove(CellAttributes::REVERSE),
                28 => self.screen.current_attr.remove(CellAttributes::HIDDEN),
                29 => self.screen.current_attr.remove(CellAttributes::STRIKE),
                30..=37 => self.screen.current_fg = Color::Indexed((params[i] - 30) as u8),
                38 => {
                    // 256 color foreground
                    if i + 2 < params.len() && params[i + 1] == 5 {
                        self.screen.current_fg = Color::Indexed(params[i + 2] as u8);
                        i += 2;
                    }
                }
                39 => self.screen.current_fg = Color::Default,
                40..=47 => self.screen.current_bg = Color::Indexed((params[i] - 40) as u8),
                48 => {
                    // 256 color background
                    if i + 2 < params.len() && params[i + 1] == 5 {
                        self.screen.current_bg = Color::Indexed(params[i + 2] as u8);
                        i += 2;
                    }
                }
                49 => self.screen.current_bg = Color::Default,
                90..=97 => self.screen.current_fg = Color::Indexed((params[i] - 90 + 8) as u8),
                100..=107 => self.screen.current_bg = Color::Indexed((params[i] - 100 + 8) as u8),
                _ => {}
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vte::Parser;

    fn parse_sequence(screen: &mut Screen, data: &[u8]) {
        let mut parser = Parser::new();
        for byte in data {
            parser.advance(&mut ScreenPerformer::new(screen), *byte);
        }
    }

    #[test]
    fn test_cursor_movement() {
        let mut screen = Screen::new(24, 80);

        // Move cursor to row 5, col 10
        parse_sequence(&mut screen, b"\x1b[5;10H");
        assert_eq!(screen.cursor.row, 4); // 0-indexed
        assert_eq!(screen.cursor.col, 9);
    }

    #[test]
    fn test_clear_screen() {
        let mut screen = Screen::new(24, 80);
        screen.cells[0][0].character = 'X';

        parse_sequence(&mut screen, b"\x1b[2J");
        assert_eq!(screen.cells[0][0].character, ' ');
    }

    #[test]
    fn test_sgr_colors() {
        let mut screen = Screen::new(24, 80);

        // Set foreground to red (31)
        parse_sequence(&mut screen, b"\x1b[31m");
        assert_eq!(screen.current_fg, Color::Indexed(1));

        // Set 256-color foreground
        parse_sequence(&mut screen, b"\x1b[38;5;196m");
        assert_eq!(screen.current_fg, Color::Indexed(196));
    }
}
