mod browser;
mod commands;
mod cookie;
mod page;
mod playwright;

pub use browser::BrowserSession;
pub use cookie::{Cookie, CookieJar};
pub use page::{Form, FormControl, FormField, Link, PageState};
pub use playwright::{ActionError, ActionResult, Playwright};

pub mod prelude {
    pub use crate::{ActionError, ActionResult, BrowserSession, Cookie, CookieJar, Form, FormControl, FormField, Link, PageState, Playwright};
}
