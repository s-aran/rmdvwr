use wxdragon::{Menu, menus::menu::MenuBuilder};

use crate::ui::traits::atomic::AtomicWidget;

pub(crate) trait SubMenu {
    fn prepare(builder: MenuBuilder) -> MenuBuilder;

    fn build() -> Menu {
        let builder = Self::prepare(Menu::builder());
        builder.build()
    }

    fn get_menu(&self) -> &Menu;
}

impl<T: SubMenu> AtomicWidget<Menu> for T {
    fn get_widget(&self) -> &Menu {
        &self.get_menu()
    }
}
