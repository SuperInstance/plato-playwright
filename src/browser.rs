use crate::page::PageState;

#[derive(Debug)]
pub struct BrowserSession {
    history: Vec<PageState>,
    current_index: usize,
}

impl BrowserSession {
    pub fn new() -> Self {
        Self {
            history: vec![],
            current_index: 0,
        }
    }

    pub fn current_page(&self) -> Option<&PageState> {
        self.history.get(self.current_index)
    }

    pub fn current_page_mut(&mut self) -> Option<&mut PageState> {
        self.history.get_mut(self.current_index)
    }

    pub fn push_page(&mut self, page: PageState) {
        // Truncate forward history
        self.history.truncate(self.current_index + 1);
        self.history.push(page);
        self.current_index = self.history.len() - 1;
    }

    pub fn go_back(&mut self) -> Option<&PageState> {
        if self.current_index > 0 {
            self.current_index -= 1;
            self.current_page()
        } else {
            None
        }
    }

    pub fn go_forward(&mut self) -> Option<&PageState> {
        if self.current_index < self.history.len() - 1 {
            self.current_index += 1;
            self.current_page()
        } else {
            None
        }
    }

    pub fn replace_current(&mut self, page: PageState) {
        if let Some(current) = self.history.get_mut(self.current_index) {
            *current = page;
        }
    }
}
