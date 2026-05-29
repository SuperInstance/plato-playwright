use base64::Engine;
use plato_playwright::*;

#[test]
fn navigate_returns_page_state() {
    let mut pw = Playwright::new();
    let page = pw.navigate("https://example.com").unwrap();
    assert_eq!(page.title, "Example Domain");
    assert_eq!(page.url, "https://example.com");
    assert_eq!(page.status_code, 200);
    assert!(!page.text_content.is_empty());
}

#[test]
fn click_on_link_changes_page_state() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    let result = pw.click("More information...").unwrap();
    assert!(result.success);
    assert!(result.new_page.is_some());
    let new_page = result.new_page.unwrap();
    assert_eq!(new_page.title, "IANA-managed Reserved Domains");
    assert_eq!(new_page.url, "https://www.iana.org/domains/example");
}

#[test]
fn type_text_fills_form_fields() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com/form").unwrap();
    let result = pw.type_text("input[name='username']", "alice").unwrap();
    assert!(result.success);
    assert!(result.message.contains("alice"));

    let result2 = pw.type_text("input[name='password']", "s3cret").unwrap();
    assert!(result2.success);

    // Verify values stuck
    let page = pw.page_state().unwrap();
    let form = &page.forms[0];
    assert_eq!(form.fields[0].value, "alice");
    assert_eq!(form.fields[1].value, "s3cret");
}

#[test]
fn page_state_has_links_and_forms() {
    let mut pw = Playwright::new();
    let page = pw.navigate("https://example.com").unwrap();
    assert!(!page.links.is_empty());

    let mut pw2 = Playwright::new();
    let form_page = pw2.navigate("https://example.com/form").unwrap();
    assert!(!form_page.forms.is_empty());
    assert_eq!(form_page.forms[0].id, "login-form");
    assert_eq!(form_page.forms[0].fields.len(), 3);
}

#[test]
fn cookies_persist_across_navigations() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    pw.set_cookie(Cookie {
        name: "session".into(),
        value: "abc123".into(),
        domain: "example.com".into(),
        path: "/".into(),
        secure: true,
        http_only: true,
    });

    pw.navigate("https://example.com/form").unwrap();
    let cookies = pw.cookies();
    assert_eq!(cookies.len(), 1);
    assert_eq!(cookies[0].name, "session");
    assert_eq!(cookies[0].value, "abc123");
}

#[test]
fn back_returns_to_previous_page() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    pw.navigate("https://example.com/form").unwrap();
    assert_eq!(pw.page_state().unwrap().title, "Login Form");

    let prev = pw.back().unwrap();
    assert_eq!(prev.title, "Example Domain");

    let fwd = pw.forward().unwrap();
    assert_eq!(fwd.title, "Login Form");
}

#[test]
fn screenshot_returns_data() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    let data = pw.screenshot().unwrap();
    assert!(!data.is_empty());
    // It's valid base64
    assert!(base64::engine::general_purpose::STANDARD.decode(&data).is_ok());
}

#[test]
fn page_not_found_returns_structured_error() {
    let mut pw = Playwright::new();
    let page = pw.navigate("https://nonexistent.invalid/page").unwrap();
    assert_eq!(page.status_code, 404);
    assert_eq!(page.title, "Not Found");
    assert!(page.links.is_empty());
    assert!(page.forms.is_empty());
}

#[test]
fn wait_for_selector_succeeds() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com/form").unwrap();
    assert!(pw.wait_for_selector("input[name='username']").is_ok());
    assert!(pw.wait_for_selector("form#login-form").is_ok());
    assert!(pw.wait_for_selector("#nonexistent").is_err());
}

#[test]
fn reload_refreshes_page() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    let reloaded = pw.reload().unwrap();
    assert_eq!(reloaded.title, "Example Domain");
    assert_eq!(reloaded.status_code, 200);
}

#[test]
fn click_selector_by_css() {
    let mut pw = Playwright::new();
    pw.navigate("https://example.com").unwrap();
    let result = pw.click("a[href='https://www.iana.org/domains/example']").unwrap();
    assert!(result.success);
    assert_eq!(result.new_page.unwrap().url, "https://www.iana.org/domains/example");
}

#[test]
fn delete_cookie_removes_it() {
    let mut pw = Playwright::new();
    pw.set_cookie(Cookie {
        name: "test".into(),
        value: "1".into(),
        domain: "example.com".into(),
        path: "/".into(),
        secure: false,
        http_only: false,
    });
    assert_eq!(pw.cookies().len(), 1);
    pw.delete_cookie("test", "example.com");
    assert!(pw.cookies().is_empty());
}
