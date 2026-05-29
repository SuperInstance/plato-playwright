# plato-playwright — Browser Automation for Agents

Page navigation, form filling, link clicking, and cookie management — all as structured Rust types an agent can reason about. Headless browser automation with a simulated page registry for testing.

**Part of the [Plato](https://github.com/SuperInstance/plato-shell) ecosystem.**

## What This Gives You

- **BrowserSession** — page history with back/forward navigation
- **PageState** — structured page: title, URL, links, forms, text content, status code
- **Form interaction** — fill text inputs, select dropdowns, submit forms
- **Cookie management** — `CookieJar` with add/get/remove/for_domain
- **Simulated pages** — built-in page registry for headless testing

## Quick Start

```rust
use plato_playwright::prelude::*;

let mut pw = Playwright::new();

// Navigate
let result = pw.navigate("https://example.com")?;
println!("Title: {}", result.new_page.unwrap().title);

// Click a link
let result = pw.click("a[href='https://www.iana.org/domains/example']")?;

// Fill a form
let result = pw.fill_field("form#login-form", "username", "agent-1")?;
let result = pw.fill_field("form#login-form", "password", "secret")?;
let result = pw.submit_form("form#login-form")?;
```

## How It Fits

Used by [plato-puppeteer](https://github.com/SuperInstance/plato-puppeteer) to translate browser state into MUD rooms. An agent navigating the web becomes an agent navigating rooms — each page is a room, each link is an exit, each form is an object you can interact with.

## Installation

```toml
[dependencies]
plato-playwright = "0.1"
```

## Testing

```bash
cargo test
```

## License

MIT
