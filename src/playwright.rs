use crate::browser::BrowserSession;
use crate::cookie::{Cookie, CookieJar};
use crate::page::{FormControl, FormField, Link, PageState};

#[derive(Debug, Clone)]
pub enum ActionError {
    SelectorNotFound(String),
    NavigationFailed(String),
    PageNotLoaded,
    FormNotFound(String),
    FieldNotFound(String),
    Timeout(String),
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionError::SelectorNotFound(s) => write!(f, "Selector not found: {}", s),
            ActionError::NavigationFailed(u) => write!(f, "Navigation failed: {}", u),
            ActionError::PageNotLoaded => write!(f, "No page loaded"),
            ActionError::FormNotFound(id) => write!(f, "Form not found: {}", id),
            ActionError::FieldNotFound(name) => write!(f, "Field not found: {}", name),
            ActionError::Timeout(msg) => write!(f, "Timeout: {}", msg),
        }
    }
}

impl std::error::Error for ActionError {}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    pub new_page: Option<PageState>,
}

impl ActionResult {
    pub fn ok(msg: &str) -> Self {
        Self { success: true, message: msg.into(), new_page: None }
    }
    pub fn ok_with_page(msg: &str, page: PageState) -> Self {
        Self { success: true, message: msg.into(), new_page: Some(page) }
    }
    pub fn fail(msg: &str) -> Self {
        Self { success: false, message: msg.into(), new_page: None }
    }
}

/// Simulated page registry for headless testing.
/// Maps URLs to simulated page content.
fn simulate_page(url: &str) -> PageState {
    match url {
        "https://example.com" | "http://example.com" => {
            let mut page = PageState::new("Example Domain", url, 200);
            page.text_content = "This domain is for use in illustrative examples in documents.".into();
            page.links.push(Link {
                text: "More information...".into(),
                href: "https://www.iana.org/domains/example".into(),
                selector: "a[href='https://www.iana.org/domains/example']".into(),
            });
            page
        }
        "https://example.com/form" | "http://example.com/form" => {
            let mut page = PageState::new("Login Form", url, 200);
            page.text_content = "Please log in below.".into();
            page.forms.push(crate::page::Form {
                id: "login-form".into(),
                action: "https://example.com/login".into(),
                method: "POST".into(),
                selector: "form#login-form".into(),
                fields: vec![
                    FormField {
                        name: "username".into(),
                        selector: "input[name='username']".into(),
                        value: String::new(),
                        control: FormControl::TextInput,
                    },
                    FormField {
                        name: "password".into(),
                        selector: "input[name='password']".into(),
                        value: String::new(),
                        control: FormControl::Password,
                    },
                    FormField {
                        name: "submit".into(),
                        selector: "input[type='submit']".into(),
                        value: "Log In".into(),
                        control: FormControl::Submit,
                    },
                ],
            });
            page
        }
        "https://example.com/login" | "http://example.com/login" => {
            let mut page = PageState::new("Welcome", url, 200);
            page.text_content = "Welcome, user! You are now logged in.".into();
            page.links.push(Link {
                text: "Logout".into(),
                href: "https://example.com/logout".into(),
                selector: "a[href='/logout']".into(),
            });
            page
        }
        "https://www.iana.org/domains/example" => {
            let mut page = PageState::new("IANA-managed Reserved Domains", url, 200);
            page.text_content = "Information about IANA managed reserved domains.".into();
            page.links.push(Link {
                text: "Back to Example".into(),
                href: "https://example.com".into(),
                selector: "a[href='https://example.com']".into(),
            });
            page
        }
        "https://example.com/links" | "http://example.com/links" => {
            let mut page = PageState::new("Links Page", url, 200);
            page.text_content = "A page with multiple links.".into();
            page.links.push(Link {
                text: "Home".into(),
                href: "https://example.com".into(),
                selector: "a[href='/']".into(),
            });
            page.links.push(Link {
                text: "Login Form".into(),
                href: "https://example.com/form".into(),
                selector: "a[href='/form']".into(),
            });
            page
        }
        _ => PageState::not_found(url),
    }
}

pub struct Playwright {
    session: BrowserSession,
    cookie_jar: CookieJar,
    screenshot_counter: u64,
}

impl Playwright {
    pub fn new() -> Self {
        Self {
            session: BrowserSession::new(),
            cookie_jar: CookieJar::new(),
            screenshot_counter: 0,
        }
    }

    /// Navigate to a URL. Returns the resulting PageState.
    pub fn navigate(&mut self, url: &str) -> Result<PageState, ActionError> {
        let page = simulate_page(url);
        if page.status_code == 404 {
            self.session.push_page(page.clone());
            return Ok(page);
        }
        self.session.push_page(page.clone());
        Ok(page)
    }

    /// Click on an element matched by selector. If it's a link, navigates.
    pub fn click(&mut self, selector: &str) -> Result<ActionResult, ActionError> {
        let page = self.session.current_page().ok_or(ActionError::PageNotLoaded)?.clone();

        // Check if it's a link
        if let Some(link) = page.links.iter().find(|l| l.selector == selector || l.text == selector) {
            let new_page = self.navigate(&link.href)?;
            Ok(ActionResult::ok_with_page(&format!("Navigated to {}", link.href), new_page))
        }
        // Check if it's a submit button
        else if selector.contains("submit") {
            let form = page.forms.first().ok_or_else(|| ActionError::FormNotFound("no forms".into()))?;
            let target = &form.action;
            let new_page = self.navigate(target)?;
            Ok(ActionResult::ok_with_page(&format!("Form submitted to {}", target), new_page))
        } else {
            Err(ActionError::SelectorNotFound(selector.into()))
        }
    }

    /// Type text into a form field matched by selector.
    pub fn type_text(&mut self, selector: &str, text: &str) -> Result<ActionResult, ActionError> {
        let page = self.session.current_page_mut().ok_or(ActionError::PageNotLoaded)?;

        let mut found = false;
        for form in &mut page.forms {
            for field in &mut form.fields {
                if field.selector == selector || field.name == selector {
                    field.value = text.into();
                    found = true;
                    break;
                }
            }
        }

        if found {
            Ok(ActionResult::ok(&format!("Typed '{}' into {}", text, selector)))
        } else {
            Err(ActionError::SelectorNotFound(selector.into()))
        }
    }

    /// Select a value in a dropdown matched by selector.
    pub fn select(&mut self, selector: &str, value: &str) -> Result<ActionResult, ActionError> {
        self.type_text(selector, value)
    }

    /// Get the current page state.
    pub fn page_state(&self) -> Result<PageState, ActionError> {
        self.session.current_page().cloned().ok_or(ActionError::PageNotLoaded)
    }

    /// Go back in history.
    pub fn back(&mut self) -> Result<PageState, ActionError> {
        self.session.go_back().cloned().ok_or_else(|| ActionError::NavigationFailed("No previous page".into()))
    }

    /// Go forward in history.
    pub fn forward(&mut self) -> Result<PageState, ActionError> {
        self.session.go_forward().cloned().ok_or_else(|| ActionError::NavigationFailed("No forward page".into()))
    }

    /// Reload current page.
    pub fn reload(&mut self) -> Result<PageState, ActionError> {
        let url = self.session.current_page().ok_or(ActionError::PageNotLoaded)?.url.clone();
        let page = simulate_page(&url);
        self.session.replace_current(page.clone());
        Ok(page)
    }

    /// Wait for a selector (simulated — always succeeds if page loaded).
    pub fn wait_for_selector(&self, selector: &str) -> Result<(), ActionError> {
        let page = self.session.current_page().ok_or(ActionError::PageNotLoaded)?;
        let found = page.links.iter().any(|l| l.selector == selector)
            || page.forms.iter().any(|f| f.selector == selector)
            || page.forms.iter().flat_map(|f| &f.fields).any(|f| f.selector == selector);
        if found {
            Ok(())
        } else {
            Err(ActionError::Timeout(format!("Selector {} not found", selector)))
        }
    }

    /// Wait for navigation (no-op in simulation).
    pub fn wait_for_navigation(&self) -> Result<(), ActionError> {
        if self.session.current_page().is_some() {
            Ok(())
        } else {
            Err(ActionError::PageNotLoaded)
        }
    }

    /// Get all cookies.
    pub fn cookies(&self) -> Vec<Cookie> {
        self.cookie_jar.all().to_vec()
    }

    /// Add a cookie.
    pub fn set_cookie(&mut self, cookie: Cookie) {
        self.cookie_jar.add(cookie);
    }

    /// Remove a cookie.
    pub fn delete_cookie(&mut self, name: &str, domain: &str) {
        self.cookie_jar.remove(name, domain);
    }

    /// Take a screenshot (returns base64-encoded fake PNG).
    pub fn screenshot(&mut self) -> Result<String, ActionError> {
        self.session.current_page().ok_or(ActionError::PageNotLoaded)?;
        self.screenshot_counter += 1;
        // Minimal valid 1x1 white PNG, base64-encoded
        let fake_png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==";
        Ok(fake_png.to_string())
    }
}

impl Default for Playwright {
    fn default() -> Self {
        Self::new()
    }
}
