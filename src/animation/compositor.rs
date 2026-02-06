use crate::animation::sprite::Sprite;
use crate::animation::width::{char_display_width, parse_ansi_line};
use crate::terminal::screen::WIDE_CONTINUATION;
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

            // Parse the line to extract styled characters
            let styled_chars = parse_ansi_line(line);

            let mut frame_col = 0usize;
            for styled in &styled_chars {
                let ch = styled.character;
                let width = char_display_width(ch);
                let screen_col = sprite.position.col + frame_col;
                if screen_col >= base.cols {
                    break;
                }

                // Skip transparent characters (but not if they have a background color)
                if ch == transparent && styled.bg_color == crate::terminal::screen::Color::Default {
                    frame_col += width;
                    continue;
                }

                if screen_col + width > base.cols {
                    break;
                }

                result[screen_row][screen_col] = Cell {
                    character: ch,
                    fg_color: styled.fg_color,
                    bg_color: styled.bg_color,
                    attributes: styled.attributes,
                };

                if width > 1 {
                    for offset in 1..width {
                        let col = screen_col + offset;
                        if col >= base.cols {
                            break;
                        }
                        result[screen_row][col] = Cell {
                            character: WIDE_CONTINUATION,
                            fg_color: styled.fg_color,
                            bg_color: styled.bg_color,
                            attributes: styled.attributes,
                        };
                    }
                }

                frame_col += width;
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

    #[test]
    fn test_wide_char_composition() {
        let screen = Screen::new(2, 4);
        let animation = Animation {
            name: "test".to_string(),
            frames: vec![Frame {
                lines: vec!["漢A".to_string()],
            }],
            fps: 10.0,
            loop_mode: LoopMode::Loop,
            transparent_char: ' ',
        };

        let mut sprite = Sprite::new(animation);
        sprite.position = crate::animation::sprite::Position { row: 0, col: 0 };

        let composited = Compositor::composite(&screen, &sprite);

        assert_eq!(composited[0][0].character, '漢');
        assert_eq!(composited[0][1].character, WIDE_CONTINUATION);
        assert_eq!(composited[0][2].character, 'A');
    }
}
