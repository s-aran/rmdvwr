#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use pulldown_cmark::{Options, Parser, html};
use serde_json::Value;
use wxdragon::event::WebViewEvents;
use wxdragon::prelude::*;
use wxdragon::widgets::WebView;

const MARKDOWN_FILTER: &str = "Markdown (*.md;*.markdown)|*.md;*.markdown|All files (*.*)|*.*";
const ID_OPEN: i32 = 1001;
const ID_RELOAD: i32 = 1002;
const ID_CSS: i32 = 1003;
const ID_EXIT: i32 = 1004;
#[cfg(debug_assertions)]
const ID_DEV_TOOLS: i32 = 2001;
const ID_THEME_LIGHT: i32 = 3001;
const ID_THEME_DARK: i32 = 3002;
const ID_THEME_SYSTEM: i32 = 3003;
const ID_ABOUT: i32 = 4001;

#[derive(Default)]
struct ViewerState {
    markdown_path: Option<PathBuf>,
    dropped_document: Option<DroppedDocument>,
    css_path: Option<PathBuf>,
    theme: Theme,
    last_modified: Option<SystemTime>,
}

struct DroppedDocument {
    name: String,
    content: String,
}

#[derive(Clone, Copy, Default)]
enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

impl Theme {
    fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        }
    }
}

fn main() {
    let _ = wxdragon::main(|_| {
        let frame = Frame::builder()
            .with_title("Markdown 見るやつ")
            .with_size(Size::new(980, 720))
            .build();

        let file_menu = Menu::builder()
            .append_item(ID_OPEN, "開く(&O)...\tCtrl+O", "Markdownファイルを開く")
            .append_item(
                ID_RELOAD,
                "再読み込み(&R)\tCtrl+R / F5",
                "現在のファイルを再読み込み",
            )
            .append_item(ID_CSS, "CSSを読み込み(&C)...", "ユーザーCSSを読み込む")
            .append_separator()
            .append_item(ID_EXIT, "終了(&X)\tAlt+F4", "アプリケーションを終了")
            .build();
        let theme_menu = Menu::builder()
            .append_radio_item(
                ID_THEME_SYSTEM,
                "システムに合わせる(&S)",
                "OSのテーマ設定に合わせる",
            )
            .append_radio_item(ID_THEME_LIGHT, "ライトモード(&L)", "ライトテーマで表示")
            .append_radio_item(ID_THEME_DARK, "ナイトモード(&N)", "ダークテーマで表示")
            .build();
        let help_menu = Menu::builder()
            .append_item(ID_ABOUT, "バージョン情報(&A)", "バージョン情報を表示")
            .build();
        let menu_bar_builder = MenuBar::builder().append(file_menu, "ファイル(&F)");
        #[cfg(debug_assertions)]
        let menu_bar_builder = {
            let view_menu = Menu::builder()
                .append_item(
                    ID_DEV_TOOLS,
                    "開発者ツール(&D)\tF12",
                    "WebViewの開発者ツールを開く",
                )
                .build();
            menu_bar_builder.append(view_menu, "表示(&V)")
        };
        let menu_bar = menu_bar_builder
            .append(theme_menu, "テーマ(&T)")
            .append(help_menu, "ヘルプ(&H)")
            .build();
        frame.set_menu_bar(menu_bar);

        let status = StatusBar::builder(&frame).build();
        status.set_status_text("Markdownファイルを開いてください", 0);

        let root = BoxSizer::builder(Orientation::Vertical).build();
        let viewer_panel = Panel::builder(&frame).build();
        let viewer_sizer = BoxSizer::builder(Orientation::Vertical).build();

        let viewer = WebView::builder(&viewer_panel).build();
        #[cfg(debug_assertions)]
        viewer.enable_access_to_dev_tools(true);
        #[cfg(debug_assertions)]
        viewer.enable_context_menu(true);
        viewer.add_script_message_handler("rmdvwr");
        show_html(&viewer, &empty_page(Theme::System));

        viewer_sizer.add(&viewer, 1, SizerFlag::Expand, 0);
        viewer_panel.set_sizer(viewer_sizer, true);

        root.add(&viewer_panel, 1, SizerFlag::Expand, 0);

        frame.set_sizer(root, true);

        let state = Rc::new(RefCell::new(ViewerState::default()));

        let menu_frame = frame.clone();
        let menu_viewer = viewer.clone();
        let menu_status = status.clone();
        let menu_state = Rc::clone(&state);
        frame.on_menu_selected(move |event| match event.get_id() {
            ID_OPEN => {
                prompt_open_markdown(&menu_frame, &menu_viewer, &menu_status, &menu_state);
            }
            ID_RELOAD => {
                refresh_view(&menu_viewer, &menu_status, &menu_state.borrow());
            }
            ID_CSS => {
                let dialog = FileDialog::builder(&menu_frame)
                    .with_message("ユーザーCSSを選択")
                    .with_wildcard("CSS (*.css)|*.css|All files (*.*)|*.*")
                    .build();
                dialog.show_modal();
                if let Some(path) = dialog.get_path() {
                    menu_state.borrow_mut().css_path = Some(PathBuf::from(path));
                    refresh_view(&menu_viewer, &menu_status, &menu_state.borrow());
                }
            }
            ID_EXIT => {
                menu_frame.close(false);
            }
            #[cfg(debug_assertions)]
            ID_DEV_TOOLS => {
                if menu_viewer.show_dev_tools() {
                    menu_status.set_status_text("開発者ツールを開きました", 0);
                } else {
                    menu_status.set_status_text("開発者ツールを開けませんでした", 0);
                }
            }
            ID_THEME_LIGHT => {
                menu_state.borrow_mut().theme = Theme::Light;
                refresh_view(&menu_viewer, &menu_status, &menu_state.borrow());
            }
            ID_THEME_DARK => {
                menu_state.borrow_mut().theme = Theme::Dark;
                refresh_view(&menu_viewer, &menu_status, &menu_state.borrow());
            }
            ID_THEME_SYSTEM => {
                menu_state.borrow_mut().theme = Theme::System;
                refresh_view(&menu_viewer, &menu_status, &menu_state.borrow());
            }
            ID_ABOUT => {
                show_version_dialog(&menu_frame);
            }
            _ => {}
        });

        let script_viewer = viewer.clone();
        let script_frame = frame.clone();
        let script_status = status.clone();
        let script_state = Rc::clone(&state);
        viewer.on_script_message_received(move |event| {
            if let Some(message) = event.get_string() {
                handle_script_message(
                    &message,
                    &script_frame,
                    &script_viewer,
                    &script_status,
                    &script_state,
                );
            }
        });

        install_file_drop_target(&frame, &viewer, &status, &state);
        install_file_drop_target(&viewer_panel, &viewer, &status, &state);
        install_file_drop_target(&viewer, &viewer, &status, &state);

        let reload_viewer = viewer.clone();
        let reload_status = status.clone();
        let reload_state = Rc::clone(&state);
        let auto_reload_timer = Timer::new(&frame);
        auto_reload_timer.on_tick(move |_| {
            refresh_if_changed(&reload_viewer, &reload_status, &reload_state);
        });
        auto_reload_timer.start(1000, false);
        std::mem::forget(auto_reload_timer);

        frame.show(true);
        frame.centre();
    });
}

fn install_file_drop_target<W: WxWidget + 'static>(
    window: &W,
    viewer: &WebView,
    status: &StatusBar,
    state: &Rc<RefCell<ViewerState>>,
) {
    let viewer = viewer.clone();
    let status = status.clone();
    let state = Rc::clone(state);

    let _drop_target = FileDropTarget::builder(window)
        .with_on_enter(|_, _, _| DragResult::Copy)
        .with_on_drag_over(|_, _, _| DragResult::Copy)
        .with_on_drop_files(move |files, _, _| {
            let Some(path) = files
                .into_iter()
                .map(PathBuf::from)
                .find(|path| is_markdown_path(path))
            else {
                status.set_status_text("Markdownファイルをドロップしてください", 0);
                return false;
            };

            open_markdown_path(path, &viewer, &status, &state);
            true
        })
        .build();
}

fn prompt_open_markdown(
    parent: &Frame,
    viewer: &WebView,
    status: &StatusBar,
    state: &Rc<RefCell<ViewerState>>,
) {
    let dialog = FileDialog::builder(parent)
        .with_message("Markdownファイルを選択")
        .with_wildcard(MARKDOWN_FILTER)
        .build();
    dialog.show_modal();
    if let Some(path) = dialog.get_path() {
        open_markdown_path(PathBuf::from(path), viewer, status, state);
    }
}

fn open_markdown_path(
    path: PathBuf,
    viewer: &WebView,
    status: &StatusBar,
    state: &Rc<RefCell<ViewerState>>,
) {
    if !is_markdown_path(&path) {
        status.set_status_text("Markdownファイルを選択してください", 0);
        return;
    }

    {
        let mut state = state.borrow_mut();
        state.last_modified = file_modified(&path);
        state.markdown_path = Some(path);
        state.dropped_document = None;
    }
    refresh_view(viewer, status, &state.borrow());
}

fn open_dropped_markdown(
    name: String,
    content: String,
    viewer: &WebView,
    status: &StatusBar,
    state: &Rc<RefCell<ViewerState>>,
) {
    {
        let mut state = state.borrow_mut();
        state.markdown_path = None;
        state.dropped_document = Some(DroppedDocument { name, content });
        state.last_modified = None;
    }
    refresh_view(viewer, status, &state.borrow());
}

fn refresh_if_changed(viewer: &WebView, status: &StatusBar, state: &Rc<RefCell<ViewerState>>) {
    let Some(path) = state.borrow().markdown_path.clone() else {
        return;
    };
    let Some(modified) = file_modified(&path) else {
        return;
    };

    let changed = state.borrow().last_modified != Some(modified);
    if !changed {
        return;
    }

    state.borrow_mut().last_modified = Some(modified);
    refresh_view(viewer, status, &state.borrow());
}

fn file_modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

fn handle_script_message(
    message: &str,
    parent: &Frame,
    viewer: &WebView,
    status: &StatusBar,
    state: &Rc<RefCell<ViewerState>>,
) {
    let Ok(value) = serde_json::from_str::<Value>(message) else {
        status.set_status_text("WebViewからのメッセージを解析できませんでした", 0);
        return;
    };

    match value.get("type").and_then(Value::as_str) {
        Some("drop-markdown") => {
            let Some(name) = value.get("name").and_then(Value::as_str) else {
                status.set_status_text("ドロップされたファイル名を取得できませんでした", 0);
                return;
            };
            let Some(content) = value.get("content").and_then(Value::as_str) else {
                status.set_status_text("ドロップされたMarkdownを読み取れませんでした", 0);
                return;
            };

            if !is_markdown_path(Path::new(name)) {
                status.set_status_text("Markdownファイルをドロップしてください", 0);
                return;
            }

            open_dropped_markdown(name.to_string(), content.to_string(), viewer, status, state);
        }
        Some("app-command") => match value.get("command").and_then(Value::as_str) {
            Some("open") => {
                prompt_open_markdown(parent, viewer, status, state);
            }
            Some("reload") => {
                refresh_view(viewer, status, &state.borrow());
            }
            _ => {}
        },
        _ => {}
    }
}

fn show_version_dialog(parent: &Frame) {
    let mut info = AboutDialogInfo::new();
    info.set_name("Markdown 見るやつ");
    info.set_version(env!("CARGO_PKG_VERSION"));
    info.set_description("軽量Markdownビューアー");
    show_about_box(&info, Some(parent));
}

fn is_markdown_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
        .unwrap_or(false)
}

fn refresh_view(viewer: &WebView, status: &StatusBar, state: &ViewerState) {
    let loaded = if let Some(path) = state.markdown_path.as_deref() {
        load_document(path, state.css_path.as_deref(), state.theme)
    } else if let Some(document) = state.dropped_document.as_ref() {
        load_document_content(
            &document.name,
            &document.content,
            state.css_path.as_deref(),
            state.theme,
        )
    } else {
        show_html(viewer, &empty_page(state.theme));
        status.set_status_text("Markdownファイルを開いてください", 0);
        return;
    };

    match loaded {
        Ok(rendered) => {
            viewer.load_url(&rendered.html_url);
            status.set_status_text(&rendered.status, 0);
        }
        Err(error) => {
            show_html(viewer, &error_page(&error, state.theme));
            status.set_status_text("読み込みに失敗しました", 0);
        }
    }
}

struct RenderedDocument {
    html_url: String,
    status: String,
}

fn load_document(
    path: &Path,
    css_path: Option<&Path>,
    theme: Theme,
) -> Result<RenderedDocument, String> {
    let markdown =
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let user_css = match css_path {
        Some(css_path) => Some(
            fs::read_to_string(css_path)
                .map_err(|error| format!("{}: {error}", css_path.display()))?,
        ),
        None => None,
    };

    let base_url = path
        .parent()
        .map(path_to_file_url)
        .unwrap_or_else(|| String::from(""));
    let html = render_markdown_html(&markdown, user_css.as_deref(), &base_url, theme);
    let html_url = write_preview_html(&html)?;
    let status = format!("{}", path.display());
    Ok(RenderedDocument { html_url, status })
}

fn load_document_content(
    name: &str,
    markdown: &str,
    css_path: Option<&Path>,
    theme: Theme,
) -> Result<RenderedDocument, String> {
    let user_css = match css_path {
        Some(css_path) => Some(
            fs::read_to_string(css_path)
                .map_err(|error| format!("{}: {error}", css_path.display()))?,
        ),
        None => None,
    };

    let html = render_markdown_html(markdown, user_css.as_deref(), "", theme);
    let html_url = write_preview_html(&html)?;
    Ok(RenderedDocument {
        html_url,
        status: format!("ドロップ: {name}"),
    })
}

fn render_markdown_html(
    markdown: &str,
    user_css: Option<&str>,
    base_url: &str,
    theme: Theme,
) -> String {
    let parser = Parser::new_ext(
        markdown,
        Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS,
    );
    let mut body = String::new();
    html::push_html(&mut body, parser);

    page_shell(&body, user_css, base_url, theme)
}

fn page_shell(body: &str, user_css: Option<&str>, base_url: &str, theme: Theme) -> String {
    let base_tag = if base_url.is_empty() {
        String::new()
    } else {
        format!(r#"<base href="{}">"#, escape_html(base_url))
    };
    let app_css = load_asset_text("app.css").unwrap_or_default();
    let viewer_script = load_asset_text("viewer.js").unwrap_or_default();
    let user_css_block = user_css
        .map(|css| format!("<style>\n{}\n</style>", escape_style_end_tag(css)))
        .unwrap_or_default();
    let mermaid_script = find_mermaid_script()
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|script| format!("<script>\n{}\n</script>", escape_script_end_tag(&script)))
        .unwrap_or_default();
    let mermaid_status = if mermaid_script.is_empty() {
        let checked_paths = mermaid_candidates()
            .into_iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\\n");
        format!("Mermaid.js not found. Checked:\\n{checked_paths}")
    } else {
        String::from("Mermaid.js could not be loaded")
    };

    load_asset_text("template.html")
        .unwrap_or_else(|error| {
            format!(
                "<!doctype html><meta charset=\"utf-8\"><pre>{}</pre>",
                escape_html(&error)
            )
        })
        .replace("__BASE_TAG__", &base_tag)
        .replace("__APP_CSS__", &escape_style_end_tag(&app_css))
        .replace("__USER_CSS_BLOCK__", &user_css_block)
        .replace("__MERMAID_SCRIPT__", &mermaid_script)
        .replace("__VIEWER_SCRIPT__", &escape_script_end_tag(&viewer_script))
        .replace("__MERMAID_STATUS__", &escape_html(&mermaid_status))
        .replace("__THEME__", theme.as_str())
        .replace("__BODY__", body)
}

fn find_mermaid_script() -> Option<PathBuf> {
    mermaid_candidates()
        .into_iter()
        .find(|path| path.exists())
        .and_then(|path| path.canonicalize().ok().or(Some(path)))
}

fn load_asset_text(name: &str) -> Result<String, String> {
    let path = find_asset_file(name).ok_or_else(|| format!("assets/{name} not found"))?;
    fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
}

fn find_asset_file(name: &str) -> Option<PathBuf> {
    asset_candidates(name)
        .into_iter()
        .find(|path| path.exists())
        .and_then(|path| path.canonicalize().ok().or(Some(path)))
}

fn asset_candidates(name: &str) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(name),
    );

    if let Ok(current_dir) = std::env::current_dir() {
        candidates.push(current_dir.join("assets").join(name));
    }

    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().take(5) {
            candidates.push(dir.join("assets").join(name));
        }
    }

    candidates
}

fn mermaid_candidates() -> Vec<PathBuf> {
    asset_candidates("mermaid.min.js")
}

fn empty_page(theme: Theme) -> String {
    page_shell("<p>Markdownファイルを開いてください。</p>", None, "", theme)
}

fn error_page(error: &str, theme: Theme) -> String {
    page_shell(
        &format!("<h1>読み込みエラー</h1><pre>{}</pre>", escape_html(error)),
        None,
        "",
        theme,
    )
}

fn show_html(viewer: &WebView, html: &str) {
    match write_preview_html(html) {
        Ok(url) => viewer.load_url(&url),
        Err(error) => viewer.set_page(
            &format!(
                "<!doctype html><meta charset=\"utf-8\"><pre>{}</pre>",
                escape_html(&error)
            ),
            "",
        ),
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn escape_script_end_tag(value: &str) -> String {
    value.replace("</script", "<\\/script")
}

fn escape_style_end_tag(value: &str) -> String {
    value.replace("</style", "<\\/style")
}

fn path_to_file_url(path: &Path) -> String {
    let mut value = path.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = value.strip_prefix("//?/") {
        value = stripped.to_string();
    }
    if let Some(stripped) = value.strip_prefix("//./") {
        value = stripped.to_string();
    }
    if path.is_dir() && !value.ends_with('/') {
        value.push('/');
    }
    format!("file:///{}", value.replace(' ', "%20"))
}

fn write_preview_html(html: &str) -> Result<String, String> {
    let dir = std::env::current_dir()
        .map_err(|error| format!("current directory: {error}"))?
        .join("target")
        .join("rmdvwr");
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = dir.join("preview.html");
    fs::write(&path, html).map_err(|error| format!("{}: {error}", path.display()))?;
    let path = path
        .canonicalize()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path_to_file_url(&path))
}

#[cfg(test)]
mod tests {
    use super::{Theme, render_markdown_html};

    #[test]
    fn renders_headings_and_mermaid_blocks() {
        let markdown = "# 見出し\n\n```mermaid\ngraph TD; A-->B;\n```";
        let rendered = render_markdown_html(markdown, None, "", Theme::System);

        assert!(rendered.contains("<h1>見出し</h1>"));
        assert!(rendered.contains("language-mermaid"));
        assert!(rendered.contains("graph TD; A--&gt;B;"));
    }
}
