use wxdragon::{Menu, menus::menu::MenuBuilder};

use crate::{text, ui::traits::menu::SubMenu};

pub(crate) const ID_OPEN: i32 = 1001;
pub(crate) const ID_RELOAD: i32 = 1002;
pub(crate) const ID_CSS: i32 = 1003;
pub(crate) const ID_SAVE_HTML: i32 = 1004;
pub(crate) const ID_EXIT: i32 = 1005;
pub(crate) const ID_OPEN_FOLDER: i32 = 1023;

pub(crate) struct FileSubMenu {
    menu: Menu,
}

impl SubMenu for FileSubMenu {
    fn prepare(builder: MenuBuilder) -> MenuBuilder {
        builder
            .append_item(ID_OPEN, text::MENU_OPEN, text::HELP_OPEN)
            .append_item(
                ID_OPEN_FOLDER,
                text::MENU_OPEN_FOLDER,
                text::HELP_OPEN_FOLDER,
            )
            .append_item(ID_RELOAD, text::MENU_RELOAD, text::HELP_RELOAD)
            .append_item(ID_CSS, text::MENU_LOAD_CSS, text::HELP_LOAD_CSS)
            .append_item(ID_SAVE_HTML, text::MENU_SAVE_HTML, text::HELP_SAVE_HTML)
            .append_separator()
            .append_item(ID_EXIT, text::MENU_EXIT, text::HELP_EXIT)
    }

    fn get_menu(&self) -> &Menu {
        &self.menu
    }
}
