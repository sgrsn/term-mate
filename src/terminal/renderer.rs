use std::fmt::Write;

use crate::terminal::screen::{Cell, CellAttributes, Color, Cursor, WIDE_CONTINUATION};

pub struct Renderer {
    last_fg: Color,
    last_bg: Color,
    last_attr: CellAttributes,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            last_fg: Color::Default,
            last_bg: Color::Default,
            last_attr: CellAttributes::empty(),
        }
    }

    /// Generate ANSI escape sequences for differential rendering
    pub fn diff_render(
        &mut self,
        prev: &[Vec<Cell>],
        curr: &[Vec<Cell>],
        cursor: &Cursor,
    ) -> String {
        let mut output = String::with_capacity(4096);

        // Hide cursor during rendering
        output.push_str("\x1b[?25l");

        let rows = curr.len();
        let cols = if rows > 0 { curr[0].len() } else { 0 };

        for row in 0..rows {
            let prev_row = prev.get(row);

            for col in 0..cols {
                let curr_cell = &curr[row][col];
                if curr_cell.character == WIDE_CONTINUATION {
                    continue;
                }
                let prev_cell = prev_row.and_then(|r| r.get(col));

                // Skip if cell hasn't changed
                if let Some(prev) = prev_cell {
                    if prev == curr_cell {
                        continue;
                    }
                }

                // Move cursor to position (1-indexed)
                write!(output, "\x1b[{};{}H", row + 1, col + 1).unwrap();

                // Apply attributes if changed
                self.apply_attributes(&mut output, curr_cell);

                // Write character
                output.push(curr_cell.character);
            }
        }

        // Reset attributes
        output.push_str("\x1b[0m");
        self.last_fg = Color::Default;
        self.last_bg = Color::Default;
        self.last_attr = CellAttributes::empty();

        // Restore cursor position
        if cursor.visible {
            write!(output, "\x1b[{};{}H", cursor.row + 1, cursor.col + 1).unwrap();
            output.push_str("\x1b[?25h");
        }

        output
    }

    /// Render entire screen (for initial draw or after resize)
    pub fn full_render(&mut self, screen: &[Vec<Cell>], cursor: &Cursor) -> String {
        let mut output = String::with_capacity(8192);

        // Hide cursor and move to home
        output.push_str("\x1b[?25l\x1b[H");

        for (row_idx, row) in screen.iter().enumerate() {
            if row_idx > 0 {
                output.push_str("\r\n");
            }

            for cell in row {
                if cell.character == WIDE_CONTINUATION {
                    continue;
                }
                self.apply_attributes(&mut output, cell);
                output.push(cell.character);
            }
        }

        // Reset attributes
        output.push_str("\x1b[0m");
        self.last_fg = Color::Default;
        self.last_bg = Color::Default;
        self.last_attr = CellAttributes::empty();

        // Restore cursor
        if cursor.visible {
            write!(output, "\x1b[{};{}H", cursor.row + 1, cursor.col + 1).unwrap();
            output.push_str("\x1b[?25h");
        }

        output
    }

    fn apply_attributes(&mut self, output: &mut String, cell: &Cell) {
        let mut need_reset = false;

        // Check if we need to reset (some attributes were removed)
        if !cell.attributes.contains(self.last_attr & !cell.attributes) {
            need_reset = self.last_attr != cell.attributes;
        }

        if need_reset
            || cell.fg_color != self.last_fg
            || cell.bg_color != self.last_bg
            || cell.attributes != self.last_attr
        {
            output.push_str("\x1b[0");

            // Apply attributes
            if cell.attributes.contains(CellAttributes::BOLD) {
                output.push_str(";1");
            }
            if cell.attributes.contains(CellAttributes::DIM) {
                output.push_str(";2");
            }
            if cell.attributes.contains(CellAttributes::ITALIC) {
                output.push_str(";3");
            }
            if cell.attributes.contains(CellAttributes::UNDERLINE) {
                output.push_str(";4");
            }
            if cell.attributes.contains(CellAttributes::BLINK) {
                output.push_str(";5");
            }
            if cell.attributes.contains(CellAttributes::REVERSE) {
                output.push_str(";7");
            }
            if cell.attributes.contains(CellAttributes::HIDDEN) {
                output.push_str(";8");
            }
            if cell.attributes.contains(CellAttributes::STRIKE) {
                output.push_str(";9");
            }

            // Apply foreground color
            match cell.fg_color {
                Color::Default => {}
                Color::Indexed(n) if n < 8 => write!(output, ";{}", 30 + n).unwrap(),
                Color::Indexed(n) if n < 16 => write!(output, ";{}", 90 + n - 8).unwrap(),
                Color::Indexed(n) => write!(output, ";38;5;{}", n).unwrap(),
            }

            // Apply background color
            match cell.bg_color {
                Color::Default => {}
                Color::Indexed(n) if n < 8 => write!(output, ";{}", 40 + n).unwrap(),
                Color::Indexed(n) if n < 16 => write!(output, ";{}", 100 + n - 8).unwrap(),
                Color::Indexed(n) => write!(output, ";48;5;{}", n).unwrap(),
            }

            output.push('m');

            self.last_fg = cell.fg_color;
            self.last_bg = cell.bg_color;
            self.last_attr = cell.attributes;
        }
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
