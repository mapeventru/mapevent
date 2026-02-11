use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct PaginationRequest {
    pub page_size: u64,
    pub current_page: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PaginationRequestSanitized {
    page_size: u64,
    current_page: u64,
}

impl PaginationRequestSanitized {
    pub fn new(pagination: PaginationRequest, max_page_size: u64) -> Result<Self, &'static str> {
        if pagination.page_size > max_page_size {
            return Err("requested page size exceeds maximal");
        }
        Ok(Self {
            page_size: pagination.page_size,
            current_page: pagination.current_page,
        })
    }

    pub fn get_page_size(&self) -> u64 {
        self.page_size
    }

    pub fn get_current_page(&self) -> u64 {
        self.current_page
    }

    pub fn get_offset(&self) -> u64 {
        self.current_page * self.page_size
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginationResponse {
    // pub page_size: u64,
    pub current_page: u64,
    pub last_page: u64,
}
