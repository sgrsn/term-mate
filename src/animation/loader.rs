use std::path::Path;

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
    lines: Vec<String>,
}

fn default_fps() -> f32 {
    10.0
}

fn default_transparent() -> char {
    ' '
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
        .map(|f| crate::animation::sprite::Frame { lines: f.lines })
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
    if exact_path.is_absolute() && exact_path.exists() {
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

    Err(TermmateError::AnimationNotFound(name.to_string()))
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
lines = ["ABC", "DEF"]

[[frames]]
lines = ["123", "456"]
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
}
