use wxdragon::{Frame, Menu, MenuBar, Size};

use crate::{
    text,
    ui::{
        menu::{
            file::FileSubMenu,
            help::HelpSubMenu,
            view::{ID_LEFT_PANE, ID_RIGHT_PANE, ViewSubMenu},
        },
        menubar::MainMenu,
        traits::{atomic::AtomicWidget, menu::SubMenu},
    },
};

pub(crate) const ID_THEME_LIGHT: i32 = 3001;
pub(crate) const ID_THEME_DARK: i32 = 3002;
pub(crate) const ID_THEME_SYSTEM: i32 = 3003;
pub(crate) const MIN_FONT_SIZE: i32 = 12;
pub(crate) const MAX_FONT_SIZE: i32 = 32;
pub(crate) const DEFAULT_FONT_SIZE: i32 = 16;
pub(crate) const TREE_ICON_FOLDER: i32 = 0;
pub(crate) const TREE_ICON_DOCUMENT: i32 = 1;
pub(crate) const TREE_ICON_OTHER: i32 = 2;

pub(crate) struct MainFrame {
    frame: Frame,
    main_menu: MainMenu,
}

impl AtomicWidget<Frame> for MainFrame {
    fn get_widget(&self) -> &Frame {
        &self.frame
    }
}

impl MainFrame {
    pub fn new() -> Self {
        let frame = Frame::builder()
            .with_title(text::APP_TITLE)
            .with_size(Size::new(1180, 760))
            .build();

        let menu_bar = Self::install_menu_bar();
        frame.set_menu_bar(menu_bar);
        let main_menu = MainMenu::new(frame.get_menu_bar().expect("menu bar should be attached"));

        Self { frame, main_menu }
    }

    pub fn get_menu_bar(&self) -> std::rc::Rc<MenuBar> {
        self.main_menu.clone_widgets()
    }

    fn install_menu_bar() -> MenuBar {
        let file_menu = FileSubMenu::build();
        let view_menu = ViewSubMenu::build();
        let theme_menu = Menu::builder()
            .append_radio_item(
                ID_THEME_SYSTEM,
                text::MENU_THEME_SYSTEM,
                text::HELP_THEME_SYSTEM,
            )
            .append_radio_item(
                ID_THEME_LIGHT,
                text::MENU_THEME_LIGHT,
                text::HELP_THEME_LIGHT,
            )
            .append_radio_item(ID_THEME_DARK, text::MENU_THEME_DARK, text::HELP_THEME_DARK)
            .build();
        let help_menu = HelpSubMenu::build();
        let builder = MenuBar::builder()
            .append(file_menu, text::MENU_FILE)
            .append(view_menu, text::MENU_VIEW);

        #[cfg(debug_assertions)]
        let builder = {
            use crate::ui::menu::debug::DebugSubMenu;

            let debug_menu = DebugSubMenu::build();
            builder.append(debug_menu, text::MENU_DEBUG)
        };

        let menu_bar = builder
            .append(theme_menu, text::MENU_THEME)
            .append(help_menu, text::MENU_HELP)
            .build();
        menu_bar.check_item(ID_LEFT_PANE, true);
        menu_bar.check_item(ID_RIGHT_PANE, true);

        menu_bar
    }
}
