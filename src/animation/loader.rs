use std::path::Path;

use crate::animation::embedded::EMBEDDED_ANIMATIONS;
use crate::animation::sprite::Animation;
use crate::error::{Result, TermmateError};

/// Wrapper for TOML animation file
#[derive(serde::Deserialize)]
struct AnimationFile {
    animation: AnimationMeta,
    frames: Vec<FrameEntry>,
}

#[derive(serde::Deserialize)]
struct AnimationMeta {
    name: String,
    #[serde(default = "default_fps")]
    fps: f32,
    #[serde(default)]
    loop_mode: String,
    #[serde(default = "default_transparent")]
    transparent_char: char,
}

#[derive(serde::Deserialize)]
struct FrameEntry {
    lines: String,
}

fn default_fps() -> f32 {
    10.0
}

fn default_transparent() -> char {
    ' '
}

/// Convert escape sequences like \x1b to actual bytes
fn unescape_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.peek() {
                Some(&'x') => {
                    chars.next(); // consume 'x'
                    // Read two hex digits
                    let mut hex = String::new();
                    for _ in 0..2 {
                        if let Some(&c) = chars.peek() {
                            if c.is_ascii_hexdigit() {
                                hex.push(c);
                                chars.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if hex.len() == 2 {
                        if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                            result.push(byte as char);
                        } else {
                            result.push_str("\\x");
                            result.push_str(&hex);
                        }
                    } else {
                        result.push_str("\\x");
                        result.push_str(&hex);
                    }
                }
                Some(&'n') => {
                    chars.next();
                    result.push('\n');
                }
                Some(&'r') => {
                    chars.next();
                    result.push('\r');
                }
                Some(&'t') => {
                    chars.next();
                    result.push('\t');
                }
                Some(&'\\') => {
                    chars.next();
                    result.push('\\');
                }
                _ => {
                    result.push(ch);
                }
            }
        } else {
            result.push(ch);
        }
    }

    result
}

/// Load animation from a TOML file
pub fn load_animation<P: AsRef<Path>>(path: P) -> Result<Animation> {
    let path = path.as_ref();
    let content = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            TermmateError::AnimationNotFound(path.display().to_string())
        } else {
            TermmateError::Io(e)
        }
    })?;

    parse_animation(&content, path)
}

/// Parse animation from TOML string
pub fn parse_animation<P: AsRef<Path>>(content: &str, path: P) -> Result<Animation> {
    let path_str = path.as_ref().display().to_string();

    let file: AnimationFile =
        toml::from_str(content).map_err(|e| TermmateError::AnimationFormat {
            path: path_str.clone(),
            message: e.to_string(),
        })?;

    if file.frames.is_empty() {
        return Err(TermmateError::AnimationFormat {
            path: path_str,
            message: "Animation must have at least one frame".to_string(),
        });
    }

    let loop_mode = match file.animation.loop_mode.to_lowercase().as_str() {
        "once" => crate::animation::sprite::LoopMode::Once,
        "ping_pong" | "pingpong" => crate::animation::sprite::LoopMode::PingPong,
        _ => crate::animation::sprite::LoopMode::Loop,
    };

    let frames = file
        .frames
        .into_iter()
        .map(|f| crate::animation::sprite::Frame {
            lines: f
                .lines
                .lines()
                .map(|line| unescape_ansi(line))
                .collect(),
        })
        .collect();

    Ok(Animation {
        name: file.animation.name,
        fps: file.animation.fps,
        loop_mode,
        transparent_char: file.animation.transparent_char,
        frames,
    })
}

/// Find animation by name in the animations directory
pub fn find_animation<P: AsRef<Path>>(name: &str, animations_dir: P) -> Result<Animation> {
    let dir = animations_dir.as_ref();

    // Try exact path first
    let exact_path = Path::new(name);
    let looks_like_path =
        exact_path.is_absolute() || name.contains(std::path::MAIN_SEPARATOR) || name.contains('/');
    let looks_like_toml = name.ends_with(".toml");
    if (looks_like_path || looks_like_toml) && exact_path.exists() {
        return load_animation(exact_path);
    }

    // Try relative to animations_dir with .toml extension
    let with_ext = dir.join(format!("{}.toml", name));
    if with_ext.exists() {
        return load_animation(&with_ext);
    }

    // Try relative without extension
    let without_ext = dir.join(name);
    if without_ext.exists() {
        return load_animation(&without_ext);
    }

    // Try embedded animations (built from assets/animations at compile time)
    if let Some((stem, content)) = embedded_animation_content(name) {
        return parse_animation(content, format!("embedded:{stem}.toml"));
    }

    Err(TermmateError::AnimationNotFound(name.to_string()))
}

fn embedded_animation_content(name: &str) -> Option<(&'static str, &'static str)> {
    let key = name.strip_suffix(".toml").unwrap_or(name);
    EMBEDDED_ANIMATIONS
        .iter()
        .find(|(stem, _)| *stem == key)
        .copied()
}

/// Get the built-in default animation
pub fn default_animation() -> Animation {
    Animation {
        name: "neko".to_string(),
        fps: 4.0,
        loop_mode: crate::animation::sprite::LoopMode::Loop,
        transparent_char: ' ',
        frames: vec![
            crate::animation::sprite::Frame {
                lines: vec![
                    "  /\\_/\\  ".to_string(),
                    " ( o.o ) ".to_string(),
                    "  > ^ <  ".to_string(),
                ],
            },
            crate::animation::sprite::Frame {
                lines: vec![
                    "  /\\_/\\  ".to_string(),
                    " ( -.- ) ".to_string(),
                    "  > ^ <  ".to_string(),
                ],
            },
            crate::animation::sprite::Frame {
                lines: vec![
                    "  /\\_/\\  ".to_string(),
                    " ( o.o ) ".to_string(),
                    "  > ^ <  ".to_string(),
                ],
            },
            crate::animation::sprite::Frame {
                lines: vec![
                    "  /\\_/\\  ".to_string(),
                    " ( ^.^ ) ".to_string(),
                    "  > ^ <  ".to_string(),
                ],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_animation() {
        let toml = r#"
[animation]
name = "test"
fps = 10.0
loop_mode = "loop"
transparent_char = " "

[[frames]]
lines = '''
ABC
DEF
'''

[[frames]]
lines = '''
123
456
'''
"#;

        let anim = parse_animation(toml, "test.toml").unwrap();
        assert_eq!(anim.name, "test");
        assert_eq!(anim.frames.len(), 2);
        assert_eq!(anim.fps, 10.0);
    }


    #[test]
    fn test_default_animation() {
        let anim = default_animation();
        assert_eq!(anim.name, "neko");
        assert!(!anim.frames.is_empty());
    }

    #[test]
    fn test_unescape_ansi() {
        // Test \x1b escape
        assert_eq!(unescape_ansi(r"\x1b[31m"), "\x1b[31m");

        // Test multiple escapes
        assert_eq!(
            unescape_ansi(r"\x1b[38;5;196mR\x1b[0m"),
            "\x1b[38;5;196mR\x1b[0m"
        );

        // Test no escapes
        assert_eq!(unescape_ansi("hello"), "hello");

        // Test other escapes
        assert_eq!(unescape_ansi(r"\n\t\\"), "\n\t\\");
    }
}
