use serde_json::Value;
use super::components::action_rows::*;
use super::components::layout::*;

pub trait ToJson {
    fn to_json(&mut self) -> Value;
}

pub fn generate_unique_id() -> u32 {
    rand::random_range(100_000_000..1_000_000_000)
}

pub enum MessageComponent {
    TextDisplay(TextDisplay),
    Separator(Separator),
    Button(Button),
    LinkButton(LinkButton),
    Container(Container),
    MediaGallery(MediaGallery),
    ActionRow(ActionRow),
    SelectMenu(SelectMenu),
}

impl ToJson for MessageComponent {
    fn to_json(&mut self) -> Value {
        match self {
            Self::TextDisplay(c) => c.to_json(),
            Self::Separator(c) => c.to_json(),
            Self::Button(c) => c.to_json(),
            Self::LinkButton(c) => c.to_json(),
            Self::Container(c) => c.to_json(),
            Self::MediaGallery(c) => c.to_json(),
            Self::SelectMenu(c) => c.to_json(),
            Self::ActionRow(c) => c.to_json(),
        }
    }
}
