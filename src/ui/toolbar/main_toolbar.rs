use wxdragon::{ArtClient, ArtId, ArtProvider, Frame, Size, ToolBar, ToolBarStyle};

use crate::{
    text,
    ui::{
        menu::{
            file::{ID_OPEN, ID_OPEN_FOLDER, ID_RELOAD, ID_SAVE_HTML},
            view::{
                ID_CLOSE_SPLIT, ID_COPY_RAW, ID_FONT_DOWN, ID_FONT_RESET, ID_FONT_UP, ID_LEFT_PANE,
                ID_RAW, ID_RIGHT_PANE, ID_SPLIT_HORIZONTAL, ID_SPLIT_VERTICAL, ID_SYNTAX,
            },
        },
        traits::atomic::AtomicWidget,
    },
};

pub(crate) struct MainToolBar {
    tool_bar: ToolBar,
}

impl AtomicWidget<ToolBar> for MainToolBar {
    fn get_widget(&self) -> &ToolBar {
        &self.tool_bar
    }
}

impl MainToolBar {
    pub fn new(frame: &Frame) -> Self {
        let tool_bar = Self::install_toolbar(frame);
        Self {
            tool_bar: tool_bar.unwrap(),
        }
    }

    fn install_toolbar(frame: &Frame) -> Option<ToolBar> {
        let toolbar = frame.create_tool_bar(Some(ToolBarStyle::Flat), 0)?;

        Self::add_tool(&toolbar, ID_OPEN, text::TOOL_OPEN, ArtId::FileOpen);
        Self::add_tool(
            &toolbar,
            ID_OPEN_FOLDER,
            text::TOOL_OPEN_FOLDER,
            ArtId::FolderOpen,
        );
        Self::add_tool(&toolbar, ID_RELOAD, text::TOOL_RELOAD, ArtId::Redo);
        Self::add_tool(
            &toolbar,
            ID_SAVE_HTML,
            text::TOOL_SAVE_HTML,
            ArtId::FileSave,
        );
        toolbar.add_separator();
        Self::add_tool(&toolbar, ID_RAW, text::TOOL_RAW, ArtId::ReportView);
        Self::add_tool(&toolbar, ID_COPY_RAW, text::TOOL_COPY, ArtId::Copy);
        Self::add_tool(&toolbar, ID_FONT_UP, text::TOOL_FONT_UP, ArtId::GoUp);
        Self::add_tool(&toolbar, ID_FONT_DOWN, text::TOOL_FONT_DOWN, ArtId::GoDown);
        Self::add_tool(&toolbar, ID_FONT_RESET, text::TOOL_FONT_RESET, ArtId::Undo);
        Self::add_tool(&toolbar, ID_SYNTAX, text::TOOL_SYNTAX, ArtId::Edit);
        toolbar.add_separator();
        Self::add_check_tool(&toolbar, ID_LEFT_PANE, text::TOOL_LEFT_PANE, ArtId::Folder);
        Self::add_check_tool(
            &toolbar,
            ID_RIGHT_PANE,
            text::TOOL_RIGHT_PANE,
            ArtId::ListView,
        );
        toolbar.add_separator();
        Self::add_tool(
            &toolbar,
            ID_SPLIT_HORIZONTAL,
            text::TOOL_SPLIT_HORIZONTAL,
            ArtId::GoDown,
        );
        Self::add_tool(
            &toolbar,
            ID_SPLIT_VERTICAL,
            text::TOOL_SPLIT_VERTICAL,
            ArtId::GoForward,
        );
        Self::add_tool(
            &toolbar,
            ID_CLOSE_SPLIT,
            text::TOOL_CLOSE_SPLIT,
            ArtId::CrossMark,
        );
        toolbar.realize();
        toolbar.toggle_tool(ID_LEFT_PANE, true);
        toolbar.toggle_tool(ID_RIGHT_PANE, true);

        Some(toolbar)
    }

    fn add_tool(toolbar: &ToolBar, id: i32, label: &str, art: ArtId) {
        if let Some(bitmap) =
            ArtProvider::get_bitmap(art, ArtClient::Toolbar, Some(Size::new(16, 16)))
        {
            toolbar.add_tool(id, label, &bitmap, label);
        }
    }

    fn add_check_tool(toolbar: &ToolBar, id: i32, label: &str, art: ArtId) {
        if let Some(bitmap) =
            ArtProvider::get_bitmap(art, ArtClient::Toolbar, Some(Size::new(16, 16)))
        {
            toolbar.add_check_tool(id, label, &bitmap, label);
        }
    }
}
