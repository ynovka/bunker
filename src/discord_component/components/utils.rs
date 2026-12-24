use serde_json::{json, Value};
use crate::discord_component::ToJson;

pub struct Emoji {
    pub name: String,
    pub animated: bool,
}

impl ToJson for Emoji {
    fn to_json(&mut self) -> Value {
        json!({
            "name": self.name,
            "animated": self.animated
        })
    }
}

pub struct MediaItem{
    pub url: String,
    pub description: Option<String>,
    pub spoiler: bool,
}

impl ToJson for MediaItem {
    fn to_json(&mut self) -> Value {
        let mut item = json!({
            "media": { "url": self.url },
            "spoiler": self.spoiler
        });

        if let Some(description) = &self.description {
            item["description"] = json!(description);
        }

        item
    }
}