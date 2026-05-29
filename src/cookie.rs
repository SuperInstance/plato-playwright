use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CookieJar {
    cookies: Vec<Cookie>,
}

impl CookieJar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, cookie: Cookie) {
        if let Some(existing) = self.cookies.iter_mut().find(|c| c.name == cookie.name && c.domain == cookie.domain && c.path == cookie.path) {
            *existing = cookie;
        } else {
            self.cookies.push(cookie);
        }
    }

    pub fn get(&self, name: &str, domain: &str) -> Option<&Cookie> {
        self.cookies.iter().find(|c| c.name == name && (domain.is_empty() || c.domain == domain))
    }

    pub fn remove(&mut self, name: &str, domain: &str) {
        self.cookies.retain(|c| !(c.name == name && (domain.is_empty() || c.domain == domain)));
    }

    pub fn all(&self) -> &[Cookie] {
        &self.cookies
    }

    pub fn for_domain(&self, domain: &str) -> Vec<&Cookie> {
        self.cookies.iter().filter(|c| c.domain == domain || domain.is_empty()).collect()
    }

    pub fn clear(&mut self) {
        self.cookies.clear();
    }
}
