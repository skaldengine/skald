use egui::Role;

pub const HOLDERS: &[&str] = &["panel", "bar", "window", "menu", "hint", "group", "list"];
pub const ALWAYS: &[&str] = &["window", "menu", "hint", "list"];

pub fn of(role: Role, clicks: bool) -> Option<&'static str> {
    Some(match role {
        Role::Button | Role::DefaultButton => "button",
        Role::CheckBox => "checkbox",
        Role::Switch => "switch",
        Role::RadioButton => "radio",
        Role::Label => "text",
        Role::Heading => "heading",
        Role::Link => "link",
        Role::TextInput | Role::SearchInput | Role::PasswordInput => "field",
        Role::MultilineTextInput => "page",
        Role::SpinButton | Role::NumberInput => "number",
        Role::Slider => "slider",
        Role::ComboBox => "choice",
        Role::ColorWell => "color",
        Role::Image => "image",
        Role::Canvas => "picture",
        Role::Row | Role::TreeItem | Role::ListItem => "row",
        Role::Cell | Role::GridCell => "tile",
        Role::GraphicsSymbol => "mark",
        Role::Tab => "tab",
        Role::DisclosureTriangle => "section",
        Role::ProgressIndicator => "progress",
        Role::MenuItem => "item",
        Role::TabPanel | Role::Region => "panel",
        Role::Toolbar => "bar",
        Role::Group => "group",
        Role::ListBox => "list",
        Role::Dialog | Role::AlertDialog | Role::Window => "window",
        Role::Menu => "menu",
        Role::Tooltip => "hint",
        Role::Alert => "message",
        Role::ScrollBar | Role::Splitter | Role::TextRun => return None,
        _ if clicks => "area",
        _ => return None,
    })
}
