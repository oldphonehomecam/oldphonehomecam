//! One order at the CA: its checks answered, a new key and its certificate.

use instant_acme::{AuthorizationStatus, ChallengeType, Identifier, NewOrder, OrderStatus, RetryPolicy};

use crate::adapters::acme::Acme;
use crate::adapters::tls::Certs;
use crate::models::error::Error;

impl Acme {
    pub(crate) async fn order(&self, certs: &Certs) -> Result<(String, String), Error> {
        let account = self.account().await?;
        let ids: Vec<Identifier> = self.domains.iter().map(|d| Identifier::Dns(d.clone())).collect();
        let mut order = account.new_order(&NewOrder::new(&ids)).await?;
        let mut tokens = vec![];
        let mut auths = order.authorizations();
        while let Some(a) = auths.next().await {
            let mut a = a?;
            if a.status == AuthorizationStatus::Valid {
                continue;
            }
            if let Some(set) = &self.dns {
                let mut ch = a
                    .challenge(ChallengeType::Dns01)
                    .ok_or("the CA offers no DNS-01 challenge")?;
                set(Some(ch.key_authorization().dns_value())).await?;
                ch.set_ready().await?;
            } else {
                let mut ch = a
                    .challenge(ChallengeType::Http01)
                    .ok_or("the CA offers no HTTP-01 challenge")?;
                certs
                    .challenges
                    .lock()
                    .expect("challenge lock")
                    .insert(ch.token.clone(), ch.key_authorization().as_str().to_string());
                tokens.push(ch.token.clone());
                ch.set_ready().await?;
            }
        }
        let status = order.poll_ready(&RetryPolicy::default()).await;
        for t in &tokens {
            certs.challenges.lock().expect("challenge lock").remove(t);
        }
        if let Some(set) = &self.dns {
            let _ = set(None).await;
        }
        match status? {
            OrderStatus::Ready => {}
            s => return Err(format!("order not ready: {s:?}").into()),
        }
        let key = order.finalize().await?;
        let chain = order.poll_certificate(&RetryPolicy::default()).await?;
        Ok((chain, key))
    }
}
