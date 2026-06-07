use std::rc::Rc;

use wxdragon::MenuBar;

use crate::ui::traits::atomic::AtomicWidget;

pub(crate) struct MainMenu {
    main_menu: Rc<MenuBar>,
}

impl AtomicWidget<MenuBar> for MainMenu {
    fn get_widget(&self) -> &MenuBar {
        &self.main_menu
    }
}

impl MainMenu {
    pub(crate) fn new(menu: MenuBar) -> Self {
        Self {
            main_menu: Rc::new(menu),
        }
    }

    pub fn clone_widgets(&self) -> Rc<MenuBar> {
        self.main_menu.clone()
    }
}
