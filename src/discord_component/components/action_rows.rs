use serde_json::{json, Value};
use crate::discord_component::components::utils::*;
use crate::discord_component::{ToJson, generate_unique_id};

#[derive(Clone, Copy)]
pub enum ButtonStyle {
    Blurple = 1,
    Grey = 2,
    Green = 3,
    Red = 4,
}

pub struct Button {
    pub unique_id: Option<u32>,
    pub style: ButtonStyle,
    pub custom_id: String,
    pub label: String,
    pub emoji: Option<Emoji>,
    pub disabled: bool,
}

impl ToJson for Button {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 2,
            "style": self.style as u8,
            "custom_id": self.custom_id,
            "label": self.label,
            "emoji": self.emoji.as_mut().map(Emoji::to_json),
            "disabled": self.disabled,
        })
    }
}

pub struct LinkButton {
    unique_id: Option<u32>,
    pub url: String,
    pub label: String,
    pub emoji: Option<Emoji>,
    pub disabled: bool,
}

impl ToJson for LinkButton {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 2,
            "style": 5,
            "label": self.label,
            "emoji": self.emoji.as_mut().map(Emoji::to_json),
            "url": self.url,
            "disabled": self.disabled,
        })
    }
}

pub struct SelectMenuComponent {
    pub label: String,
    pub value: String,
    pub description: String,
    pub emoji: Option<Emoji>,
}

impl ToJson for SelectMenuComponent {
    fn to_json(&mut self) -> Value {
        json!({
            "label": self.label,
            "value": self.value,
            "description": self.description,
            "emoji": self.emoji.as_mut().map(Emoji::to_json),
        })
    }
}

pub struct SelectMenu {
    unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub disabled: bool,
    pub reset_selection: bool,
    pub options: Vec<SelectMenuComponent>,
}

impl ToJson for SelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 3,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "disabled": self.disabled,
            "reset_selection": self.reset_selection,
            "options": self.options.iter_mut().map(SelectMenuComponent::to_json).collect::<Vec<_>>(),
        })
    }
}

pub enum ActionRowComponent {
    Button(Button),
    LinkButton(LinkButton),
    SelectMenu(SelectMenu),
}

impl ToJson for ActionRowComponent {
    fn to_json(&mut self) -> Value {
        match self {
            Self::Button(c) => c.to_json(),
            Self::LinkButton(c) => c.to_json(),
            Self::SelectMenu(c) => c.to_json(),
        }
    }
}

pub struct ActionRow {
    pub unique_id: Option<u32>,
    pub components: Vec<ActionRowComponent>,
}

impl ToJson for ActionRow {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 1,
            "components": self
                .components
                .iter_mut()
                .map(ActionRowComponent::to_json)
                .collect::<Vec<_>>(),
        })
    }
}
