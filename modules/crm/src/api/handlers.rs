use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::application::commands::*;
use crate::application::queries::*;
use crate::application::CrmService;
use crate::domain::*;

// ── Contact Handlers ──

pub async fn create_contact(
    State(_service): State<CrmService>,
    Json(_cmd): Json<CreateContactCommand>,
) -> Result<(StatusCode, Json<Contact>), StatusCode> {
    tracing::info!("Creating contact");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_contacts(
    State(_service): State<CrmService>,
    Query(_params): Query<ListContactsQuery>,
) -> Result<Json<Vec<ContactQueryResult>>, StatusCode> {
    tracing::info!("Listing contacts");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_contact(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<ContactQueryResult>, StatusCode> {
    tracing::info!("Getting contact");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn update_contact(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<UpdateContactCommand>,
) -> Result<Json<ContactQueryResult>, StatusCode> {
    tracing::info!("Updating contact");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn delete_contact(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Deleting contact");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Lead Handlers ──

pub async fn create_lead(
    State(_service): State<CrmService>,
    Json(_cmd): Json<CreateLeadCommand>,
) -> Result<(StatusCode, Json<Lead>), StatusCode> {
    tracing::info!("Creating lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_leads(
    State(_service): State<CrmService>,
    Query(_params): Query<ListLeadsQuery>,
) -> Result<Json<Vec<Lead>>, StatusCode> {
    tracing::info!("Listing leads");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_lead(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Lead>, StatusCode> {
    tracing::info!("Getting lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn contact_lead(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Lead>, StatusCode> {
    tracing::info!("Contacting lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn qualify_lead(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Lead>, StatusCode> {
    tracing::info!("Qualifying lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn disqualify_lead(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Lead>, StatusCode> {
    tracing::info!("Disqualifying lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn convert_lead(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<ConvertLeadCommand>,
) -> Result<Json<Opportunity>, StatusCode> {
    tracing::info!("Converting lead");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Opportunity Handlers ──

pub async fn create_opportunity(
    State(_service): State<CrmService>,
    Json(_cmd): Json<CreateOpportunityCommand>,
) -> Result<(StatusCode, Json<Opportunity>), StatusCode> {
    tracing::info!("Creating opportunity");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_opportunities(
    State(_service): State<CrmService>,
    Query(_params): Query<ListOpportunitiesQuery>,
) -> Result<Json<Vec<OpportunityQueryResult>>, StatusCode> {
    tracing::info!("Listing opportunities");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_opportunity(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<OpportunityQueryResult>, StatusCode> {
    tracing::info!("Getting opportunity");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn advance_opportunity_stage(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<AdvanceOpportunityStageCommand>,
) -> Result<Json<OpportunityQueryResult>, StatusCode> {
    tracing::info!("Advancing opportunity stage");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn close_opportunity_won(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<OpportunityQueryResult>, StatusCode> {
    tracing::info!("Closing opportunity as won");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn close_opportunity_lost(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<OpportunityQueryResult>, StatusCode> {
    tracing::info!("Closing opportunity as lost");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Activity Handlers ──

pub async fn create_activity(
    State(_service): State<CrmService>,
    Json(_cmd): Json<CreateActivityCommand>,
) -> Result<(StatusCode, Json<Activity>), StatusCode> {
    tracing::info!("Creating activity");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_activities(
    State(_service): State<CrmService>,
    Query(_params): Query<ListActivitiesQuery>,
) -> Result<Json<Vec<Activity>>, StatusCode> {
    tracing::info!("Listing activities");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_activity(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Activity>, StatusCode> {
    tracing::info!("Getting activity");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn complete_activity(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Activity>, StatusCode> {
    tracing::info!("Completing activity");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn cancel_activity(
    State(_service): State<CrmService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Activity>, StatusCode> {
    tracing::info!("Cancelling activity");
    Err(StatusCode::NOT_IMPLEMENTED)
}
