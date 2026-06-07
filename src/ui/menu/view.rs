use wxdragon::{Menu, menus::menu::MenuBuilder};

use crate::{text, ui::traits::menu::SubMenu};

pub(crate) const ID_RAW: i32 = 1006;
pub(crate) const ID_COPY_RAW: i32 = 1007;
pub(crate) const ID_FONT_UP: i32 = 1008;
pub(crate) const ID_FONT_DOWN: i32 = 1009;
pub(crate) const ID_SYNTAX: i32 = 1010;
pub(crate) const ID_LEFT_PANE: i32 = 1011;
pub(crate) const ID_RIGHT_PANE: i32 = 1012;
pub(crate) const ID_SPLIT_HORIZONTAL: i32 = 1013;
pub(crate) const ID_SPLIT_VERTICAL: i32 = 1014;
pub(crate) const ID_CLOSE_SPLIT: i32 = 1015;
pub(crate) const ID_CLOSE_TAB: i32 = 1016;
pub(crate) const ID_CLOSE_ALL_TABS: i32 = 1017;
pub(crate) const ID_CLOSE_OTHER_TABS: i32 = 1018;
pub(crate) const ID_CLOSE_RIGHT_TABS: i32 = 1019;
pub(crate) const ID_LOCK_TAB: i32 = 1020;
pub(crate) const ID_UNLOCK_TAB: i32 = 1021;
pub(crate) const ID_FONT_RESET: i32 = 1022;

pub(crate) struct ViewSubMenu {
    menu: Menu,
}

impl SubMenu for ViewSubMenu {
    fn prepare(builder: MenuBuilder) -> MenuBuilder {
        builder
            .append_item(ID_RAW, text::MENU_RAW, text::HELP_RAW)
            .append_item(ID_SYNTAX, text::MENU_SYNTAX, text::HELP_SYNTAX)
            .append_item(ID_COPY_RAW, text::MENU_COPY_RAW, text::HELP_COPY_RAW)
            .append_item(ID_FONT_UP, text::MENU_FONT_UP, text::HELP_FONT_UP)
            .append_item(ID_FONT_DOWN, text::MENU_FONT_DOWN, text::HELP_FONT_DOWN)
            .append_item(ID_FONT_RESET, text::MENU_FONT_RESET, text::HELP_FONT_RESET)
            .append_separator()
            .append_check_item(ID_LEFT_PANE, text::MENU_LEFT_PANE, text::HELP_LEFT_PANE)
            .append_check_item(ID_RIGHT_PANE, text::MENU_RIGHT_PANE, text::HELP_RIGHT_PANE)
            .append_separator()
            .append_item(
                ID_SPLIT_HORIZONTAL,
                text::MENU_SPLIT_HORIZONTAL,
                text::HELP_SPLIT_HORIZONTAL,
            )
            .append_item(
                ID_SPLIT_VERTICAL,
                text::MENU_SPLIT_VERTICAL,
                text::HELP_SPLIT_VERTICAL,
            )
            .append_item(
                ID_CLOSE_SPLIT,
                text::MENU_CLOSE_SPLIT,
                text::HELP_CLOSE_SPLIT,
            )
            .append_separator()
            .append_item(ID_CLOSE_TAB, text::MENU_CLOSE_TAB, text::HELP_CLOSE_TAB)
            .append_item(
                ID_CLOSE_ALL_TABS,
                text::MENU_CLOSE_ALL_TABS,
                text::HELP_CLOSE_ALL_TABS,
            )
            .append_item(
                ID_CLOSE_OTHER_TABS,
                text::MENU_CLOSE_OTHER_TABS,
                text::HELP_CLOSE_OTHER_TABS,
            )
            .append_item(
                ID_CLOSE_RIGHT_TABS,
                text::MENU_CLOSE_RIGHT_TABS,
                text::HELP_CLOSE_RIGHT_TABS,
            )
            .append_item(ID_LOCK_TAB, text::MENU_LOCK_TAB, text::HELP_LOCK_TAB)
            .append_item(ID_UNLOCK_TAB, text::MENU_UNLOCK_TAB, text::HELP_UNLOCK_TAB)
    }

    fn get_menu(&self) -> &Menu {
        &self.menu
    }
}
