//! A refusal over HTTP: its reason as JSON, under the status that fits it.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use protocol::Reason;

use crate::models::error::Error;

/// What a page's request that can fail gives back; `?` turns a [`Reason`] or an error into one.
#[derive(Debug)]
pub struct Refusal(pub Reason);

impl Refusal {
    pub const fn status(&self) -> StatusCode {
        match self.0 {
            Reason::Failed { .. } | Reason::Unknown => StatusCode::INTERNAL_SERVER_ERROR,
            Reason::LoginNeeded
            | Reason::FreshLoginNeeded
            | Reason::EmailNeeded
            | Reason::WrongPassword { .. }
            | Reason::CodeNeeded
            | Reason::WrongCode { .. }
            | Reason::PasskeyUnknown
            | Reason::PasskeyFailed => StatusCode::UNAUTHORIZED,
            Reason::OwnPasswordNeeded
            | Reason::Suspended
            | Reason::PlanNeeded
            | Reason::LimitReached
            | Reason::NotAtHome
            | Reason::SetUpAtComputer
            | Reason::CameraRemoved
            | Reason::CameraWaits
            | Reason::CameraUnproven => StatusCode::FORBIDDEN,
            Reason::NoSuchHome
            | Reason::NoSuchCamera
            | Reason::NoSuchComputer
            | Reason::CameraNotFound
            | Reason::VideoGone => StatusCode::NOT_FOUND,
            Reason::OnlyWayIn | Reason::CameraStays | Reason::IsMain | Reason::IsInCharge | Reason::StillPlaying => {
                StatusCode::CONFLICT
            }
            Reason::Wait { .. } => StatusCode::TOO_MANY_REQUESTS,
            Reason::NoEmail
            | Reason::HomeOffline
            | Reason::NotInCharge { .. }
            | Reason::CameraOffline
            | Reason::VideoAtHome
            | Reason::VideoOnCamera
            | Reason::NoAnswer => StatusCode::SERVICE_UNAVAILABLE,
            Reason::OtherVersion
            | Reason::BadRequest
            | Reason::PasswordLength
            | Reason::BadEmail
            | Reason::LinkExpired
            | Reason::NameLength { .. }
            | Reason::NoPlace
            | Reason::BadSound
            | Reason::CantPlay
            | Reason::NeedsTap
            | Reason::SpeakerFailed
            | Reason::NotAsking
            | Reason::NotACameraAddress
            | Reason::AddressElsewhere
            | Reason::TooManyCameras { .. } => StatusCode::BAD_REQUEST,
        }
    }
}

/// What broke goes to the log: a page is told only that something did.
impl<E: Into<Error>> From<E> for Refusal {
    fn from(error: E) -> Self {
        let reason = Reason::from(error.into());
        let Reason::Failed { detail } = &reason else {
            return Self(reason);
        };
        eprintln!("a request failed: {detail}");
        Self(Reason::failed(""))
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.status(), axum::Json(self.0)).into_response()
    }
}
