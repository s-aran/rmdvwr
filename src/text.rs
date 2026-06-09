pub const APP_TITLE: &str = "Markdown Viewer";
pub const APP_DESCRIPTION: &str = "軽量Markdownビューアー";

pub const MARKDOWN_FILTER: &str = "Markdown (*.md;*.markdown)|*.md;*.markdown|All files (*.*)|*.*";
pub const CSS_FILTER: &str = "CSS (*.css)|*.css|All files (*.*)|*.*";
pub const MENU_OPEN_FOLDER: &str = "フォルダーを開く(&F)...";
pub const HELP_OPEN_FOLDER: &str = "ツリールートにするフォルダーを開く";
pub const TOOL_OPEN_FOLDER: &str = "フォルダー";
pub const DIALOG_SELECT_FOLDER: &str = "フォルダーを選択";

pub const STATUS_SELECT_MARKDOWN: &str = "Markdownファイルを選択してください";
pub const STATUS_DROP_MARKDOWN: &str = "Markdownファイルをドロップしてください";
pub const STATUS_NON_MARKDOWN_NOT_RENDERED: &str = "Markdown以外のファイルは描画しません";
pub const STATUS_NOT_MARKDOWN_NOT_RENDERED: &str = "Markdownファイルではないため描画しません";
pub const STATUS_WEBVIEW_MESSAGE_PARSE_FAILED: &str =
    "WebViewからのメッセージを解析できませんでした";
pub const STATUS_DROP_NAME_MISSING: &str = "ドロップされたファイル名を取得できませんでした";
pub const STATUS_DROP_CONTENT_MISSING: &str = "ドロップされたMarkdownを読み取れませんでした";
pub const STATUS_LOAD_FAILED: &str = "読み込みに失敗しました";
pub const STATUS_DEVTOOLS_OPENED: &str = "開発者ツールを開きました";
pub const STATUS_DEVTOOLS_FAILED: &str = "開発者ツールを開けませんでした";
pub const STATUS_RAW_EMPTY: &str = "コピーするRAWがありません";
pub const STATUS_RAW_COPIED: &str = "RAWをコピーしました";
pub const STATUS_RAW_COPY_FAILED: &str = "RAWをコピーできませんでした";

pub const CHECK_ALL_FILES: &str = "すべてのファイル";
pub const OUTLINE_DEFAULT_LABEL: &str = "アウトライン: H1-H6";
pub const WORKSPACE_FALLBACK_LABEL: &str = "workspace";

pub const MENU_FILE: &str = "ファイル(&F)";
pub const MENU_VIEW: &str = "表示(&V)";
pub const MENU_THEME: &str = "テーマ(&T)";
pub const MENU_HELP: &str = "ヘルプ(&H)";
pub const MENU_DEBUG: &str = "デバッグ(&B)";

pub const MENU_OPEN: &str = "開く(&O)...\tCtrl+O";
pub const HELP_OPEN: &str = "Markdownファイルを開く";
pub const MENU_RELOAD: &str = "再読み込み(&R)\tCtrl+R";
pub const HELP_RELOAD: &str = "現在のファイルを再読み込み";
pub const MENU_LOAD_CSS: &str = "CSSを読み込み(&C)...";
pub const HELP_LOAD_CSS: &str = "ユーザーCSSを読み込む";
pub const MENU_SAVE_HTML: &str = "HTMLとして保存(&S)...";
pub const HELP_SAVE_HTML: &str = "レンダリング結果をHTMLとして保存";
pub const MENU_EXIT: &str = "終了(&X)\tAlt+F4";
pub const HELP_EXIT: &str = "アプリケーションを終了";
pub const MENU_RAW: &str = "RAW表示(&W)\tCtrl+W";
pub const HELP_RAW: &str = "MarkdownのRAW表示を切り替える";
pub const MENU_SYNTAX: &str = "シンタックスハイライト(&H)";
pub const HELP_SYNTAX: &str = "シンタックスハイライトを切り替える";
pub const MENU_COPY_RAW: &str = "RAWをコピー(&Y)\tCtrl+Shift+C";
pub const HELP_COPY_RAW: &str = "Markdown RAWをコピー";
pub const MENU_FONT_UP: &str = "フォント拡大(&+)\tCtrl++";
pub const HELP_FONT_UP: &str = "表示フォントを大きくする";
pub const MENU_FONT_DOWN: &str = "フォント縮小(&-)\tCtrl+-";
pub const HELP_FONT_DOWN: &str = "表示フォントを小さくする";
pub const MENU_FONT_RESET: &str = "フォントサイズをリセット(&0)\tCtrl+0";
pub const HELP_FONT_RESET: &str = "表示フォントサイズを標準に戻す";
pub const MENU_LEFT_PANE: &str = "ファイルツリー(&L)";
pub const HELP_LEFT_PANE: &str = "左ペインを表示/非表示";
pub const MENU_RIGHT_PANE: &str = "アウトライン(&I)";
pub const HELP_RIGHT_PANE: &str = "右ペインを表示/非表示";
pub const MENU_SPLIT_HORIZONTAL: &str = "水平分割(&H)";
pub const HELP_SPLIT_HORIZONTAL: &str = "ブラウザペインを上下に分割";
pub const MENU_SPLIT_VERTICAL: &str = "垂直分割(&V)";
pub const HELP_SPLIT_VERTICAL: &str = "ブラウザペインを左右に分割";
pub const MENU_CLOSE_SPLIT: &str = "分割解除(&U)";
pub const HELP_CLOSE_SPLIT: &str = "ブラウザペインの分割を解除";
pub const MENU_CLOSE_TAB: &str = "タブを閉じる(&C)";
pub const HELP_CLOSE_TAB: &str = "現在のタブを閉じる";
pub const MENU_CLOSE_ALL_TABS: &str = "すべてのタブを閉じる(&A)";
pub const HELP_CLOSE_ALL_TABS: &str = "すべての追加タブを閉じる";
pub const MENU_CLOSE_OTHER_TABS: &str = "これ以外のタブを閉じる(&O)";
pub const HELP_CLOSE_OTHER_TABS: &str = "現在のタブ以外を閉じる";
pub const MENU_CLOSE_RIGHT_TABS: &str = "右側のタブを閉じる(&R)";
pub const HELP_CLOSE_RIGHT_TABS: &str = "現在のタブより右側を閉じる";
pub const MENU_LOCK_TAB: &str = "タブをロック(&L)";
pub const HELP_LOCK_TAB: &str = "現在のタブをロックする";
pub const MENU_UNLOCK_TAB: &str = "タブのロック解除(&K)";
pub const HELP_UNLOCK_TAB: &str = "現在のタブのロックを解除する";
pub const MENU_THEME_SYSTEM: &str = "システムに合わせる(&S)";
pub const HELP_THEME_SYSTEM: &str = "OSのテーマ設定に合わせる";
pub const MENU_THEME_LIGHT: &str = "ライトテーマ(&L)";
pub const HELP_THEME_LIGHT: &str = "ライトテーマで表示";
pub const MENU_THEME_DARK: &str = "ダークテーマ(&D)";
pub const HELP_THEME_DARK: &str = "ダークテーマで表示";
pub const MENU_ABOUT: &str = "バージョン情報(&A)";
pub const HELP_ABOUT: &str = "バージョン情報を表示";
pub const MENU_DEVTOOLS: &str = "開発者ツール(&D)\tF12";
pub const HELP_DEVTOOLS: &str = "WebViewの開発者ツールを開く";

pub const TOOL_OPEN: &str = "開く";
pub const TOOL_RELOAD: &str = "更新";
pub const TOOL_SAVE_HTML: &str = "保存";
pub const TOOL_RAW: &str = "RAW";
pub const TOOL_COPY: &str = "コピー";
pub const TOOL_FONT_UP: &str = "A+";
pub const TOOL_FONT_DOWN: &str = "A-";
pub const TOOL_FONT_RESET: &str = "A0";
pub const TOOL_SYNTAX: &str = "HL";
pub const TOOL_LEFT_PANE: &str = "左";
pub const TOOL_RIGHT_PANE: &str = "右";
pub const TOOL_SPLIT_HORIZONTAL: &str = "上下";
pub const TOOL_SPLIT_VERTICAL: &str = "左右";
pub const TOOL_CLOSE_SPLIT: &str = "解除";

pub const DIALOG_SELECT_CSS: &str = "ユーザーCSSを選択";
pub const DIALOG_SELECT_MARKDOWN: &str = "Markdownファイルを選択";
pub const DIALOG_SAVE_HTML: &str = "HTMLとして保存";
pub const HTML_FILTER: &str = "HTML (*.html;*.htm)|*.html;*.htm|All files (*.*)|*.*";
pub const STATUS_HTML_SAVED: &str = "HTMLを保存しました";
pub const STATUS_HTML_SAVE_FAILED: &str = "HTMLを保存できませんでした";
pub const STATUS_NO_RENDERED_HTML: &str = "保存できるレンダリング結果がありません";

pub const HTML_EMPTY_BODY: &str = "<p>Markdownファイルを選択してください。</p>";
pub const HTML_LOAD_ERROR_TITLE: &str = "読み込みエラー";
pub const MERMAID_NOT_FOUND: &str = "Mermaid.js not found. Checked:";
pub const MERMAID_LOAD_FAILED: &str = "Mermaid.js could not be loaded";
pub const TAB_PREVIEW: &str = "プレビュー";

pub fn dropped_status(name: &str) -> String {
    format!("ドロップ: {name}")
}

pub fn outline_label(level: u8) -> String {
    format!("アウトライン: H1-H{level}")
}
