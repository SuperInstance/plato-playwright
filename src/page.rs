use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub text: String,
    pub href: String,
    pub selector: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FormControl {
    TextInput,
    Password,
    Checkbox,
    Radio,
    Select(Vec<String>),
    Textarea,
    Hidden,
    Submit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormField {
    pub name: String,
    pub selector: String,
    pub value: String,
    pub control: FormControl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form {
    pub id: String,
    pub action: String,
    pub method: String,
    pub fields: Vec<FormField>,
    pub selector: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageState {
    pub title: String,
    pub url: String,
    pub links: Vec<Link>,
    pub forms: Vec<Form>,
    pub text_content: String,
    pub status_code: u16,
}

impl PageState {
    pub fn not_found(url: &str) -> Self {
        Self {
            title: "Not Found".into(),
            url: url.into(),
            links: vec![],
            forms: vec![],
            text_content: "404 - Page Not Found".into(),
            status_code: 404,
        }
    }

    pub fn new(title: &str, url: &str, status_code: u16) -> Self {
        Self {
            title: title.into(),
            url: url.into(),
            links: vec![],
            forms: vec![],
            text_content: String::new(),
            status_code,
        }
    }
}
