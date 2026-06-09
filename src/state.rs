use std::path::PathBuf;
use std::time::SystemTime;

use crate::ui::main_frame::DEFAULT_FONT_SIZE;

#[derive(Clone)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    pub anchor: String,
}

pub struct ViewerState {
    pub markdown_path: Option<PathBuf>,
    pub tree_root_path: Option<PathBuf>,
    pub dropped_document: Option<DroppedDocument>,
    pub css_path: Option<PathBuf>,
    pub theme: Theme,
    pub last_modified: Option<SystemTime>,
    pub markdown_source: String,
    pub headings: Vec<Heading>,
    pub outline_indices: Vec<usize>,
    pub outline_level: u8,
    pub raw_mode: bool,
    pub syntax_highlight: bool,
    pub font_size: i32,
    pub show_left_pane: bool,
    pub show_right_pane: bool,
    pub show_all_files: bool,
    pub rendered_html_path: Option<PathBuf>,
}

pub struct DroppedDocument {
    pub name: String,
    pub content: String,
}

#[derive(Clone, Copy, Default)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        }
    }
}

impl Default for ViewerState {
    fn default() -> Self {
        Self {
            markdown_path: None,
            tree_root_path: None,
            dropped_document: None,
            css_path: None,
            theme: Theme::System,
            last_modified: None,
            markdown_source: String::new(),
            headings: Vec::new(),
            outline_indices: Vec::new(),
            outline_level: 6,
            raw_mode: false,
            syntax_highlight: true,
            font_size: DEFAULT_FONT_SIZE,
            show_left_pane: true,
            show_right_pane: true,
            show_all_files: false,
            rendered_html_path: None,
        }
    }
}
