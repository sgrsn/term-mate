use crate::animation::sprite::Sprite;
use crate::terminal::screen::{Cell, Screen};

pub struct Compositor;

impl Compositor {
    /// Compose sprite onto a clone of the base screen
    pub fn composite(base: &Screen, sprite: &Sprite) -> Vec<Vec<Cell>> {
        let mut result = base.cells.clone();

        // Don't composite if alternate screen is active
        if base.alternate_screen_active {
            return result;
        }

        let Some(frame) = sprite.current_frame() else {
            return result;
        };

        let transparent = sprite.transparent_char();

        for (frame_row, line) in frame.lines.iter().enumerate() {
            let screen_row = sprite.position.row + frame_row;
            if screen_row >= base.rows {
                continue;
            }

            for (frame_col, ch) in line.chars().enumerate() {
                let screen_col = sprite.position.col + frame_col;
                if screen_col >= base.cols {
                    continue;
                }

                // Skip transparent characters
                if ch == transparent {
                    continue;
                }

                result[screen_row][screen_col] = Cell {
                    character: ch,
                    fg_color: crate::terminal::screen::Color::Default,
                    bg_color: crate::terminal::screen::Color::Default,
                    attributes: crate::terminal::screen::CellAttributes::empty(),
                };
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::sprite::{Animation, Frame, LoopMode};

    #[test]
    fn test_composition_with_transparency() {
        let mut screen = Screen::new(4, 4);
        screen.cells[2][2].character = 'X';
        screen.cells[2][3].character = 'Y';
        screen.cells[3][2].character = 'Z';
        screen.cells[3][3].character = 'W';

        let animation = Animation {
            name: "test".to_string(),
            frames: vec![Frame {
                lines: vec![
                    "A ".to_string(), // A is visible, space is transparent
                    " B".to_string(), // space is transparent, B is visible
                ],
            }],
            fps: 10.0,
            loop_mode: LoopMode::Loop,
            transparent_char: ' ',
        };

        let mut sprite = Sprite::new(animation);
        sprite.update_position(4, 4); // Places at (2,2)

        let composited = Compositor::composite(&screen, &sprite);

        assert_eq!(composited[2][2].character, 'A'); // Sprite overwrites
        assert_eq!(composited[2][3].character, 'Y'); // Transparent, base preserved
        assert_eq!(composited[3][2].character, 'Z'); // Transparent, base preserved
        assert_eq!(composited[3][3].character, 'B'); // Sprite overwrites
    }

    #[test]
    fn test_no_composition_on_alternate_screen() {
        let mut screen = Screen::new(4, 4);
        screen.cells[3][3].character = 'X';
        screen.enter_alternate_screen();

        let animation = Animation {
            name: "test".to_string(),
            frames: vec![Frame {
                lines: vec!["AB".to_string()],
            }],
            fps: 10.0,
            loop_mode: LoopMode::Loop,
            transparent_char: ' ',
        };

        let mut sprite = Sprite::new(animation);
        sprite.update_position(4, 4);

        let composited = Compositor::composite(&screen, &sprite);

        // Should not have any sprite characters because alternate screen is active
        assert_eq!(composited[3][2].character, ' ');
        assert_eq!(composited[3][3].character, ' ');
    }
}
