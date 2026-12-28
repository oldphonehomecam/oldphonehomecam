//! Finds the homes this page can show.

use crate::adapters::http::{fetch_text, reachable};
use crate::models::found::Found;
use crate::models::res::Res;

/// The home whose home computer serves this page (none on the server's page).
pub async fn discover() -> Res<Vec<Found>> {
    let t = fetch_text("/api/discover", Some("{}")).await?;
    let mut list: Vec<Found> = serde_json::from_str(&t).map_err(|e| e.to_string())?;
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
