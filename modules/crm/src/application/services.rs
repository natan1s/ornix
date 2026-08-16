use crate::application::commands::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum CrmError {
    #[error("Contact not found: {0}")]
    ContactNotFound(Uuid),
    #[error("Lead not found: {0}")]
    LeadNotFound(Uuid),
    #[error("Opportunity not found: {0}")]
    OpportunityNotFound(Uuid),
    #[error("Activity not found: {0}")]
    ActivityNotFound(Uuid),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type CrmResult<T> = Result<T, CrmError>;

#[derive(Clone)]
pub struct CrmService {
    contact_repo: ContactRepository,
    lead_repo: LeadRepository,
    opportunity_repo: OpportunityRepository,
    activity_repo: ActivityRepository,
}

impl CrmService {
    pub fn new(
        contact_repo: ContactRepository,
        lead_repo: LeadRepository,
        opportunity_repo: OpportunityRepository,
        activity_repo: ActivityRepository,
    ) -> Self {
        Self { contact_repo, lead_repo, opportunity_repo, activity_repo }
    }

    pub async fn create_contact(&self, cmd: CreateContactCommand) -> CrmResult<Contact> {
        let mut contact = Contact::new(cmd.tenant_id, cmd.first_name, cmd.last_name);
        if let Some(email) = cmd.email {
            contact = contact.with_email(email);
        }
        if let Some(phone) = cmd.phone {
            contact = contact.with_phone(phone);
        }
        if let Some(company) = cmd.company {
            contact = contact.with_company(company);
        }
        if let Some(position) = cmd.position {
            contact = contact.with_position(position);
        }
        self.contact_repo.create(&contact).await?;
        Ok(contact)
    }

    pub async fn create_lead(&self, cmd: CreateLeadCommand) -> CrmResult<Lead> {
        let mut lead = Lead::new(cmd.tenant_id, cmd.contact_id, cmd.source);
        if let Some(value) = cmd.estimated_value {
            lead = lead.with_estimated_value(value);
        }
        if let Some(user_id) = cmd.assigned_to {
            lead = lead.assign_to(user_id);
        }
        self.lead_repo.create(&lead).await?;
        Ok(lead)
    }

    pub async fn convert_lead(&self, cmd: ConvertLeadCommand) -> CrmResult<(Lead, Opportunity)> {
        let mut lead = self
            .lead_repo
            .find_by_id(cmd.lead_id, cmd.tenant_id)
            .await?
            .ok_or(CrmError::LeadNotFound(cmd.lead_id))?;
        lead.convert().map_err(CrmError::BusinessRule)?;
        self.lead_repo.update(&lead).await?;

        let opportunity = Opportunity::new(
            cmd.tenant_id,
            lead.contact_id,
            cmd.opportunity_name,
            lead.estimated_value,
        )
        .from_lead(lead.id);
        self.opportunity_repo.create(&opportunity).await?;
        Ok((lead, opportunity))
    }

    pub async fn create_opportunity(
        &self,
        cmd: CreateOpportunityCommand,
    ) -> CrmResult<Opportunity> {
        let mut opportunity = Opportunity::new(cmd.tenant_id, cmd.contact_id, cmd.name, cmd.value);
        if let Some(lead_id) = cmd.lead_id {
            opportunity = opportunity.from_lead(lead_id);
        }
        if let Some(date) = cmd.expected_close_date {
            opportunity = opportunity.with_expected_close_date(date);
        }
        if let Some(user_id) = cmd.assigned_to {
            opportunity = opportunity.assign_to(user_id);
        }
        self.opportunity_repo.create(&opportunity).await?;
        Ok(opportunity)
    }

    pub async fn close_opportunity_won(
        &self,
        cmd: CloseOpportunityWonCommand,
    ) -> CrmResult<Opportunity> {
        let mut opportunity = self
            .opportunity_repo
            .find_by_id(cmd.opportunity_id, cmd.tenant_id)
            .await?
            .ok_or(CrmError::OpportunityNotFound(cmd.opportunity_id))?;
        opportunity.close_won().map_err(CrmError::BusinessRule)?;
        self.opportunity_repo.update(&opportunity).await?;
        Ok(opportunity)
    }

    pub async fn create_activity(&self, cmd: CreateActivityCommand) -> CrmResult<Activity> {
        let mut activity = Activity::new(cmd.tenant_id, cmd.activity_type, cmd.subject);
        if let Some(contact_id) = cmd.contact_id {
            activity = activity.for_contact(contact_id);
        }
        if let Some(opportunity_id) = cmd.opportunity_id {
            activity = activity.for_opportunity(opportunity_id);
        }
        if let Some(description) = cmd.description {
            activity = activity.with_description(description);
        }
        if let Some(due_date) = cmd.due_date {
            activity = activity.with_due_date(due_date);
        }
        if let Some(user_id) = cmd.assigned_to {
            activity = activity.assign_to(user_id);
        }
        self.activity_repo.create(&activity).await?;
        Ok(activity)
    }

    pub async fn complete_activity(&self, cmd: CompleteActivityCommand) -> CrmResult<Activity> {
        let mut activity = self
            .activity_repo
            .find_by_id(cmd.activity_id, cmd.tenant_id)
            .await?
            .ok_or(CrmError::ActivityNotFound(cmd.activity_id))?;
        activity.complete().map_err(CrmError::BusinessRule)?;
        self.activity_repo.update(&activity).await?;
        Ok(activity)
    }
}
