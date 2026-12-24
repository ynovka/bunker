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
    pub unique_id: Option<u32>,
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

pub enum MenuItemKind {
    Default { custom_id: String },
    Danger { custom_id: String },
    Link { url: String },
}

pub struct MenuItem {
    pub unique_id: Option<u32>,
    pub kind: MenuItemKind,
    pub label: String,
    pub description: Option<String>,
    pub emoji: Option<Emoji>,
    pub disabled: bool,
}

impl ToJson for MenuItem {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        let mut item = json!({
            "id": id,
            "type": 26,
            "label": self.label,
            "disabled": self.disabled,
        });

        match &self.kind {
            MenuItemKind::Default { custom_id } => {
                item["style"] = json!(1);
                item["custom_id"] = json!(custom_id);
            }
            MenuItemKind::Danger { custom_id } => {
                item["style"] = json!(2);
                item["custom_id"] = json!(custom_id);
            }
            MenuItemKind::Link { url } => {
                item["style"] = json!(3);
                item["url"] = json!(url);
            }
        }

        if let Some(description) = &self.description {
            item["description"] = json!(description);
        }
        if let Some(emoji) = &mut self.emoji {
            item["emoji"] = emoji.to_json();
        }

        item
    }
}

pub struct MenuGroup {
    pub label: Option<String>,
    pub items: Vec<MenuItem>,
}

impl ToJson for MenuGroup {
    fn to_json(&mut self) -> Value {
        let mut group = json!({
            "components": self.items.iter_mut().map(MenuItem::to_json).collect::<Vec<_>>(),
        });

        if let Some(label) = &self.label {
            group["label"] = json!(label);
        }

        group
    }
}

pub struct OverflowMenu {
    pub unique_id: Option<u32>,
    pub groups: Vec<MenuGroup>,
}

impl ToJson for OverflowMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 25,
            "groups": self.groups.iter_mut().map(MenuGroup::to_json).collect::<Vec<_>>(),
        })
    }
}

pub struct StringSelectMenuComponent {
    pub label: String,
    pub value: String,
    pub description: String,
    pub emoji: Option<Emoji>,
}

impl ToJson for StringSelectMenuComponent {
    fn to_json(&mut self) -> Value {
        json!({
            "label": self.label,
            "value": self.value,
            "description": self.description,
            "emoji": self.emoji.as_mut().map(Emoji::to_json),
        })
    }
}

pub struct StringSelectMenu {
    pub unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub disabled: bool,
    pub reset_selection: bool,
    pub options: Vec<StringSelectMenuComponent>,
}

impl ToJson for StringSelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 3,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "disabled": self.disabled,
            "reset_selection": self.reset_selection,
            "options": self.options.iter_mut().map(StringSelectMenuComponent::to_json).collect::<Vec<_>>(),
        })
    }
}

pub enum ActionRowComponent {
    Button(Button),
    LinkButton(LinkButton),
    OverflowMenu(OverflowMenu),
    SelectMenu(StringSelectMenu),
    UserSelectMenu(UserSelectMenu),
    RoleSelectMenu(RoleSelectMenu),
    MentionableSelectMenu(MentionableSelectMenu),
    ChannelSelectMenu(ChannelSelectMenu),
}

impl ToJson for ActionRowComponent {
    fn to_json(&mut self) -> Value {
        match self {
            Self::Button(c) => c.to_json(),
            Self::LinkButton(c) => c.to_json(),
            Self::OverflowMenu(c) => c.to_json(),
            Self::SelectMenu(c) => c.to_json(),
            Self::UserSelectMenu(c) => c.to_json(),
            Self::RoleSelectMenu(c) => c.to_json(),
            Self::MentionableSelectMenu(c) => c.to_json(),
            Self::ChannelSelectMenu(c) => c.to_json(),
        }
    }
}

pub struct UserSelectMenu {
    pub unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub min_values: Option<u8>,
    pub max_values: Option<u8>,
    pub disabled: bool,
}

impl ToJson for UserSelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 5,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "min_values": self.min_values,
            "max_values": self.max_values,
            "disabled": self.disabled,
        })
    }
}

pub struct RoleSelectMenu {
    pub unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub min_values: Option<u8>,
    pub max_values: Option<u8>,
    pub disabled: bool,
}

impl ToJson for RoleSelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 6,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "min_values": self.min_values,
            "max_values": self.max_values,
            "disabled": self.disabled,
        })
    }
}

pub struct MentionableSelectMenu {
    pub unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub min_values: Option<u8>,
    pub max_values: Option<u8>,
    pub disabled: bool,
}

impl ToJson for MentionableSelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 7,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "min_values": self.min_values,
            "max_values": self.max_values,
            "disabled": self.disabled,
        })
    }
}

pub struct ChannelSelectMenu {
    pub unique_id: Option<u32>,
    pub custom_id: String,
    pub placeholder: String,
    pub min_values: Option<u8>,
    pub max_values: Option<u8>,
    pub channel_types: Option<Vec<u8>>,
    pub disabled: bool,
}

impl ToJson for ChannelSelectMenu {
    fn to_json(&mut self) -> Value {
        let id = *self.unique_id.get_or_insert_with(generate_unique_id);
        json!({
            "id": id,
            "type": 8,
            "custom_id": self.custom_id,
            "placeholder": self.placeholder,
            "min_values": self.min_values,
            "max_values": self.max_values,
            "channel_types": self.channel_types,
            "disabled": self.disabled,
        })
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