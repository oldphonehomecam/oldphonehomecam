//! Finds the homes this page can show.

use crate::adapters::http::{reachable, read};
use crate::models::res::Res;
use protocol::answers::Found;

/// The home whose home computer serves this page (none on the server's page).
pub async fn discover() -> Res<Vec<Found>> {
    let mut list: Vec<Found> = read("POST", "/api/discover", Some(serde_json::json!({}))).await?;
    for f in &mut list {
        if let (Some(name), Some(ip)) = (&f.secure, &f.secure_ip)
            && name != ip
            && !reachable(name).await
        {
            f.secure = Some(ip.clone());
        }
    }
    Ok(list)
}
