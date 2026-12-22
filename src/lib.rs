//! Arrange the AI Terminal: where the session tabs sit, status headings, the details beneath each tab's name, copy shortcuts for the active session and one row of tabs.
//! A new tab stays idle until you start a conversation. Moving between tabs or changing the layout keeps running sessions open.
use tenko_layout_sdk::bindings;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "browse" => &["first", "previous", "next", "last"],
        "new" => &["empty", "first", "last"],
        _ => &["previous", "next", "empty"],
    }
}

// The AI Terminal: its session tabs and the active tab's conversation. Tenko draws
// every tab and conversation, starts a session only when you click Start
// conversation and never ends one when the layout changes.
struct View {
    // Put the tabs below the conversation instead of above it.
    strip_below: bool,
    // Put the tabs under the headings Started and Not started. Started means you clicked
    // Start conversation; the conversation itself shows whether its model is connected.
    // A tab that changes heading goes to the end of its new one, the other tabs keep
    // their order, and a group you made of tabs stays as it is. A heading's tabs open
    // from it, and closing a heading closes its tabs as closing each tab does.
    by_status: bool,
    // Details beneath each tab's name, in order: "state" (Started or Not started),
    // "started" (when you started the conversation) and "messages" (how many messages
    // you sent). Each at most once, with a caption of up to 36 characters that starts
    // with a letter or digit. A tab shows "caption: value", for example "Started: 14:05",
    // beneath its name while Show header pill badges is on, and always in its tooltip.
    // A tab you have not started shows only its status.
    details: &'static [(&'static str, &'static str)],
    // Copy shortcuts for the active session on the panel's action bar, in order: "copy"
    // (Copy conversation) and "copy-id" (Copy session ID, or the resume command). They add
    // to the conversation's own Copy All button and resume bar, which stay. Each tool,
    // a short caption and a public icon. Empty values keep Tenko's description and glyph.
    // A caption adds to Tenko's description, and an icon needs a caption: "copy" for
    // copy, "link" or "copy" for copy-id. A tool shows once the active tab has a
    // conversation, and Copy session ID once that conversation has a session ID.
    tools: &'static [(&'static str, &'static str, &'static str)],
    // Keep the tabs on one row instead of wrapping onto more rows. Arrows at its ends
    // reach the tabs that do not fit.
    compact: bool,
}

// Tenko's own AI Terminal: the tabs above the conversation, each by its name.
const WORK: View = View {
    strip_below: false,
    by_status: false,
    details: &[],
    tools: &[],
    compact: false,
};

// Every tab under its status, with when it started and how many messages you sent,
// and both copy shortcuts for the active session.
const BROWSE: View = View {
    strip_below: false,
    by_status: true,
    details: &[("started", "Started"), ("messages", "Sent")],
    tools: &[("copy", "", ""), ("copy-id", "", "")],
    compact: false,
};

// The tabs on one row below the conversation, each with its status.
const NEW: View = View {
    strip_below: true,
    by_status: false,
    details: &[("state", "Status")],
    tools: &[],
    compact: true,
};

fn view(layout: &str) -> &'static View {
    match layout {
        "browse" => &BROWSE,
        "new" => &NEW,
        _ => &WORK,
    }
}

// The details a tab can show, and each session tool with the public icons it may wear.
const DETAILS: [&str; 3] = ["state", "started", "messages"];
const TOOLS: [(&str, &[&str]); 2] = [("copy", &["copy"]), ("copy-id", &["link", "copy"])];

// Declare the AI Terminal after the shortcuts: the details beneath each tab's name,
// then the tabs and the conversation in the order they appear. No session, message,
// time or count is sent.
fn declare(view: &View) -> Result<Vec<String>, String> {
    // A misspelt name fails the render, so the panel never changes without notice.
    for (at, &(field, _)) in view.details.iter().enumerate() {
        if !DETAILS.contains(&field) || view.details[..at].iter().any(|earlier| earlier.0 == field) {
            return Err(format!("Unknown or repeated tab detail: {field}"));
        }
    }
    for (at, &(tool, caption, icon)) in view.tools.iter().enumerate() {
        let icons = TOOLS.iter().find(|entry| entry.0 == tool).map(|entry| entry.1);
        let glyph = icon.is_empty() || (!caption.is_empty() && icons.is_some_and(|icons| icons.contains(&icon)));
        if icons.is_none() || !glyph || view.tools[..at].iter().any(|earlier| earlier.0 == tool) {
            return Err(format!("Unknown, repeated or unsupported session tool: {tool}"));
        }
    }
    let density = if view.compact { r#"{"token":"compact"}"# } else { "{}" };
    let mut nodes = vec![node("view", "column", None, density.into())];
    nodes.push(node("columns", "row", Some("view"), "{}".into()));
    for &(field, caption) in view.details {
        let text = format!(r#"{{"text":{}}}"#, quote(caption));
        nodes.push(node(&format!("columns.{field}"), "text", Some("columns"), text));
    }
    let conversation = node("conversation", "row", Some("view"), "{}".into());
    if view.strip_below {
        nodes.push(conversation.clone());
    }
    nodes.push(node("tabs", "column", Some("view"), "{}".into()));
    if view.by_status {
        nodes.push(node("tabs.by-state", "row", Some("tabs"), "{}".into()));
    }
    // The tab row stays the section's last child. Starting and closing tabs are Tenko's.
    nodes.push(node("tabs.row", "row", Some("tabs"), "{}".into()));
    if !view.tools.is_empty() {
        nodes.push(node("tabs.row.tools", "row", Some("tabs.row"), "{}".into()));
        for &(tool, caption, icon) in view.tools {
            let label = if caption.is_empty() { tool } else { caption };
            let mut button = format!(r#"{{"action":{},"label":{}"#, quote(tool), quote(label));
            if !caption.is_empty() {
                button.push_str(r#","iconOnly":true"#);
            }
            if !icon.is_empty() {
                button.push_str(&format!(r#","icon":{}"#, quote(icon)));
            }
            button.push('}');
            nodes.push(node(&format!("tabs.row.{tool}"), "button", Some("tabs.row.tools"), button));
        }
    }
    if !view.strip_below {
        nodes.push(conversation);
    }
    Ok(nodes)
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        // The shortcut row, exactly as this panel has always sent it.
        let shortcuts = tenko_layout_sdk::render(&props, tools)?;
        // Older desktops get the original buttons.
        if number(&props, "panelToolbarVersion") != Some(1) {
            return Ok(shortcuts);
        }
        // Then the AI Terminal itself, where Tenko reads a panel view.
        if !number(&props, "panelViewVersion").is_some_and(|version| version >= 1) {
            return Ok(shortcuts);
        }
        let layout = member(&props, "settings").and_then(|settings| member(settings, "layout")).and_then(plain);
        let nodes = declare(view(layout.unwrap_or_default()))?;
        // The view follows the shortcut row in the reply's list of nodes.
        let end = shortcuts.rfind(']').ok_or("Unexpected shortcut row")?;
        Ok(format!("{},{}{}", &shortcuts[..end], nodes.join(","), &shortcuts[end..]))
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);

// Plain JSON for the declaration and the render input, so this panel needs no JSON
// library. A personal copy does not need to change anything below.

// One node of the declaration.
fn node(id: &str, kind: &str, parent: Option<&str>, props: String) -> String {
    let parent = parent.map_or_else(|| "null".to_string(), quote);
    format!(r#"{{"id":{},"kind":{},"parent":{parent},"props":{props}}}"#, quote(id), quote(kind))
}

// A JSON string. A caption may hold a quote or a backslash.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// Tenko sends one JSON object with this panel's settings and the features it reads, for
// example {"settings":{"layout":"browse"},"panelToolbarVersion":1,"panelViewVersion":1}.
// The SDK has already read it as valid JSON above.

// The text of member `key` of the JSON object `json`. A repeated member counts once, the last.
fn member<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = json.trim_start().strip_prefix('{')?.trim_start();
    let mut found = None;
    while rest.starts_with('"') {
        let name = &rest[..span(rest)?];
        rest = rest[name.len()..].trim_start().strip_prefix(':')?.trim_start();
        let value = &rest[..span(rest)?];
        if name.len() == key.len() + 2 && &name[1..name.len() - 1] == key {
            found = Some(value);
        }
        rest = rest[value.len()..].trim_start();
        rest = match rest.strip_prefix(',') {
            Some(next) => next.trim_start(),
            None => break,
        };
    }
    found
}

// The length of the JSON value that starts `text`: a string, object, array, number or word.
fn span(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut depth, mut quoted, mut at) = (0usize, false, 0usize);
    while at < bytes.len() {
        match (quoted, bytes[at]) {
            (true, b'\\') => at += 1,
            (true, b'"') => {
                quoted = false;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            (true, _) => {}
            (false, b'"') => quoted = true,
            (false, b'{' | b'[') => depth += 1,
            (false, b'}' | b']') => {
                if depth == 0 {
                    return Some(at);
                }
                depth -= 1;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            (false, b',' | b' ' | b'\t' | b'\n' | b'\r') if depth == 0 => return Some(at),
            _ => {}
        }
        at += 1;
    }
    (depth == 0 && !quoted && at > 0).then_some(at)
}

// A whole number, such as a feature version.
fn number(json: &str, key: &str) -> Option<u64> {
    member(json, key)?.parse().ok()
}

// A plain string value. Layout ids need no escapes.
fn plain(value: &str) -> Option<&str> {
    let inner = value.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('\\')).then_some(inner)
}
