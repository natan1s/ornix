use axum::{
    routing::{get, post, put, delete},
    Router,
};

use super::handlers;

use crate::application::CrmService;

pub fn router() -> Router<CrmService> {
    Router::new()
        // Contacts
        .route("/contacts", post(handlers::create_contact))
        .route("/contacts", get(handlers::list_contacts))
        .route("/contacts/:id", get(handlers::get_contact))
        .route("/contacts/:id", put(handlers::update_contact))
        .route("/contacts/:id", delete(handlers::delete_contact))
        // Leads
        .route("/leads", post(handlers::create_lead))
        .route("/leads", get(handlers::list_leads))
        .route("/leads/:id", get(handlers::get_lead))
        .route("/leads/:id/contact", post(handlers::contact_lead))
        .route("/leads/:id/qualify", post(handlers::qualify_lead))
        .route("/leads/:id/disqualify", post(handlers::disqualify_lead))
        .route("/leads/:id/convert", post(handlers::convert_lead))
        // Opportunities
        .route("/opportunities", post(handlers::create_opportunity))
        .route("/opportunities", get(handlers::list_opportunities))
        .route("/opportunities/:id", get(handlers::get_opportunity))
        .route("/opportunities/:id/advance", post(handlers::advance_opportunity_stage))
        .route("/opportunities/:id/close-won", post(handlers::close_opportunity_won))
        .route("/opportunities/:id/close-lost", post(handlers::close_opportunity_lost))
        // Activities
        .route("/activities", post(handlers::create_activity))
        .route("/activities", get(handlers::list_activities))
        .route("/activities/:id", get(handlers::get_activity))
        .route("/activities/:id/complete", post(handlers::complete_activity))
        .route("/activities/:id/cancel", post(handlers::cancel_activity))
}
