use crate::models::monitored_website::MonitoredWebsite;
use serde::Deserialize;

/// Mesure envoyée par les plugins.
///
/// Les champs `id` et `user_id` encore présents dans le corps des requêtes sont ignorés :
/// l'utilisateur vient uniquement de la session.
#[derive(Debug, Clone, Deserialize)]
pub struct SaveMonitoredWebsiteRequest {
    pub url_domain: String,
    pub queries_quantity: i64,
    pub data_transferred: i64,
    pub resources: i64,
    pub loading_time: f64,
    pub carbon_footprint: f64,
    pub url_full: String,
    pub country: String,
}

impl SaveMonitoredWebsiteRequest {
    pub fn into_monitored_website(self, user_id: i64) -> MonitoredWebsite {
        MonitoredWebsite {
            id: 0, // ignoré à l'insertion
            url_domain: self.url_domain,
            user_id,
            queries_quantity: self.queries_quantity,
            data_transferred: self.data_transferred,
            resources: self.resources,
            loading_time: self.loading_time,
            carbon_footprint: self.carbon_footprint,
            url_full: self.url_full,
            country: self.country,
        }
    }
}
