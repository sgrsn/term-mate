use bitflags::bitflags;

pub const WIDE_CONTINUATION: char = '\0';

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
    pub struct CellAttributes: u8 {
        const BOLD       = 0b0000_0001;
        const DIM        = 0b0000_0010;
        const ITALIC     = 0b0000_0100;
        const UNDERLINE  = 0b0000_1000;
        const BLINK      = 0b0001_0000;
        const REVERSE    = 0b0010_0000;
        const HIDDEN     = 0b0100_0000;
        const STRIKE     = 0b1000_0000;
    }
}

/// 256-color support
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    Default,
    Indexed(u8), // 0-255
}

/// A single cell in the terminal screen
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub character: char,
    pub fg_color: Color,
    pub bg_color: Color,
    pub attributes: CellAttributes,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            character: ' ',
            fg_color: Color::Default,
            bg_color: Color::Default,
            attributes: CellAttributes::empty(),
        }
    }
}

/// Cursor state
#[derive(Clone, Debug, Default)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
    pub saved_position: Option<(usize, usize)>,
}

/// The screen model maintaining terminal state
pub struct Screen {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<Vec<Cell>>,
    pub cursor: Cursor,
    pub current_attr: CellAttributes,
    pub current_fg: Color,
    pub current_bg: Color,
    pub alternate_screen_active: bool,
    pub scroll_region: (usize, usize), // (top, bottom) inclusive

    // For alternate screen support
    primary_buffer: Vec<Vec<Cell>>,
    primary_cursor: Cursor,
}

impl Screen {
    pub fn new(rows: usize, cols: usize) -> Self {
        let cells = vec![vec![Cell::default(); cols]; rows];
        Self {
            rows,
            cols,
            cells: cells.clone(),
            cursor: Cursor {
                row: 0,
                col: 0,
                visible: true,
                saved_position: None,
            },
            current_attr: CellAttributes::empty(),
            current_fg: Color::Default,
            current_bg: Color::Default,
            alternate_screen_active: false,
            scroll_region: (0, rows.saturating_sub(1)),
            primary_buffer: cells,
            primary_cursor: Cursor::default(),
        }
    }

    pub fn resize(&mut self, new_rows: usize, new_cols: usize) {
        // Resize cells buffer
        self.cells.resize(new_rows, vec![Cell::default(); new_cols]);
        for row in &mut self.cells {
            row.resize(new_cols, Cell::default());
        }

        // Resize primary buffer too
        self.primary_buffer
            .resize(new_rows, vec![Cell::default(); new_cols]);
        for row in &mut self.primary_buffer {
            row.resize(new_cols, Cell::default());
        }

        self.rows = new_rows;
        self.cols = new_cols;
        self.scroll_region = (0, new_rows.saturating_sub(1));

        // Clamp cursor
        self.cursor.row = self.cursor.row.min(new_rows.saturating_sub(1));
        self.cursor.col = self.cursor.col.min(new_cols.saturating_sub(1));
    }

    pub fn enter_alternate_screen(&mut self) {
        if !self.alternate_screen_active {
            std::mem::swap(&mut self.cells, &mut self.primary_buffer);
            std::mem::swap(&mut self.cursor, &mut self.primary_cursor);
            self.cells = vec![vec![Cell::default(); self.cols]; self.rows];
            self.cursor = Cursor {
                row: 0,
                col: 0,
                visible: true,
                saved_position: None,
            };
            self.alternate_screen_active = true;
        }
    }

    pub fn exit_alternate_screen(&mut self) {
        if self.alternate_screen_active {
            std::mem::swap(&mut self.cells, &mut self.primary_buffer);
            std::mem::swap(&mut self.cursor, &mut self.primary_cursor);
            self.alternate_screen_active = false;
        }
    }

    pub fn write_char(&mut self, c: char) {
        if self.cursor.row < self.rows && self.cursor.col < self.cols {
            self.cells[self.cursor.row][self.cursor.col] = Cell {
                character: c,
                fg_color: self.current_fg,
                bg_color: self.current_bg,
                attributes: self.current_attr,
            };
            self.cursor.col += 1;
            if self.cursor.col >= self.cols {
                self.cursor.col = 0;
                self.advance_row();
            }
        }
    }

    fn advance_row(&mut self) {
        self.cursor.row += 1;
        if self.cursor.row > self.scroll_region.1 {
            self.scroll_up(1);
            self.cursor.row = self.scroll_region.1;
        }
    }

    pub fn newline(&mut self) {
        self.cursor.col = 0;
        self.advance_row();
    }

    pub fn carriage_return(&mut self) {
        self.cursor.col = 0;
    }

    pub fn linefeed(&mut self) {
        self.advance_row();
    }

    pub fn backspace(&mut self) {
        if self.cursor.col > 0 {
            self.cursor.col -= 1;
        }
    }

    pub fn tab(&mut self) {
        let tab_stop = 8;
        let next_tab = ((self.cursor.col / tab_stop) + 1) * tab_stop;
        self.cursor.col = next_tab.min(self.cols.saturating_sub(1));
    }

    pub fn scroll_up(&mut self, count: usize) {
        let (top, bottom) = self.scroll_region;
        for _ in 0..count {
            if top <= bottom && bottom < self.rows {
                self.cells.remove(top);
                self.cells.insert(bottom, vec![Cell::default(); self.cols]);
            }
        }
    }

    pub fn scroll_down(&mut self, count: usize) {
        let (top, bottom) = self.scroll_region;
        for _ in 0..count {
            if top <= bottom && bottom < self.rows {
                self.cells.remove(bottom);
                self.cells.insert(top, vec![Cell::default(); self.cols]);
            }
        }
    }

    pub fn move_cursor(&mut self, row: usize, col: usize) {
        self.cursor.row = row.min(self.rows.saturating_sub(1));
        self.cursor.col = col.min(self.cols.saturating_sub(1));
    }

    pub fn move_cursor_up(&mut self, n: usize) {
        self.cursor.row = self.cursor.row.saturating_sub(n);
    }

    pub fn move_cursor_down(&mut self, n: usize) {
        self.cursor.row = (self.cursor.row + n).min(self.rows.saturating_sub(1));
    }

    pub fn move_cursor_forward(&mut self, n: usize) {
        self.cursor.col = (self.cursor.col + n).min(self.cols.saturating_sub(1));
    }

    pub fn move_cursor_back(&mut self, n: usize) {
        self.cursor.col = self.cursor.col.saturating_sub(n);
    }

    pub fn save_cursor(&mut self) {
        self.cursor.saved_position = Some((self.cursor.row, self.cursor.col));
    }

    pub fn restore_cursor(&mut self) {
        if let Some((row, col)) = self.cursor.saved_position {
            self.cursor.row = row.min(self.rows.saturating_sub(1));
            self.cursor.col = col.min(self.cols.saturating_sub(1));
        }
    }

    pub fn erase_display(&mut self, mode: u16) {
        match mode {
            0 => {
                // Erase from cursor to end
                self.erase_line(0);
                for row in (self.cursor.row + 1)..self.rows {
                    self.clear_row(row);
                }
            }
            1 => {
                // Erase from start to cursor
                for row in 0..self.cursor.row {
                    self.clear_row(row);
                }
                self.erase_line(1);
            }
            2 | 3 => {
                // Erase entire display
                for row in 0..self.rows {
                    self.clear_row(row);
                }
            }
            _ => {}
        }
    }

    pub fn erase_line(&mut self, mode: u16) {
        let row = self.cursor.row;
        if row >= self.rows {
            return;
        }
        match mode {
            0 => {
                // Erase from cursor to end of line
                for col in self.cursor.col..self.cols {
                    self.cells[row][col] = Cell::default();
                }
            }
            1 => {
                // Erase from start of line to cursor
                for col in 0..=self.cursor.col.min(self.cols.saturating_sub(1)) {
                    self.cells[row][col] = Cell::default();
                }
            }
            2 => {
                // Erase entire line
                self.clear_row(row);
            }
            _ => {}
        }
    }

    fn clear_row(&mut self, row: usize) {
        if row < self.rows {
            for col in 0..self.cols {
                self.cells[row][col] = Cell::default();
            }
        }
    }

    pub fn insert_lines(&mut self, n: usize) {
        let row = self.cursor.row;
        let bottom = self.scroll_region.1;
        for _ in 0..n {
            if row <= bottom && bottom < self.rows {
                self.cells.remove(bottom);
                self.cells.insert(row, vec![Cell::default(); self.cols]);
            }
        }
    }

    pub fn delete_lines(&mut self, n: usize) {
        let row = self.cursor.row;
        let bottom = self.scroll_region.1;
        for _ in 0..n {
            if row <= bottom && bottom < self.rows {
                self.cells.remove(row);
                self.cells.insert(bottom, vec![Cell::default(); self.cols]);
            }
        }
    }

    pub fn insert_chars(&mut self, n: usize) {
        let row = self.cursor.row;
        let col = self.cursor.col;
        if row >= self.rows {
            return;
        }
        for _ in 0..n {
            if col < self.cols {
                self.cells[row].pop();
                self.cells[row].insert(col, Cell::default());
            }
        }
    }

    pub fn delete_chars(&mut self, n: usize) {
        let row = self.cursor.row;
        let col = self.cursor.col;
        if row >= self.rows {
            return;
        }
        for _ in 0..n {
            if col < self.cols {
                self.cells[row].remove(col);
                self.cells[row].push(Cell::default());
            }
        }
    }

    pub fn reset_attributes(&mut self) {
        self.current_attr = CellAttributes::empty();
        self.current_fg = Color::Default;
        self.current_bg = Color::Default;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_creation() {
        let screen = Screen::new(24, 80);
        assert_eq!(screen.rows, 24);
        assert_eq!(screen.cols, 80);
        assert_eq!(screen.cursor.row, 0);
        assert_eq!(screen.cursor.col, 0);
    }

    #[test]
    fn test_write_char() {
        let mut screen = Screen::new(24, 80);
        screen.write_char('A');
        assert_eq!(screen.cells[0][0].character, 'A');
        assert_eq!(screen.cursor.col, 1);
    }

    #[test]
    fn test_line_wrap() {
        let mut screen = Screen::new(24, 3);
        screen.write_char('A');
        screen.write_char('B');
        screen.write_char('C');
        assert_eq!(screen.cursor.row, 1);
        assert_eq!(screen.cursor.col, 0);
    }

    #[test]
    fn test_scroll_up() {
        let mut screen = Screen::new(3, 80);
        screen.cells[0][0].character = 'A';
        screen.cells[1][0].character = 'B';
        screen.cells[2][0].character = 'C';

        screen.scroll_up(1);

        assert_eq!(screen.cells[0][0].character, 'B');
        assert_eq!(screen.cells[1][0].character, 'C');
        assert_eq!(screen.cells[2][0].character, ' ');
    }

    #[test]
    fn test_alternate_screen() {
        let mut screen = Screen::new(24, 80);
        screen.write_char('X');

        screen.enter_alternate_screen();
        assert!(screen.alternate_screen_active);
        assert_eq!(screen.cells[0][0].character, ' ');

        screen.exit_alternate_screen();
        assert!(!screen.alternate_screen_active);
        assert_eq!(screen.cells[0][0].character, 'X');
    }
}
