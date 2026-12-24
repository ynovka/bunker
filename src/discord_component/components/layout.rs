use serde_json::{json, Value};
use crate::discord_component::{ ToJson, MessageComponent, generate_unique_id};
use crate::discord_component::components::utils::MediaItem;
use crate::discord_component::components::action_rows::{ActionRowComponent, Button, LinkButton};

pub struct MessageComponentsV2{
    pub content: String,
    pub components: Vec<MessageComponent>,
}

impl ToJson for MessageComponentsV2 {
    fn to_json(&mut self) -> Value {
        json!({
            "content": self.content,
            "tts": false,
            "flags": 32768,
            "variables": "expr",
            "embeds": [],
            "components": self.components.iter_mut().map(MessageComponent::to_json).collect::<Vec<_>>(),
        })
    }
}

pub struct Container {
    pub unique_id: Option<u32>,
    pub components: Vec<MessageComponent>,
    pub accent_color: u32,
    pub spoiler: bool,
}

impl ToJson for Container {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 17,
            "accent_color": self.accent_color,
            "spoiler": self.spoiler,
            "components": self.components.iter_mut().map(MessageComponent::to_json).collect::<Vec<_>>()
        })
    }
}

pub struct TextDisplay {
    pub unique_id: Option<u32>,
    pub content: String,
}

impl ToJson for TextDisplay {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 10,
            "content": self.content
        })
    }
}

#[derive(Clone, Copy)]
pub enum SeparatorSpacing{
    Small = 1,
    Large = 2,
}

pub struct Separator {
    pub unique_id: Option<u32>,
    pub divider: bool,
    pub spacing: SeparatorSpacing,
}

impl ToJson for Separator {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);

        json!({
            "id": id,
            "type": 14,
            "divider": self.divider,
            "spacing": self.spacing as u32
        })
    }
}

pub struct MediaGallery {
    unique_id: Option<u32>,
    pub items: Vec<MediaItem>,
}

impl ToJson for MediaGallery {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 12,
            "items": self.items.iter_mut().map(MediaItem::to_json).collect::<Vec<_>>()
        })
    }
}

pub struct Thumbnail{
    unique_id: Option<u32>,
    pub media: MediaItem,
    pub description: Option<String>,
    pub size: u8,
}

impl ToJson for Thumbnail {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 11,
            "media": self.media.to_json(),
            "size": self.size,
        })
    }
}

pub enum SectionAccessory{
    Thumbnail(Thumbnail),
    Button(Button),
    LinkButton(LinkButton),
}

impl ToJson for SectionAccessory {
    fn to_json(&mut self) -> Value {
        match self {
            Self::Button(c) => c.to_json(),
            Self::LinkButton(c) => c.to_json(),
            Self::Thumbnail(c) => c.to_json(),
        }
    }
}

pub struct Section{
    unique_id: Option<u32>,
    pub components: Vec<TextDisplay>,
    pub accessory: SectionAccessory,
}

impl ToJson for Section {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 9,
            "components": self.components.iter_mut().map(TextDisplay::to_json).collect::<Vec<_>>(),
            "accessory": self.accessory.to_json()
        })
    }
}
