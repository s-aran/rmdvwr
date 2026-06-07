use wxdragon::{Menu, menus::menu::MenuBuilder};

use crate::{text, ui::traits::menu::SubMenu};

pub(crate) const ID_DEV_TOOLS: i32 = 2001;
pub(crate) struct DebugSubMenu {
    menu: Menu,
}

impl SubMenu for DebugSubMenu {
    fn prepare(builder: MenuBuilder) -> MenuBuilder {
        builder.append_item(ID_DEV_TOOLS, text::MENU_DEVTOOLS, text::HELP_DEVTOOLS)
    }

    fn get_menu(&self) -> &Menu {
        &self.menu
    }
}
