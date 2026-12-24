use logos::Logos;

#[derive(Logos, Debug, PartialEq, Eq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip(r"//[^\r\n]*", allow_greedy = true))]
pub enum Token {
    // Keywords
    #[token("@debug")]
    Debug,
    #[token("message")]
    Message,
    #[token("modal")]
    Modal,
    #[token("for")]
    For,
    #[token("in")]
    In,

    // Shared components
    #[token("text")]
    TextDisplay,
    #[token("string_select")]
    StringSelect,
    #[token("option")]
    Option,
    #[token("user_select")]
    UserSelect,
    #[token("role_select")]
    RoleSelect,
    #[token("mentionable_select")]
    MentionableSelect,
    #[token("channel_select")]
    ChannelSelect,

    // Message components
    #[token("action_row")]
    ActionRow,
    #[token("button")]
    Button,
    #[token("section")]
    Section,
    #[token("thumbnail")]
    Thumbnail,
    #[token("media_gallery")]
    MediaGallery,
    #[token("media")]
    Media,
    #[token("file")]
    File,
    #[token("separator")]
    Separator,
    #[token("container")]
    Container,
    #[token("collapsible")]
    Collapsible,
    #[token("item")]
    CollapsibleItem,
    #[token("overflow_menu")]
    OverflowMenu,
    #[token("group")]
    OverflowGroup,
    #[token("menu_action_item")]
    MenuActionItem,

    // Button aliases
    #[token("primary")]
    Primary,
    #[token("secondary")]
    Secondary,
    #[token("success")]
    Success,
    #[token("danger")]
    Danger,
    #[token("premium")]
    Premium,
    #[token("link")]
    Link,

    // Modal components
    #[token("text_input")]
    TextInput,
    #[token("label")]
    Label,
    #[token("file_upload")]
    FileUpload,
    #[token("radio_group")]
    RadioGroup,
    #[token("checkbox_group")]
    CheckboxGroup,
    #[token("checkbox")]
    Checkbox,
    #[token("color_picker")]
    ColorPicker,

    // Types
    #[token("List")]
    List,
    #[token("Bool")]
    Bool,
    #[token("Int")]
    Int,
    #[token("Float")]
    Float,
    #[token("String")]
    String,
    #[token("Category")]
    Category,
    #[token("Channel")]
    Channel,
    #[token("ChannelType")]
    ChannelType,
    #[token("Mentionable")]
    Mentionable,
    #[token("User")]
    User,
    #[token("Role")]
    Role,

    // Punctuation
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("<")]
    LAngle,
    #[token(">")]
    RAngle,
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token("=")]
    Eq,
    #[token(".")]
    Dot,

    // Strings, Integers, Floats, Variables
    #[token("\"", scan_string)]
    #[token("\"\"\"", scan_string)]
    StringLiteral,
    #[regex(r"-?[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?")]
    Number,
    #[regex(r"[\p{L}_][\p{L}\p{Nd}_]*")]
    Ident,
}

// ⚠ ⚠ ⚠ AI SLOP ⚠ ⚠ ⚠
fn scan_string(lex: &mut logos::Lexer<'_, Token>) -> bool {
    let multiline = lex.slice() == "\"\"\"";
    let closing: &[u8] = if multiline { b"\"\"\"" } else { b"\"" };
    let rest = lex.remainder().as_bytes();
    let mut i = 0;

    while i < rest.len() {
        if rest[i..].starts_with(closing) {
            lex.bump(i + closing.len());
            return true;
        }

        match (rest[i], rest.get(i + 1).copied()) {
            (b'\r' | b'\n', _) if !multiline => return false,
            (b'\\', Some(b'\r' | b'\n')) if !multiline => return false,
            (b'\\', Some(_)) | (b'/', Some(b'"')) => i += 2,
            _ => i += 1,
        }
    }

    false
}