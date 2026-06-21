use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use minijinja::{AutoEscape, Environment, Value as TemplateValue, context};
use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html,
};
use wxdragon::widgets::WebView;

use crate::state::{Heading, Theme, ViewerState};
use crate::text;

pub struct RenderedDocument {
    pub html_url: String,
    pub html_path: PathBuf,
    pub status: String,
    pub markdown: String,
    pub headings: Vec<Heading>,
}

pub fn load_document(
    path: &Path,
    css_path: Option<&Path>,
    state: &ViewerState,
) -> Result<RenderedDocument, String> {
    let markdown =
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let user_css = read_optional_css(css_path)?;
    let base_url = path.parent().map(path_to_file_url).unwrap_or_default();
    let (html, headings) = render_document_html(&markdown, user_css.as_deref(), &base_url, state)?;
    let (html_url, html_path) = write_preview_html(&html)?;
    Ok(RenderedDocument {
        html_url,
        html_path,
        status: format!("{}", path.display()),
        markdown,
        headings,
    })
}

pub fn load_document_content(
    name: &str,
    markdown: &str,
    css_path: Option<&Path>,
    state: &ViewerState,
) -> Result<RenderedDocument, String> {
    let user_css = read_optional_css(css_path)?;
    let (html, headings) = render_document_html(markdown, user_css.as_deref(), "", state)?;
    let (html_url, html_path) = write_preview_html(&html)?;
    Ok(RenderedDocument {
        html_url,
        html_path,
        status: text::dropped_status(name),
        markdown: markdown.to_string(),
        headings,
    })
}

pub fn empty_page(state: &ViewerState) -> String {
    page_shell(
        text::HTML_EMPTY_BODY,
        None,
        "",
        state.theme,
        state.font_size,
        state.syntax_highlight,
    )
    .unwrap_or_else(|error| fallback_page(&error))
}

pub fn error_page(error: &str, state: &ViewerState) -> String {
    page_shell(
        &format!(
            "<h1>{}</h1><pre>{}</pre>",
            text::HTML_LOAD_ERROR_TITLE,
            escape_html(error)
        ),
        None,
        "",
        state.theme,
        state.font_size,
        state.syntax_highlight,
    )
    .unwrap_or_else(|error| fallback_page(&error))
}

pub fn show_html(viewer: &WebView, html: &str) {
    match write_preview_html(html) {
        Ok((url, _)) => viewer.load_url(&url),
        Err(error) => viewer.set_page(&fallback_page(&error), ""),
    }
}

pub fn is_markdown_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
        .unwrap_or(false)
}

pub fn file_modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

fn read_optional_css(css_path: Option<&Path>) -> Result<Option<String>, String> {
    css_path
        .map(|path| {
            fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
        })
        .transpose()
}

fn render_document_html(
    markdown: &str,
    user_css: Option<&str>,
    base_url: &str,
    state: &ViewerState,
) -> Result<(String, Vec<Heading>), String> {
    let rendered_markdown = normalize_leading_front_matter(markdown);
    let headings = extract_headings(&rendered_markdown);
    let body = if state.raw_mode {
        format!(
            r#"<pre class="raw-markdown"><code class="language-markdown">{}</code></pre>"#,
            escape_html(markdown)
        )
    } else {
        render_markdown_body(&rendered_markdown, &headings)
    };
    let html = page_shell(
        &body,
        user_css,
        base_url,
        state.theme,
        state.font_size,
        state.syntax_highlight,
    )?;
    Ok((html, headings))
}

fn normalize_leading_front_matter(markdown: &str) -> Cow<'_, str> {
    let (line_ending, opening_len) = if markdown.starts_with("---\r\n") {
        ("\r\n", 5)
    } else if markdown.starts_with("---\n") {
        ("\n", 4)
    } else {
        return Cow::Borrowed(markdown);
    };

    let mut offset = opening_len;
    for line in markdown[opening_len..].split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            let before_closing = &markdown[..offset];
            if before_closing.ends_with(&format!("{line_ending}{line_ending}")) {
                return Cow::Borrowed(markdown);
            }

            let mut normalized = String::with_capacity(markdown.len() + line_ending.len());
            normalized.push_str(before_closing);
            normalized.push_str(line_ending);
            normalized.push_str(&markdown[offset..]);
            return Cow::Owned(normalized);
        }
        offset += line.len();
    }

    Cow::Borrowed(markdown)
}

fn render_markdown_body(markdown: &str, headings: &[Heading]) -> String {
    let parser = Parser::new_ext(markdown, markdown_options());
    let mut heading_index = 0usize;
    let mapped = parser.filter_map(|event| match event {
        Event::Start(Tag::Heading { level, .. }) => {
            let anchor = headings
                .get(heading_index)
                .map(|heading| heading.anchor.as_str())
                .unwrap_or("");
            heading_index += 1;
            Some(Event::Html(CowStr::from(format!(
                r#"<{} id="{}">"#,
                heading_tag(level),
                escape_html(anchor)
            ))))
        }
        Event::End(TagEnd::Heading(level)) => Some(Event::Html(CowStr::from(format!(
            "</{}>",
            heading_tag(level)
        )))),
        Event::Start(Tag::CodeBlock(kind)) => {
            let class = match kind {
                CodeBlockKind::Fenced(lang) if !lang.is_empty() => {
                    format!(r#"<pre><code class="language-{}">"#, escape_html(&lang))
                }
                _ => String::from("<pre><code>"),
            };
            Some(Event::Html(CowStr::from(class)))
        }
        Event::End(TagEnd::CodeBlock) => Some(Event::Html(CowStr::from("</code></pre>"))),
        other => Some(other),
    });
    let mut body = String::new();
    html::push_html(&mut body, mapped);
    body
}

fn extract_headings(markdown: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut counters: HashMap<String, usize> = HashMap::new();
    let mut current: Option<(u8, String)> = None;
    for event in Parser::new_ext(markdown, markdown_options()) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current = Some((heading_number(level), String::new()));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, value)) = current.as_mut() {
                    value.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, text)) = current.take() {
                    let base = slugify(&text);
                    let count = counters.entry(base.clone()).or_insert(0);
                    let anchor = if *count == 0 {
                        base
                    } else {
                        format!("{base}-{}", *count + 1)
                    };
                    *count += 1;
                    headings.push(Heading {
                        level,
                        text,
                        anchor,
                    });
                }
            }
            _ => {}
        }
    }
    headings
}

fn markdown_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

fn heading_number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn heading_tag(level: HeadingLevel) -> &'static str {
    match level {
        HeadingLevel::H1 => "h1",
        HeadingLevel::H2 => "h2",
        HeadingLevel::H3 => "h3",
        HeadingLevel::H4 => "h4",
        HeadingLevel::H5 => "h5",
        HeadingLevel::H6 => "h6",
    }
}

fn slugify(text: &str) -> String {
    let slug = text
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else if ch.is_whitespace() || ch == '-' || ch == '_' {
                '-'
            } else {
                '\0'
            }
        })
        .filter(|ch| *ch != '\0')
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        String::from("heading")
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leading_front_matter_is_rendered_as_rules_and_paragraph() {
        let markdown = "---\nfoo: bar\n---\n";
        let normalized = normalize_leading_front_matter(markdown);
        let headings = extract_headings(&normalized);
        let html = render_markdown_body(&normalized, &headings);

        assert!(headings.is_empty());
        assert_eq!(html, "<hr />\n<p>foo: bar</p>\n<hr />\n");
    }

    #[test]
    fn heading_after_leading_front_matter_remains_a_heading() {
        let markdown = "---\r\nfoo: bar\r\n---\r\n\r\n# Title\r\n";
        let normalized = normalize_leading_front_matter(markdown);
        let headings = extract_headings(&normalized);

        assert_eq!(headings.len(), 1);
        assert_eq!(headings[0].level, 1);
        assert_eq!(headings[0].text, "Title");
    }

    #[test]
    fn non_leading_rules_are_not_rewritten() {
        let markdown = "foo: bar\n---\n";

        assert!(matches!(
            normalize_leading_front_matter(markdown),
            Cow::Borrowed(_)
        ));
    }
}

fn page_shell(
    body: &str,
    user_css: Option<&str>,
    base_url: &str,
    theme: Theme,
    font_size: i32,
    syntax_highlight: bool,
) -> Result<String, String> {
    let template = load_asset_text("template.html")?;
    let css_template = load_asset_text("app.css")?;
    let viewer_script = load_asset_text("viewer.js").unwrap_or_default();
    let (shiki_script_url, syntax_script_url) = if syntax_highlight {
        (
            preview_asset_url("shiki.bundle.js")?,
            preview_asset_url("syntax.js")?,
        )
    } else {
        (String::new(), String::new())
    };
    let mermaid_script_url = preview_asset_url("mermaid.min.js").unwrap_or_default();
    let mermaid_status = if mermaid_script_url.is_empty() {
        let checked_paths = mermaid_candidates()
            .into_iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\\n");
        format!("{}\\n{checked_paths}", text::MERMAID_NOT_FOUND)
    } else {
        String::from(text::MERMAID_LOAD_FAILED)
    };

    let css = render_template(
        "app.css",
        &css_template,
        context! {
            font_size => font_size,
            syntax_highlight => syntax_highlight,
        },
        false,
    )?;
    render_template(
        "template.html",
        &template,
        context! {
            base_url => base_url,
            app_css => TemplateValue::from_safe_string(css),
            user_css => TemplateValue::from_safe_string(escape_style_end_tag(user_css.unwrap_or(""))),
            mermaid_script_url => TemplateValue::from_safe_string(mermaid_script_url),
            viewer_script => TemplateValue::from_safe_string(escape_script_end_tag(&viewer_script)),
            shiki_script_url => TemplateValue::from_safe_string(shiki_script_url),
            syntax_script_url => TemplateValue::from_safe_string(syntax_script_url),
            mermaid_status => mermaid_status,
            theme => theme.as_str(),
            syntax_highlight => syntax_highlight,
            body => TemplateValue::from_safe_string(body.to_string()),
        },
        true,
    )
}

fn render_template(
    name: &'static str,
    source: &str,
    context: minijinja::Value,
    html_escape: bool,
) -> Result<String, String> {
    let mut env = Environment::new();
    if html_escape {
        env.set_auto_escape_callback(|_| AutoEscape::Html);
    }
    env.add_template(name, source)
        .map_err(|error| format!("{name}: {error}"))?;
    env.get_template(name)
        .and_then(|template| template.render(context))
        .map_err(|error| format!("{name}: {error}"))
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

fn preview_dir() -> Result<PathBuf, String> {
    Ok(std::env::current_dir()
        .map_err(|error| format!("current directory: {error}"))?
        .join("target")
        .join("rmdvwr"))
}

fn preview_asset_url(name: &str) -> Result<String, String> {
    let dir = preview_dir()?;
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    copy_preview_asset(name, &dir)?;
    Ok(path_to_file_url(&dir.join(name)))
}

fn fallback_page(error: &str) -> String {
    format!(
        "<!doctype html><meta charset=\"utf-8\"><pre>{}</pre>",
        escape_html(error)
    )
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

fn write_preview_html(html: &str) -> Result<(String, PathBuf), String> {
    let dir = preview_dir()?;
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    copy_preview_asset("mermaid.min.js", &dir)?;
    copy_preview_asset("shiki.bundle.js", &dir)?;
    copy_preview_asset("syntax.js", &dir)?;
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let path = dir.join(format!("preview-{stamp}.html"));
    fs::write(&path, html).map_err(|error| format!("{}: {error}", path.display()))?;
    let path = path
        .canonicalize()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok((path_to_file_url(&path), path))
}

fn copy_preview_asset(name: &str, target_dir: &Path) -> Result<(), String> {
    let Some(source) = find_asset_file(name) else {
        return Ok(());
    };
    let target = target_dir.join(name);
    let should_copy = match (fs::metadata(&source), fs::metadata(&target)) {
        (Ok(source_meta), Ok(target_meta)) => {
            source_meta.len() != target_meta.len()
                || source_meta.modified().ok() > target_meta.modified().ok()
        }
        (Ok(_), Err(_)) => true,
        _ => false,
    };
    if should_copy {
        fs::copy(&source, &target)
            .map_err(|error| format!("{} -> {}: {error}", source.display(), target.display()))?;
    }
    Ok(())
}
