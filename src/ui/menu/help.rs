use wxdragon::{Menu, menus::menu::MenuBuilder};

use crate::{text, ui::traits::menu::SubMenu};

pub(crate) const ID_ABOUT: i32 = 4001;

pub(crate) struct HelpSubMenu {
    menu: Menu,
}

impl SubMenu for HelpSubMenu {
    fn prepare(builder: MenuBuilder) -> MenuBuilder {
        builder.append_item(ID_ABOUT, text::MENU_ABOUT, text::HELP_ABOUT)
    }

    fn get_menu(&self) -> &Menu {
        &self.menu
    }
}
