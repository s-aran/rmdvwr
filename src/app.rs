use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::Value;
use wxdragon::art_provider::{ArtClient, ArtId, ArtProvider};
use wxdragon::dialogs::dir_dialog::{DirDialog, DirDialogStyle};
use wxdragon::event::{TreeEvents, WebViewEvents};
use wxdragon::prelude::*;
use wxdragon::widgets::{Notebook, WebView};

use crate::rendering::{
    empty_page, error_page, file_modified, is_markdown_path, load_document, load_document_content,
    show_html,
};
use crate::state::{DroppedDocument, Theme, ViewerState};
use crate::text;
use crate::ui::main_frame::{
    DEFAULT_FONT_SIZE, ID_THEME_DARK, ID_THEME_LIGHT, ID_THEME_SYSTEM, MAX_FONT_SIZE,
    MIN_FONT_SIZE, MainFrame, TREE_ICON_DOCUMENT, TREE_ICON_FOLDER, TREE_ICON_OTHER,
};
#[cfg(debug_assertions)]
use crate::ui::menu::debug::ID_DEV_TOOLS;
use crate::ui::menu::file::{ID_CSS, ID_EXIT, ID_OPEN, ID_OPEN_FOLDER, ID_RELOAD, ID_SAVE_HTML};
use crate::ui::menu::help::ID_ABOUT;
use crate::ui::menu::view::{
    ID_CLOSE_ALL_TABS, ID_CLOSE_OTHER_TABS, ID_CLOSE_RIGHT_TABS, ID_CLOSE_SPLIT, ID_CLOSE_TAB,
    ID_COPY_RAW, ID_FONT_DOWN, ID_FONT_RESET, ID_FONT_UP, ID_LEFT_PANE, ID_LOCK_TAB, ID_RAW,
    ID_RIGHT_PANE, ID_SPLIT_HORIZONTAL, ID_SPLIT_VERTICAL, ID_SYNTAX, ID_UNLOCK_TAB,
};
use crate::ui::toolbar::main_toolbar::MainToolBar;
use crate::ui::traits::atomic::AtomicWidget;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SplitMode {
    None,
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy)]
enum BrowserSide {
    Primary,
    Secondary,
}

#[derive(Clone, Copy)]
enum TreeUpdate {
    KeepRoot,
    RefreshRoot,
}

#[derive(Clone)]
struct Ui {
    frame: Frame,
    menu_bar: Rc<MenuBar>,
    browser_splitter: SplitterWindow,
    primary_tabs: Notebook,
    secondary_tabs: Notebook,
    primary_viewer: WebView,
    secondary_viewer: WebView,
    primary_extra_viewers: Rc<RefCell<Vec<WebView>>>,
    secondary_extra_viewers: Rc<RefCell<Vec<WebView>>>,
    primary_tab_paths: Rc<RefCell<Vec<Option<PathBuf>>>>,
    secondary_tab_paths: Rc<RefCell<Vec<Option<PathBuf>>>>,
    primary_locked_tabs: Rc<RefCell<Vec<bool>>>,
    secondary_locked_tabs: Rc<RefCell<Vec<bool>>>,
    status: StatusBar,
    left_panel: Panel,
    right_panel: Panel,
    tree: TreeCtrl,
    all_files_check: CheckBox,
    suppress_tree_selection: Rc<RefCell<bool>>,
    outline_slider: Slider,
    outline_label: StaticText,
    outline_list: ListBox,
    split_mode: Rc<RefCell<SplitMode>>,
}

pub fn run() {
    let _ = wxdragon::main(|_| {
        let main_frame = MainFrame::new();
        let frame = main_frame.get_widget();

        MainToolBar::new(frame);

        let status = StatusBar::builder(&frame).build();
        status.set_status_text(text::STATUS_SELECT_MARKDOWN, 0);

        let root = BoxSizer::builder(Orientation::Vertical).build();
        let main_panel = Panel::builder(frame).build();
        let main_sizer = BoxSizer::builder(Orientation::Horizontal).build();

        let left_panel = Panel::builder(&main_panel).build();
        left_panel.set_min_size(Size::new(230, 120));
        let left_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let all_files_check = CheckBox::builder(&left_panel)
            .with_label(text::CHECK_ALL_FILES)
            .build();
        let tree = TreeCtrl::builder(&left_panel).build();
        install_tree_icons(&tree);
        left_sizer.add(&all_files_check, 0, SizerFlag::Expand, 4);
        left_sizer.add(&tree, 1, SizerFlag::Expand, 0);
        left_panel.set_sizer(left_sizer, true);

        let center_panel = Panel::builder(&main_panel).build();
        let center_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let browser_splitter = SplitterWindow::builder(&center_panel).build();
        browser_splitter.set_minimum_pane_size(160);

        let primary_tabs = Notebook::builder(&browser_splitter).build();
        let primary_page = Panel::builder(&primary_tabs).build();
        let primary_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let primary_viewer = WebView::builder(&primary_page).build();
        #[cfg(debug_assertions)]
        primary_viewer.enable_access_to_dev_tools(true);
        #[cfg(debug_assertions)]
        primary_viewer.enable_context_menu(true);
        primary_viewer.add_script_message_handler("rmdvwr");
        show_html(&primary_viewer, &empty_page(&ViewerState::default()));
        primary_sizer.add(&primary_viewer, 1, SizerFlag::Expand, 0);
        primary_page.set_sizer(primary_sizer, true);
        primary_tabs.add_page(&primary_page, text::TAB_PREVIEW, true, None);

        let secondary_tabs = Notebook::builder(&browser_splitter).build();
        let secondary_page = Panel::builder(&secondary_tabs).build();
        let secondary_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let secondary_viewer = WebView::builder(&secondary_page).build();
        #[cfg(debug_assertions)]
        secondary_viewer.enable_access_to_dev_tools(true);
        #[cfg(debug_assertions)]
        secondary_viewer.enable_context_menu(true);
        secondary_viewer.add_script_message_handler("rmdvwr");
        show_html(&secondary_viewer, &empty_page(&ViewerState::default()));
        secondary_sizer.add(&secondary_viewer, 1, SizerFlag::Expand, 0);
        secondary_page.set_sizer(secondary_sizer, true);
        secondary_tabs.add_page(&secondary_page, text::TAB_PREVIEW, true, None);

        browser_splitter.initialize(&primary_tabs);
        center_sizer.add(&browser_splitter, 1, SizerFlag::Expand, 0);
        center_panel.set_sizer(center_sizer, true);

        let right_panel = Panel::builder(&main_panel).build();
        right_panel.set_min_size(Size::new(250, 120));
        let right_sizer = BoxSizer::builder(Orientation::Vertical).build();
        let outline_label = StaticText::builder(&right_panel)
            .with_label(text::OUTLINE_DEFAULT_LABEL)
            .build();
        let outline_slider = Slider::builder(&right_panel)
            .with_value(6)
            .with_min_value(1)
            .with_max_value(6)
            .build();
        let outline_list = ListBox::builder(&right_panel).build();
        right_sizer.add(&outline_label, 0, SizerFlag::Expand, 4);
        right_sizer.add(&outline_slider, 0, SizerFlag::Expand, 4);
        right_sizer.add(&outline_list, 1, SizerFlag::Expand, 0);
        right_panel.set_sizer(right_sizer, true);

        main_sizer.add(&left_panel, 0, SizerFlag::Expand, 0);
        main_sizer.add(&center_panel, 1, SizerFlag::Expand, 0);
        main_sizer.add(&right_panel, 0, SizerFlag::Expand, 0);
        main_panel.set_sizer(main_sizer, true);
        root.add(&main_panel, 1, SizerFlag::Expand, 0);
        frame.set_sizer(root, true);

        let ui = Ui {
            frame: frame.clone(),
            menu_bar: main_frame.get_menu_bar(),
            browser_splitter,
            primary_tabs,
            secondary_tabs,
            primary_viewer: primary_viewer.clone(),
            secondary_viewer: secondary_viewer.clone(),
            primary_extra_viewers: Rc::new(RefCell::new(Vec::new())),
            secondary_extra_viewers: Rc::new(RefCell::new(Vec::new())),
            primary_tab_paths: Rc::new(RefCell::new(vec![None])),
            secondary_tab_paths: Rc::new(RefCell::new(vec![None])),
            primary_locked_tabs: Rc::new(RefCell::new(Vec::new())),
            secondary_locked_tabs: Rc::new(RefCell::new(Vec::new())),
            status: status.clone(),
            left_panel: left_panel.clone(),
            right_panel: right_panel.clone(),
            tree: tree.clone(),
            all_files_check: all_files_check.clone(),
            suppress_tree_selection: Rc::new(RefCell::new(false)),
            outline_slider: outline_slider.clone(),
            outline_label: outline_label.clone(),
            outline_list: outline_list.clone(),
            split_mode: Rc::new(RefCell::new(SplitMode::None)),
        };
        let state = Rc::new(RefCell::new(ViewerState::default()));

        rebuild_file_tree(&ui, &state.borrow(), None);
        update_toolbar_toggles(&ui, &state.borrow());
        install_events(&ui, &state);

        let reload_ui = ui.clone();
        let reload_state = Rc::clone(&state);
        let auto_reload_timer = Timer::new(frame);
        auto_reload_timer.on_tick(move |_| {
            refresh_if_changed(&reload_ui, &reload_state);
        });
        auto_reload_timer.start(1000, false);
        std::mem::forget(auto_reload_timer);

        frame.show(true);
        frame.centre();
    });
}

fn install_tree_icons(tree: &TreeCtrl) {
    let image_list = ImageList::new(16, 16, true, 3);
    for art in [ArtId::Folder, ArtId::ReportView, ArtId::NormalFile] {
        if let Some(bitmap) =
            ArtProvider::get_bitmap(art, ArtClient::Toolbar, Some(Size::new(16, 16)))
        {
            image_list.add_bitmap(&bitmap);
        }
    }
    tree.set_image_list(image_list);
}

fn install_events(ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let menu_ui = ui.clone();
    let menu_state = Rc::clone(state);
    ui.frame.on_menu_selected(move |event| {
        handle_command(event.get_id(), &menu_ui, &menu_state);
    });

    let tree_ui = ui.clone();
    let tree_state = Rc::clone(state);
    ui.tree.on_selection_changed(move |event| {
        if *tree_ui.suppress_tree_selection.borrow() {
            return;
        }
        let Some(item) = event.get_item() else {
            return;
        };
        let Some(data) = tree_ui.tree.get_custom_data(&item) else {
            return;
        };
        let Some(path) = data.downcast_ref::<PathBuf>() else {
            return;
        };
        if path.is_dir() {
            return;
        }
        if !is_markdown_path(path) {
            tree_ui
                .status
                .set_status_text(text::STATUS_NON_MARKDOWN_NOT_RENDERED, 0);
            return;
        }
        open_markdown_path_to(
            path.clone(),
            &tree_ui,
            &tree_state,
            BrowserSide::Primary,
            TreeUpdate::KeepRoot,
        );
    });

    let middle_ui = ui.clone();
    let middle_state = Rc::clone(state);
    ui.tree.on_mouse_middle_down(move |event| {
        let WindowEventData::MouseButton(mouse_event) = event else {
            return;
        };
        let Some(point) = mouse_event.get_position() else {
            return;
        };
        let (Some(item), _) = middle_ui.tree.hit_test(point) else {
            return;
        };
        let Some(data) = middle_ui.tree.get_custom_data(&item) else {
            return;
        };
        let Some(path) = data.downcast_ref::<PathBuf>() else {
            return;
        };
        if path.is_dir() || !is_markdown_path(path) {
            return;
        }
        open_markdown_path_in_new_tab(
            path.clone(),
            &middle_ui,
            &middle_state,
            BrowserSide::Primary,
            TreeUpdate::KeepRoot,
        );
    });

    let drag_tree = ui.tree;
    ui.tree.on_begin_drag(move |event| {
        let Some(item) = event.get_item() else {
            return;
        };
        let Some(data) = drag_tree.get_custom_data(&item) else {
            return;
        };
        let Some(path) = data.downcast_ref::<PathBuf>() else {
            return;
        };
        if path.is_dir() || !is_markdown_path(path) {
            return;
        }
        let mut data = FileDataObject::new();
        data.add_file(&path.to_string_lossy());
        let source = DropSource::new(&drag_tree);
        source.set_data(&data);
        let _ = source.do_drag_drop(false);
    });

    let expand_ui = ui.clone();
    let expand_state = Rc::clone(state);
    ui.tree.on_item_expanding(move |event| {
        let Some(item) = event.get_item() else {
            return;
        };
        let Some(data) = expand_ui.tree.get_custom_data(&item) else {
            return;
        };
        let Some(path) = data.downcast_ref::<PathBuf>() else {
            return;
        };
        if path.is_dir() {
            expand_ui.tree.delete_children(&item);
            populate_tree_dir(
                &expand_ui.tree,
                &item,
                path,
                expand_state.borrow().show_all_files,
            );
        }
    });

    let check_ui = ui.clone();
    let check_state = Rc::clone(state);
    ui.all_files_check.on_toggled(move |event| {
        check_state.borrow_mut().show_all_files = event.is_checked();
        let state = check_state.borrow();
        rebuild_file_tree(&check_ui, &state, state.markdown_path.as_deref());
    });

    let slider_ui = ui.clone();
    let slider_state = Rc::clone(state);
    ui.outline_slider.on_slider(move |event| {
        let level = event.get_value();
        slider_state.borrow_mut().outline_level = level.clamp(1, 6) as u8;
        update_outline(&slider_ui, &mut slider_state.borrow_mut());
    });

    let outline_ui = ui.clone();
    let outline_state = Rc::clone(state);
    ui.outline_list.on_selection_changed(move |_| {
        let Some(selection) = outline_ui.outline_list.get_selection() else {
            return;
        };
        let state = outline_state.borrow();
        let Some(index) = state.outline_indices.get(selection as usize) else {
            return;
        };
        let Some(heading) = state.headings.get(*index) else {
            return;
        };
        let script = format!(
            "document.getElementById({})?.scrollIntoView({{block:'start'}});",
            serde_json::to_string(&heading.anchor).unwrap_or_default()
        );
        outline_ui.primary_viewer.run_script(&script);
        if *outline_ui.split_mode.borrow() != SplitMode::None {
            outline_ui.secondary_viewer.run_script(&script);
        }
    });

    install_browser_script_handler(&ui.primary_viewer, ui, state);
    install_browser_script_handler(&ui.secondary_viewer, ui, state);
    install_notebook_middle_close(&ui.primary_tabs, ui, BrowserSide::Primary);
    install_notebook_middle_close(&ui.secondary_tabs, ui, BrowserSide::Secondary);
    install_notebook_page_changed(&ui.primary_tabs, ui, state, BrowserSide::Primary);
    install_notebook_page_changed(&ui.secondary_tabs, ui, state, BrowserSide::Secondary);
}

fn install_notebook_middle_close(notebook: &Notebook, ui: &Ui, side: BrowserSide) {
    let ui = ui.clone();
    let notebook = *notebook;
    notebook.on_mouse_middle_down(move |_| {
        close_selected_tab(&ui, side);
    });
}

fn install_notebook_page_changed(
    notebook: &Notebook,
    ui: &Ui,
    state: &Rc<RefCell<ViewerState>>,
    side: BrowserSide,
) {
    let ui = ui.clone();
    let state = Rc::clone(state);
    let notebook = *notebook;
    notebook.on_page_changed(move |_| {
        sync_selected_tab(ui.clone(), &state, side);
    });
}

fn install_browser_script_handler(viewer: &WebView, ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let script_ui = ui.clone();
    let script_state = Rc::clone(state);
    viewer.on_script_message_received(move |event| {
        if let Some(message) = event.get_string() {
            handle_script_message(&message, &script_ui, &script_state);
        }
    });
}

fn handle_command(id: i32, ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    match id {
        ID_OPEN => prompt_open_markdown(ui, state),
        ID_OPEN_FOLDER => prompt_open_folder(ui, state),
        ID_RELOAD => refresh_view(ui, &mut state.borrow_mut()),
        ID_CSS => {
            let dialog = FileDialog::builder(&ui.frame)
                .with_message(text::DIALOG_SELECT_CSS)
                .with_wildcard(text::CSS_FILTER)
                .build();
            dialog.show_modal();
            if let Some(path) = dialog.get_path() {
                state.borrow_mut().css_path = Some(PathBuf::from(path));
                refresh_view(ui, &mut state.borrow_mut());
            }
        }
        ID_SAVE_HTML => save_rendered_html(ui, &state.borrow()),
        ID_EXIT => ui.frame.close(false),
        ID_RAW => {
            let mut state = state.borrow_mut();
            state.raw_mode = !state.raw_mode;
            refresh_view(ui, &mut state);
        }
        ID_COPY_RAW => copy_raw(ui, &state.borrow()),
        ID_FONT_UP => {
            let mut state = state.borrow_mut();
            state.font_size = (state.font_size + 1).min(MAX_FONT_SIZE);
            refresh_view(ui, &mut state);
        }
        ID_FONT_DOWN => {
            let mut state = state.borrow_mut();
            state.font_size = (state.font_size - 1).max(MIN_FONT_SIZE);
            refresh_view(ui, &mut state);
        }
        ID_FONT_RESET => {
            let mut state = state.borrow_mut();
            state.font_size = DEFAULT_FONT_SIZE;
            refresh_view(ui, &mut state);
        }
        ID_SYNTAX => {
            let mut state = state.borrow_mut();
            state.syntax_highlight = !state.syntax_highlight;
            refresh_view(ui, &mut state);
        }
        ID_LEFT_PANE => {
            let mut state = state.borrow_mut();
            state.show_left_pane = !state.show_left_pane;
            apply_pane_visibility(ui, &state);
        }
        ID_RIGHT_PANE => {
            let mut state = state.borrow_mut();
            state.show_right_pane = !state.show_right_pane;
            apply_pane_visibility(ui, &state);
        }
        ID_SPLIT_HORIZONTAL => split_browser(ui, SplitMode::Horizontal),
        ID_SPLIT_VERTICAL => split_browser(ui, SplitMode::Vertical),
        ID_CLOSE_SPLIT => close_browser_split(ui),
        ID_CLOSE_TAB => close_selected_tab(ui, BrowserSide::Primary),
        ID_CLOSE_ALL_TABS => close_all_tabs(ui, BrowserSide::Primary),
        ID_CLOSE_OTHER_TABS => close_other_tabs(ui, BrowserSide::Primary),
        ID_CLOSE_RIGHT_TABS => close_right_tabs(ui, BrowserSide::Primary),
        ID_LOCK_TAB => set_selected_tab_lock(ui, BrowserSide::Primary, true),
        ID_UNLOCK_TAB => set_selected_tab_lock(ui, BrowserSide::Primary, false),
        #[cfg(debug_assertions)]
        ID_DEV_TOOLS => {
            if ui.primary_viewer.show_dev_tools() {
                ui.status.set_status_text(text::STATUS_DEVTOOLS_OPENED, 0);
            } else {
                ui.status.set_status_text(text::STATUS_DEVTOOLS_FAILED, 0);
            }
        }
        ID_THEME_LIGHT => {
            state.borrow_mut().theme = Theme::Light;
            refresh_view(ui, &mut state.borrow_mut());
        }
        ID_THEME_DARK => {
            state.borrow_mut().theme = Theme::Dark;
            refresh_view(ui, &mut state.borrow_mut());
        }
        ID_THEME_SYSTEM => {
            state.borrow_mut().theme = Theme::System;
            refresh_view(ui, &mut state.borrow_mut());
        }
        ID_ABOUT => show_version_dialog(&ui.frame),
        _ => {}
    }
}

fn apply_pane_visibility(ui: &Ui, state: &ViewerState) {
    ui.left_panel.show(state.show_left_pane);
    ui.right_panel.show(state.show_right_pane);
    update_toolbar_toggles(ui, state);
    ui.frame.layout();
}

fn split_browser(ui: &Ui, mode: SplitMode) {
    let current = *ui.split_mode.borrow();
    if current == mode {
        return;
    }
    if current != SplitMode::None {
        ui.browser_splitter.unsplit(Some(&ui.secondary_tabs));
    }
    let ok = match mode {
        SplitMode::None => true,
        SplitMode::Horizontal => {
            ui.browser_splitter
                .split_horizontally(&ui.primary_tabs, &ui.secondary_tabs, 0)
        }
        SplitMode::Vertical => {
            ui.browser_splitter
                .split_vertically(&ui.primary_tabs, &ui.secondary_tabs, 0)
        }
    };
    if ok {
        *ui.split_mode.borrow_mut() = mode;
        ui.frame.layout();
    }
}

fn close_browser_split(ui: &Ui) {
    if *ui.split_mode.borrow() == SplitMode::None {
        return;
    }
    if ui.browser_splitter.unsplit(Some(&ui.secondary_tabs)) {
        *ui.split_mode.borrow_mut() = SplitMode::None;
        ui.frame.layout();
    }
}

fn tab_parts(
    ui: &Ui,
    side: BrowserSide,
) -> (
    Notebook,
    Rc<RefCell<Vec<WebView>>>,
    Rc<RefCell<Vec<Option<PathBuf>>>>,
    Rc<RefCell<Vec<bool>>>,
) {
    match side {
        BrowserSide::Primary => (
            ui.primary_tabs,
            Rc::clone(&ui.primary_extra_viewers),
            Rc::clone(&ui.primary_tab_paths),
            Rc::clone(&ui.primary_locked_tabs),
        ),
        BrowserSide::Secondary => (
            ui.secondary_tabs,
            Rc::clone(&ui.secondary_extra_viewers),
            Rc::clone(&ui.secondary_tab_paths),
            Rc::clone(&ui.secondary_locked_tabs),
        ),
    }
}

fn close_selected_tab(ui: &Ui, side: BrowserSide) {
    let (notebook, viewers, paths, locks) = tab_parts(ui, side);
    let selection = notebook.selection();
    if selection <= 0 {
        return;
    }
    close_extra_tab(&notebook, &viewers, &paths, &locks, selection as usize);
}

fn close_all_tabs(ui: &Ui, side: BrowserSide) {
    let (notebook, viewers, paths, locks) = tab_parts(ui, side);
    let mut index = notebook.get_page_count();
    while index > 1 {
        index -= 1;
        close_extra_tab(&notebook, &viewers, &paths, &locks, index);
    }
}

fn close_other_tabs(ui: &Ui, side: BrowserSide) {
    let (notebook, viewers, paths, locks) = tab_parts(ui, side);
    let keep = notebook.selection();
    let mut index = notebook.get_page_count();
    while index > 1 {
        index -= 1;
        if keep >= 0 && index == keep as usize {
            continue;
        }
        close_extra_tab(&notebook, &viewers, &paths, &locks, index);
    }
}

fn close_right_tabs(ui: &Ui, side: BrowserSide) {
    let (notebook, viewers, paths, locks) = tab_parts(ui, side);
    let selection = notebook.selection();
    if selection < 0 {
        return;
    }
    let mut index = notebook.get_page_count();
    while index > selection as usize + 1 {
        index -= 1;
        close_extra_tab(&notebook, &viewers, &paths, &locks, index);
    }
}

fn close_extra_tab(
    notebook: &Notebook,
    viewers: &Rc<RefCell<Vec<WebView>>>,
    paths: &Rc<RefCell<Vec<Option<PathBuf>>>>,
    locks: &Rc<RefCell<Vec<bool>>>,
    page_index: usize,
) {
    if page_index == 0 {
        return;
    }
    let extra_index = page_index - 1;
    if locks.borrow().get(extra_index).copied().unwrap_or(false) {
        return;
    }
    if notebook.remove_page(page_index) {
        if extra_index < viewers.borrow().len() {
            viewers.borrow_mut().remove(extra_index);
        }
        if page_index < paths.borrow().len() {
            paths.borrow_mut().remove(page_index);
        }
        if extra_index < locks.borrow().len() {
            locks.borrow_mut().remove(extra_index);
        }
    }
}

fn set_selected_tab_lock(ui: &Ui, side: BrowserSide, locked: bool) {
    let (notebook, _, _, locks) = tab_parts(ui, side);
    let selection = notebook.selection();
    if selection <= 0 {
        return;
    }
    let extra_index = selection as usize - 1;
    let mut locks = locks.borrow_mut();
    if extra_index >= locks.len() {
        locks.resize(extra_index + 1, false);
    }
    locks[extra_index] = locked;
    update_tab_lock_label(&notebook, selection as usize, locked);
}

fn update_tab_lock_label(notebook: &Notebook, page_index: usize, locked: bool) {
    let _ = (notebook, page_index, locked);
}

fn update_toolbar_toggles(ui: &Ui, state: &ViewerState) {
    ui.menu_bar.check_item(ID_LEFT_PANE, state.show_left_pane);
    ui.menu_bar.check_item(ID_RIGHT_PANE, state.show_right_pane);
    // if let Some(toolbar) = ui.toolbar {
    //     toolbar.toggle_tool(ID_LEFT_PANE, state.show_left_pane);
    //     toolbar.toggle_tool(ID_RIGHT_PANE, state.show_right_pane);
    // }
}

fn rebuild_file_tree(ui: &Ui, state: &ViewerState, select_path: Option<&Path>) {
    let tree = &ui.tree;
    tree.delete_all_items();
    let root_path = file_tree_root_path(state);
    let label = root_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(text::WORKSPACE_FALLBACK_LABEL);
    let Some(root) = tree.add_root_with_data(
        label,
        root_path.clone(),
        Some(TREE_ICON_FOLDER),
        Some(TREE_ICON_FOLDER),
    ) else {
        return;
    };
    populate_tree_dir(tree, &root, &root_path, state.show_all_files);
    tree.expand(&root);
    if let Some(path) = select_path {
        select_tree_path(ui, &root, path);
    }
}

fn file_tree_root_path(state: &ViewerState) -> PathBuf {
    state.tree_root_path.clone().unwrap_or_else(|| {
        state
            .markdown_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    })
}

fn populate_tree_dir(tree: &TreeCtrl, parent: &TreeItemId, dir: &Path, show_all_files: bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries = entries.filter_map(Result::ok).collect::<Vec<_>>();
    entries.sort_by_key(|entry| {
        let path = entry.path();
        (
            !path.is_dir(),
            entry.file_name().to_string_lossy().to_lowercase(),
        )
    });
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "target" || name == ".git" {
            continue;
        }
        if path.is_dir() {
            if let Some(item) = tree.append_item_with_data(
                parent,
                &name,
                path.clone(),
                Some(TREE_ICON_FOLDER),
                Some(TREE_ICON_FOLDER),
            ) {
                if has_visible_tree_children(&path, show_all_files) {
                    tree.append_item_with_data(
                        &item,
                        "...",
                        path.clone(),
                        Some(TREE_ICON_OTHER),
                        Some(TREE_ICON_OTHER),
                    );
                }
            }
        } else if show_all_files || is_markdown_path(&path) {
            let icon = if is_markdown_path(&path) {
                TREE_ICON_DOCUMENT
            } else {
                TREE_ICON_OTHER
            };
            tree.append_item_with_data(parent, &name, path, Some(icon), Some(icon));
        }
    }
}

fn select_tree_path(ui: &Ui, root: &TreeItemId, path: &Path) {
    let Some(item) = find_tree_item_by_path(&ui.tree, root, path) else {
        return;
    };
    *ui.suppress_tree_selection.borrow_mut() = true;
    ui.tree.select_item(&item);
    ui.tree.ensure_visible(&item);
    *ui.suppress_tree_selection.borrow_mut() = false;
}

fn find_tree_item_by_path(tree: &TreeCtrl, item: &TreeItemId, target: &Path) -> Option<TreeItemId> {
    let data = tree.get_custom_data(item)?;
    let path = data.downcast_ref::<PathBuf>()?;
    if path == target {
        return Some(item.clone());
    }

    let mut child = tree.get_first_child(item).map(|(child, _)| child);
    while let Some(current) = child {
        if let Some(found) = find_tree_item_by_path(tree, &current, target) {
            return Some(found);
        }
        child = tree.get_next_sibling(&current);
    }
    None
}

fn has_visible_tree_children(dir: &Path, show_all_files: bool) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "target" || name == ".git" {
            return false;
        }
        path.is_dir() || show_all_files || is_markdown_path(&path)
    })
}

#[allow(dead_code)]
fn dropped_markdown_path(files: Vec<String>, ui: &Ui) -> Option<PathBuf> {
    if files.is_empty() {
        ui.status.set_status_text(text::STATUS_DROP_MARKDOWN, 0);
        return None;
    }

    let paths = files
        .into_iter()
        .filter_map(|file| {
            let file = file.trim();
            if file.is_empty() {
                None
            } else if file.starts_with("file://") {
                file_url_to_path(file)
            } else {
                Some(PathBuf::from(file))
            }
        })
        .collect::<Vec<_>>();
    if let Some(path) = paths.iter().find(|path| is_markdown_path(path)) {
        return Some(path.clone());
    }

    let first = paths
        .first()
        .and_then(|path| path.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("");
    ui.status
        .set_status_text(&format!("Markdownファイルではありません: {first}"), 0);
    None
}

fn prompt_open_markdown(ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let dialog = FileDialog::builder(&ui.frame)
        .with_message(text::DIALOG_SELECT_MARKDOWN)
        .with_wildcard(text::MARKDOWN_FILTER)
        .build();
    dialog.show_modal();
    if let Some(path) = dialog.get_path() {
        open_markdown_path_to(
            PathBuf::from(path),
            ui,
            state,
            BrowserSide::Primary,
            TreeUpdate::RefreshRoot,
        );
    }
}

fn prompt_open_folder(ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let default_path = file_tree_root_path(&state.borrow());
    let default_path = default_path.to_string_lossy().to_string();
    let dialog = DirDialog::builder(&ui.frame, text::DIALOG_SELECT_FOLDER, &default_path)
        .with_style(DirDialogStyle::MustExist.bits())
        .build();
    dialog.show_modal();
    let Some(path) = dialog.get_path().map(PathBuf::from) else {
        return;
    };
    open_folder_root(path, ui, state);
}

fn open_folder_root(path: PathBuf, ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    if !path.is_dir() {
        return;
    }
    {
        let mut state = state.borrow_mut();
        state.tree_root_path = Some(path);
        clear_current_document(&mut state);
    }
    set_current_tab_path(ui, BrowserSide::Primary, None);
    let state_ref = state.borrow();
    rebuild_file_tree(ui, &state_ref, None);
    drop(state_ref);
    refresh_view(ui, &mut state.borrow_mut());
}

fn clear_current_document(state: &mut ViewerState) {
    state.markdown_path = None;
    state.dropped_document = None;
    state.last_modified = None;
    state.markdown_source.clear();
    state.headings.clear();
    state.outline_indices.clear();
    state.rendered_html_path = None;
}

fn open_markdown_path_to(
    path: PathBuf,
    ui: &Ui,
    state: &Rc<RefCell<ViewerState>>,
    side: BrowserSide,
    tree_update: TreeUpdate,
) {
    if !is_markdown_path(&path) {
        ui.status
            .set_status_text(text::STATUS_NOT_MARKDOWN_NOT_RENDERED, 0);
        return;
    }
    let label = tab_label_for_path(&path);
    {
        let mut state = state.borrow_mut();
        state.last_modified = file_modified(&path);
        state.markdown_path = Some(path.clone());
        state.dropped_document = None;
        if matches!(tree_update, TreeUpdate::RefreshRoot) {
            state.tree_root_path = path.parent().map(Path::to_path_buf);
        }
    }
    set_current_tab_path(ui, side, Some(path));
    if matches!(tree_update, TreeUpdate::RefreshRoot) {
        let state = state.borrow();
        rebuild_file_tree(ui, &state, state.markdown_path.as_deref());
    }
    set_current_tab_label(ui, side, &label);
    refresh_view_to(ui, &mut state.borrow_mut(), side);
}

fn tab_label_for_path(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(text::TAB_PREVIEW)
        .to_string()
}

fn set_current_tab_label(ui: &Ui, side: BrowserSide, label: &str) {
    let _ = (ui, side, label);
}

fn tab_paths(ui: &Ui, side: BrowserSide) -> Rc<RefCell<Vec<Option<PathBuf>>>> {
    match side {
        BrowserSide::Primary => Rc::clone(&ui.primary_tab_paths),
        BrowserSide::Secondary => Rc::clone(&ui.secondary_tab_paths),
    }
}

fn selected_tab_index(ui: &Ui, side: BrowserSide) -> Option<usize> {
    let notebook = match side {
        BrowserSide::Primary => ui.primary_tabs,
        BrowserSide::Secondary => ui.secondary_tabs,
    };
    let selection = notebook.selection();
    (selection >= 0).then_some(selection as usize)
}

fn set_current_tab_path(ui: &Ui, side: BrowserSide, path: Option<PathBuf>) {
    let Some(index) = selected_tab_index(ui, side) else {
        return;
    };
    let paths = tab_paths(ui, side);
    let mut paths = paths.borrow_mut();
    if index >= paths.len() {
        paths.resize(index + 1, None);
    }
    paths[index] = path;
}

fn selected_tab_path(ui: &Ui, side: BrowserSide) -> Option<PathBuf> {
    let index = selected_tab_index(ui, side)?;
    tab_paths(ui, side).borrow().get(index).cloned().flatten()
}

fn sync_selected_tab(ui: Ui, state: &Rc<RefCell<ViewerState>>, side: BrowserSide) {
    let path = selected_tab_path(&ui, side);
    let old_root = file_tree_root_path(&state.borrow());
    let should_rebuild_tree = path
        .as_deref()
        .is_none_or(|path| !path.starts_with(&old_root));
    {
        let mut state = state.borrow_mut();
        state.markdown_path = path.clone();
        state.dropped_document = None;
        state.last_modified = path.as_deref().and_then(file_modified);
    }
    if should_rebuild_tree {
        let state = state.borrow();
        rebuild_file_tree(&ui, &state, state.markdown_path.as_deref());
    }
    refresh_view_to(&ui, &mut state.borrow_mut(), side);
}

fn open_markdown_path_in_new_tab(
    path: PathBuf,
    ui: &Ui,
    state: &Rc<RefCell<ViewerState>>,
    side: BrowserSide,
    tree_update: TreeUpdate,
) {
    if !is_markdown_path(&path) {
        return;
    }
    create_browser_tab(ui, state, side, tab_label_for_path(&path));
    open_markdown_path_to(path, ui, state, side, tree_update);
}

fn open_dropped_markdown(name: String, content: String, ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    {
        let mut state = state.borrow_mut();
        state.markdown_path = None;
        state.dropped_document = Some(DroppedDocument { name, content });
        state.last_modified = None;
    }
    set_current_tab_path(ui, BrowserSide::Primary, None);
    refresh_view(ui, &mut state.borrow_mut());
}

fn create_browser_tab(ui: &Ui, state: &Rc<RefCell<ViewerState>>, side: BrowserSide, label: String) {
    let notebook = match side {
        BrowserSide::Primary => ui.primary_tabs,
        BrowserSide::Secondary => ui.secondary_tabs,
    };
    let page = Panel::builder(&notebook).build();
    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    let viewer = WebView::builder(&page).build();
    #[cfg(debug_assertions)]
    viewer.enable_access_to_dev_tools(true);
    #[cfg(debug_assertions)]
    viewer.enable_context_menu(true);
    viewer.add_script_message_handler("rmdvwr");
    show_html(&viewer, &empty_page(&ViewerState::default()));
    sizer.add(&viewer, 1, SizerFlag::Expand, 0);
    page.set_sizer(sizer, true);
    notebook.add_page(&page, &label, true, None);
    install_browser_script_handler(&viewer, ui, state);

    match side {
        BrowserSide::Primary => {
            ui.primary_extra_viewers.borrow_mut().push(viewer);
            ui.primary_tab_paths.borrow_mut().push(None);
            ui.primary_locked_tabs.borrow_mut().push(false);
        }
        BrowserSide::Secondary => {
            ui.secondary_extra_viewers.borrow_mut().push(viewer);
            ui.secondary_tab_paths.borrow_mut().push(None);
            ui.secondary_locked_tabs.borrow_mut().push(false);
        }
    }
}

fn refresh_if_changed(ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let Some(path) = state.borrow().markdown_path.clone() else {
        return;
    };
    let Some(modified) = file_modified(&path) else {
        return;
    };
    if state.borrow().last_modified == Some(modified) {
        return;
    }
    state.borrow_mut().last_modified = Some(modified);
    refresh_view(ui, &mut state.borrow_mut());
}

fn handle_script_message(message: &str, ui: &Ui, state: &Rc<RefCell<ViewerState>>) {
    let Ok(value) = serde_json::from_str::<Value>(message) else {
        ui.status
            .set_status_text(text::STATUS_WEBVIEW_MESSAGE_PARSE_FAILED, 0);
        return;
    };

    match value.get("type").and_then(Value::as_str) {
        Some("drop-markdown") => {
            let Some(name) = value.get("name").and_then(Value::as_str) else {
                ui.status.set_status_text(text::STATUS_DROP_NAME_MISSING, 0);
                return;
            };
            let Some(content) = value.get("content").and_then(Value::as_str) else {
                ui.status
                    .set_status_text(text::STATUS_DROP_CONTENT_MISSING, 0);
                return;
            };
            if !is_markdown_path(Path::new(name)) {
                ui.status.set_status_text(text::STATUS_DROP_MARKDOWN, 0);
                return;
            }
            open_dropped_markdown(name.to_string(), content.to_string(), ui, state);
        }
        Some("app-command") => match value.get("command").and_then(Value::as_str) {
            Some("open") => prompt_open_markdown(ui, state),
            Some("reload") => refresh_view(ui, &mut state.borrow_mut()),
            Some("raw") => handle_command(ID_RAW, ui, state),
            Some("copy-raw") => handle_command(ID_COPY_RAW, ui, state),
            Some("font-up") => handle_command(ID_FONT_UP, ui, state),
            Some("font-down") => handle_command(ID_FONT_DOWN, ui, state),
            _ => {}
        },
        _ => {}
    }
}

#[allow(dead_code)]
fn dropped_path_from_browser(value: &str) -> Option<PathBuf> {
    value
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .find_map(|line| {
            if line.starts_with("file://") {
                file_url_to_path(line)
            } else {
                Some(PathBuf::from(line))
            }
        })
}

#[allow(dead_code)]
fn file_url_to_path(url: &str) -> Option<PathBuf> {
    let mut value = url.strip_prefix("file://")?.to_string();
    if let Some(stripped) = value.strip_prefix("localhost/") {
        value = stripped.to_string();
    }
    value = percent_decode_path(&value);
    if cfg!(windows) {
        if value.len() >= 3 && value.as_bytes().get(0) == Some(&b'/') && value.as_bytes()[2] == b':'
        {
            value.remove(0);
        }
        value = value.replace('/', "\\");
    }
    Some(PathBuf::from(value))
}

#[allow(dead_code)]
fn percent_decode_path(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[index + 1..index + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    output.push(byte);
                    index += 3;
                    continue;
                }
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn show_version_dialog(parent: &Frame) {
    let mut info = AboutDialogInfo::new();
    info.set_name(text::APP_TITLE);
    info.set_version(env!("CARGO_PKG_VERSION"));
    info.set_description(text::APP_DESCRIPTION);
    show_about_box(&info, Some(parent));
}

fn save_rendered_html(ui: &Ui, state: &ViewerState) {
    let Some(source) = state.rendered_html_path.as_ref() else {
        ui.status.set_status_text(text::STATUS_NO_RENDERED_HTML, 0);
        return;
    };
    let dialog = FileDialog::builder(&ui.frame)
        .with_message(text::DIALOG_SAVE_HTML)
        .with_wildcard(text::HTML_FILTER)
        .with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
        .build();
    dialog.show_modal();
    let Some(target) = dialog.get_path().map(PathBuf::from) else {
        return;
    };
    match fs::copy(source, &target) {
        Ok(_) => ui.status.set_status_text(text::STATUS_HTML_SAVED, 0),
        Err(_) => ui.status.set_status_text(text::STATUS_HTML_SAVE_FAILED, 0),
    }
}

fn refresh_view(ui: &Ui, state: &mut ViewerState) {
    refresh_view_to(ui, state, BrowserSide::Primary);
}

fn refresh_view_to(ui: &Ui, state: &mut ViewerState, side: BrowserSide) {
    let loaded = if let Some(path) = state.markdown_path.as_deref() {
        load_document(path, state.css_path.as_deref(), state)
    } else if let Some(document) = state.dropped_document.as_ref() {
        load_document_content(
            &document.name,
            &document.content,
            state.css_path.as_deref(),
            state,
        )
    } else {
        show_html_in_browser(ui, &empty_page(state), side);
        ui.status.set_status_text(text::STATUS_SELECT_MARKDOWN, 0);
        update_outline(ui, state);
        return;
    };

    match loaded {
        Ok(rendered) => {
            state.markdown_source = rendered.markdown;
            state.headings = rendered.headings;
            state.rendered_html_path = Some(rendered.html_path);
            load_url_in_browser(ui, &rendered.html_url, side);
            ui.status.set_status_text(&rendered.status, 0);
            update_outline(ui, state);
        }
        Err(error) => {
            show_html_in_browser(ui, &error_page(&error, state), side);
            ui.status.set_status_text(text::STATUS_LOAD_FAILED, 0);
            update_outline(ui, state);
        }
    }
}

fn current_viewer(ui: &Ui, side: BrowserSide) -> WebView {
    match side {
        BrowserSide::Primary => {
            let selection = ui.primary_tabs.selection();
            if selection <= 0 {
                ui.primary_viewer
            } else {
                ui.primary_extra_viewers
                    .borrow()
                    .get(selection as usize - 1)
                    .cloned()
                    .unwrap_or(ui.primary_viewer)
            }
        }
        BrowserSide::Secondary => {
            let selection = ui.secondary_tabs.selection();
            if selection <= 0 {
                ui.secondary_viewer
            } else {
                ui.secondary_extra_viewers
                    .borrow()
                    .get(selection as usize - 1)
                    .cloned()
                    .unwrap_or(ui.secondary_viewer)
            }
        }
    }
}

fn load_url_in_browser(ui: &Ui, url: &str, side: BrowserSide) {
    current_viewer(ui, side).load_url(url);
}

fn show_html_in_browser(ui: &Ui, html: &str, side: BrowserSide) {
    show_html(&current_viewer(ui, side), html);
}

fn update_outline(ui: &Ui, state: &mut ViewerState) {
    state.outline_indices.clear();
    ui.outline_list.clear();
    ui.outline_label
        .set_label(&text::outline_label(state.outline_level));
    for (index, heading) in state.headings.iter().enumerate() {
        if heading.level <= state.outline_level {
            state.outline_indices.push(index);
            let indent = "  ".repeat(heading.level.saturating_sub(1) as usize);
            ui.outline_list
                .append(&format!("{indent}H{} {}", heading.level, heading.text));
        }
    }
}

fn copy_raw(ui: &Ui, state: &ViewerState) {
    if state.markdown_source.is_empty() {
        ui.status.set_status_text(text::STATUS_RAW_EMPTY, 0);
        return;
    }
    let clipboard = Clipboard::get();
    if clipboard.set_text(&state.markdown_source) {
        ui.status.set_status_text(text::STATUS_RAW_COPIED, 0);
    } else {
        ui.status.set_status_text(text::STATUS_RAW_COPY_FAILED, 0);
    }
}
