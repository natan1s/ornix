use axum::{
    routing::{get, post, put},
    Router,
};

use super::handlers;

use crate::application::HrService;

pub fn router() -> Router<HrService> {
    Router::new()
        // Employees
        .route("/employees", post(handlers::create_employee))
        .route("/employees", get(handlers::list_employees))
        .route("/employees/:id", get(handlers::get_employee))
        .route("/employees/:id", put(handlers::update_employee))
        .route("/employees/:id/terminate", post(handlers::terminate_employee))
        .route("/employees/:id/place-on-leave", post(handlers::place_on_leave))
        .route("/employees/:id/reinstate", post(handlers::reinstate_from_leave))
        // Departments
        .route("/departments", post(handlers::create_department))
        .route("/departments", get(handlers::list_departments))
        .route("/departments/:id", get(handlers::get_department))
        .route("/departments/:id", put(handlers::update_department))
        // Leave Requests
        .route("/leave-requests", post(handlers::create_leave_request))
        .route("/leave-requests", get(handlers::list_leave_requests))
        .route("/leave-requests/:id", get(handlers::get_leave_request))
        .route("/leave-requests/:id/approve", post(handlers::approve_leave_request))
        .route("/leave-requests/:id/reject", post(handlers::reject_leave_request))
        .route("/leave-requests/:id/cancel", post(handlers::cancel_leave_request))
        // Attendance
        .route("/attendance/check-in", post(handlers::check_in))
        .route("/attendance/check-out", post(handlers::check_out))
        .route("/attendance", get(handlers::list_attendance))
        .route("/attendance/:id", get(handlers::get_attendance))
}
