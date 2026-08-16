use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::CrmError;
use crate::application::CrmResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> CrmError {
    CrmError::Database(e.to_string())
}

fn row_to_contact(row: &sqlx::postgres::PgRow) -> Result<Contact, CrmError> {
    Ok(Contact {
        id: row.try_get("id").map_err(|e| CrmError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| CrmError::Database(e.to_string()))?,
        first_name: row.try_get("first_name").map_err(|e| CrmError::Database(e.to_string()))?,
        last_name: row.try_get("last_name").map_err(|e| CrmError::Database(e.to_string()))?,
        email: row.try_get("email").map_err(|e| CrmError::Database(e.to_string()))?,
        phone: row.try_get("phone").map_err(|e| CrmError::Database(e.to_string()))?,
        company: row.try_get("company").map_err(|e| CrmError::Database(e.to_string()))?,
        position: row.try_get("position").map_err(|e| CrmError::Database(e.to_string()))?,
        is_active: row.try_get("is_active").map_err(|e| CrmError::Database(e.to_string()))?,
    })
}

fn row_to_lead(row: &sqlx::postgres::PgRow) -> Result<Lead, CrmError> {
    let source_str: String =
        row.try_get("source").map_err(|e| CrmError::Database(e.to_string()))?;
    let source = serde_json::from_str(&format!("\"{}\"", source_str)).unwrap_or(LeadSource::Other);
    let status_str: String =
        row.try_get("status").map_err(|e| CrmError::Database(e.to_string()))?;
    let status = serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(LeadStatus::New);
    Ok(Lead {
        id: row.try_get("id").map_err(|e| CrmError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| CrmError::Database(e.to_string()))?,
        contact_id: row.try_get("contact_id").map_err(|e| CrmError::Database(e.to_string()))?,
        source,
        status,
        estimated_value: row
            .try_get("estimated_value")
            .map_err(|e| CrmError::Database(e.to_string()))?,
        assigned_to: row.try_get("assigned_to").map_err(|e| CrmError::Database(e.to_string()))?,
    })
}

fn row_to_opportunity(row: &sqlx::postgres::PgRow) -> Result<Opportunity, CrmError> {
    let stage_str: String = row.try_get("stage").map_err(|e| CrmError::Database(e.to_string()))?;
    let stage = serde_json::from_str(&format!("\"{}\"", stage_str))
        .unwrap_or(OpportunityStage::Prospecting);
    Ok(Opportunity {
        id: row.try_get("id").map_err(|e| CrmError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| CrmError::Database(e.to_string()))?,
        lead_id: row.try_get("lead_id").map_err(|e| CrmError::Database(e.to_string()))?,
        contact_id: row.try_get("contact_id").map_err(|e| CrmError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| CrmError::Database(e.to_string()))?,
        stage,
        value: row.try_get("value").map_err(|e| CrmError::Database(e.to_string()))?,
        probability: row.try_get("probability").map_err(|e| CrmError::Database(e.to_string()))?,
        expected_close_date: row
            .try_get("expected_close_date")
            .map_err(|e| CrmError::Database(e.to_string()))?,
        assigned_to: row.try_get("assigned_to").map_err(|e| CrmError::Database(e.to_string()))?,
    })
}

fn row_to_activity(row: &sqlx::postgres::PgRow) -> Result<Activity, CrmError> {
    let activity_type_str: String =
        row.try_get("activity_type").map_err(|e| CrmError::Database(e.to_string()))?;
    let activity_type =
        serde_json::from_str(&format!("\"{}\"", activity_type_str)).unwrap_or(ActivityType::Note);
    let status_str: String =
        row.try_get("status").map_err(|e| CrmError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(ActivityStatus::Planned);
    Ok(Activity {
        id: row.try_get("id").map_err(|e| CrmError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| CrmError::Database(e.to_string()))?,
        contact_id: row.try_get("contact_id").map_err(|e| CrmError::Database(e.to_string()))?,
        opportunity_id: row
            .try_get("opportunity_id")
            .map_err(|e| CrmError::Database(e.to_string()))?,
        activity_type,
        subject: row.try_get("subject").map_err(|e| CrmError::Database(e.to_string()))?,
        description: row.try_get("description").map_err(|e| CrmError::Database(e.to_string()))?,
        due_date: row.try_get("due_date").map_err(|e| CrmError::Database(e.to_string()))?,
        status,
        assigned_to: row.try_get("assigned_to").map_err(|e| CrmError::Database(e.to_string()))?,
    })
}

#[derive(Clone)]
pub struct ContactRepository {
    pool: PgPool,
}

impl ContactRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, contact: &Contact) -> CrmResult<()> {
        sqlx::query(r#"INSERT INTO crm_contacts (id, tenant_id, first_name, last_name, email, phone, company, position, is_active) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        ).bind(contact.id).bind(contact.tenant_id).bind(&contact.first_name).bind(&contact.last_name)
        .bind(&contact.email).bind(&contact.phone).bind(&contact.company).bind(&contact.position).bind(contact.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> CrmResult<Option<Contact>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, first_name, last_name, email, phone, company, position, is_active FROM crm_contacts WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_contact(&r)).transpose()
    }

    pub async fn update(&self, contact: &Contact) -> CrmResult<()> {
        sqlx::query(r#"UPDATE crm_contacts SET first_name = $3, last_name = $4, email = $5, phone = $6, company = $7, position = $8, is_active = $9 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(contact.id).bind(contact.tenant_id).bind(&contact.first_name).bind(&contact.last_name)
        .bind(&contact.email).bind(&contact.phone).bind(&contact.company).bind(&contact.position).bind(contact.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> CrmResult<()> {
        sqlx::query("DELETE FROM crm_contacts WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct LeadRepository {
    pool: PgPool,
}

impl LeadRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, lead: &Lead) -> CrmResult<()> {
        sqlx::query(r#"INSERT INTO crm_leads (id, tenant_id, contact_id, source, status, estimated_value, assigned_to) VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        ).bind(lead.id).bind(lead.tenant_id).bind(lead.contact_id)
        .bind(serde_json::to_string(&lead.source).unwrap().trim_matches('"')).bind(serde_json::to_string(&lead.status).unwrap().trim_matches('"'))
        .bind(lead.estimated_value).bind(lead.assigned_to)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> CrmResult<Option<Lead>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, contact_id, source, status, estimated_value, assigned_to FROM crm_leads WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_lead(&r)).transpose()
    }

    pub async fn update(&self, lead: &Lead) -> CrmResult<()> {
        sqlx::query(r#"UPDATE crm_leads SET status = $3, estimated_value = $4 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(lead.id).bind(lead.tenant_id).bind(serde_json::to_string(&lead.status).unwrap().trim_matches('"')).bind(lead.estimated_value)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct OpportunityRepository {
    pool: PgPool,
}

impl OpportunityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, opportunity: &Opportunity) -> CrmResult<()> {
        sqlx::query(r#"INSERT INTO crm_opportunities (id, tenant_id, lead_id, contact_id, name, stage, value, probability, expected_close_date, assigned_to) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        ).bind(opportunity.id).bind(opportunity.tenant_id).bind(opportunity.lead_id).bind(opportunity.contact_id)
        .bind(&opportunity.name).bind(serde_json::to_string(&opportunity.stage).unwrap().trim_matches('"')).bind(opportunity.value)
        .bind(opportunity.probability).bind(opportunity.expected_close_date).bind(opportunity.assigned_to)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> CrmResult<Option<Opportunity>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, lead_id, contact_id, name, stage, value, probability, expected_close_date, assigned_to FROM crm_opportunities WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_opportunity(&r)).transpose()
    }

    pub async fn update(&self, opportunity: &Opportunity) -> CrmResult<()> {
        sqlx::query(r#"UPDATE crm_opportunities SET stage = $3, probability = $4, value = $5 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(opportunity.id).bind(opportunity.tenant_id).bind(serde_json::to_string(&opportunity.stage).unwrap().trim_matches('"'))
        .bind(opportunity.probability).bind(opportunity.value)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct ActivityRepository {
    pool: PgPool,
}

impl ActivityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, activity: &Activity) -> CrmResult<()> {
        sqlx::query(r#"INSERT INTO crm_activities (id, tenant_id, contact_id, opportunity_id, activity_type, subject, description, due_date, status, assigned_to) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        ).bind(activity.id).bind(activity.tenant_id).bind(activity.contact_id).bind(activity.opportunity_id)
        .bind(serde_json::to_string(&activity.activity_type).unwrap().trim_matches('"')).bind(&activity.subject).bind(&activity.description)
        .bind(activity.due_date).bind(serde_json::to_string(&activity.status).unwrap().trim_matches('"')).bind(activity.assigned_to)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> CrmResult<Option<Activity>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, contact_id, opportunity_id, activity_type, subject, description, due_date, status, assigned_to FROM crm_activities WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_activity(&r)).transpose()
    }

    pub async fn update(&self, activity: &Activity) -> CrmResult<()> {
        sqlx::query(r#"UPDATE crm_activities SET status = $3 WHERE id = $1 AND tenant_id = $2"#)
            .bind(activity.id)
            .bind(activity.tenant_id)
            .bind(serde_json::to_string(&activity.status).unwrap().trim_matches('"'))
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}
