use serde::{Deserialize, Serialize};

/// A standard API response wrapping a payload of type `T`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    /// Whether the request was successful.
    pub success: bool,
    /// The response data.
    pub data: Option<T>,
    /// An error body, if the request was not successful.
    pub error: Option<crate::error::ErrorBody>,
    /// A request ID for tracing.
    pub request_id: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Create a successful response.
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            request_id: None,
        }
    }

    /// Create a successful response with a request ID.
    pub fn ok_with_request_id(data: T, request_id: String) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            request_id: Some(request_id),
        }
    }

    /// Create an error response.
    pub fn err(error: crate::error::ErrorBody) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
            request_id: None,
        }
    }
}

/// A paginated response wrapping a list of items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    /// The items in this page.
    pub items: Vec<T>,
    /// The total number of items across all pages.
    pub total_count: u64,
    /// The current page number (1-indexed).
    pub page: u32,
    /// The number of items per page.
    pub per_page: u32,
    /// The total number of pages.
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    /// Create a new paginated response.
    pub fn new(items: Vec<T>, total_count: u64, page: u32, per_page: u32) -> Self {
        let total_pages = if per_page == 0 {
            0
        } else {
            ((total_count as f64) / (per_page as f64)).ceil() as u32
        };

        Self {
            items,
            total_count,
            page,
            per_page,
            total_pages,
        }
    }

    /// Whether there is a next page.
    pub fn has_next_page(&self) -> bool {
        self.page < self.total_pages
    }

    /// Whether there is a previous page.
    pub fn has_prev_page(&self) -> bool {
        self.page > 1
    }
}

/// Parameters for paginating a list request.
#[derive(Debug, Clone, Serialize, Deserialize, validator::Validate)]
pub struct PaginationParams {
    /// The page number (1-indexed).
    #[validate(range(min = 1))]
    pub page: u32,
    /// The number of items per page.
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 20,
        }
    }
}

/// Parameters for filtering and sorting a list request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListParams {
    /// Pagination parameters.
    pub pagination: PaginationParams,
    /// Optional search query.
    pub query: Option<String>,
    /// Optional sort parameters.
    pub sort: Option<SortParams>,
    /// Optional filter by tenant ID.
    pub tenant_id: Option<uuid::Uuid>,
}

/// Parameters for sorting a list request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortParams {
    /// The field to sort by.
    pub field: String,
    /// The sort direction.
    pub direction: SortDirection,
}

/// The direction of a sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    /// Ascending order.
    Asc,
    /// Descending order.
    Desc,
}

impl Default for SortDirection {
    fn default() -> Self {
        Self::Asc
    }
}
