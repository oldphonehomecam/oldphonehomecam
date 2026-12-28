//! The words for every reason that another program gives.

use crate::locales::fill;
use crate::locales::words::Words;
use protocol::{MAX_PASSWORD, MIN_PASSWORD, Reason};

/// Why it was refused, as the end of "Couldn't approve: …".
pub(crate) fn refusal(reason: &Reason, words: &Words) -> String {
    let words = &words.reasons;
    match reason {
        Reason::Failed { detail } if !detail.is_empty() => {
            return fill(words.failed_because, &[("detail", detail)]);
        }
        Reason::Wait { seconds } => return fill(words.wait, &[("seconds", seconds)]),
        Reason::PasswordLength => {
            return fill(
                words.password_length,
                &[("least", &MIN_PASSWORD), ("most", &MAX_PASSWORD)],
            );
        }
        Reason::NameLength { most } => return fill(words.name_length, &[("most", most)]),
        Reason::TooManyCameras { most } => return fill(words.too_many_cameras, &[("most", most)]),
        Reason::Failed { .. } | Reason::BadRequest | Reason::Unknown => words.failed,
        Reason::OtherVersion => words.other_version,
        Reason::LoginNeeded => words.login_needed,
        Reason::FreshLoginNeeded => words.log_in_again_first,
        Reason::OwnPasswordNeeded => words.choose_a_password_first,
        Reason::Suspended => words.suspended,
        Reason::EmailNeeded => words.email_needed,
        Reason::WrongPassword { .. } => words.wrong_password,
        Reason::CodeNeeded => words.code_needed,
        Reason::WrongCode { .. } => words.wrong_code,
        Reason::PasskeyUnknown => words.passkey_unknown,
        Reason::PasskeyFailed => words.passkey_failed,
        Reason::OnlyWayIn => words.only_way_in,
        Reason::BadEmail => words.bad_email,
        Reason::NoEmail => words.no_email,
        Reason::LinkExpired => words.link_expired,
        Reason::NoSuchHome => words.no_such_home,
        Reason::PlanNeeded => words.plan_needed,
        Reason::LimitReached => words.limit_reached,
        Reason::HomeOffline => words.home_offline,
        Reason::NotAtHome => words.not_at_home,
        Reason::SetUpAtComputer => words.set_up_at_computer,
        Reason::NotInCharge { .. } => words.not_in_charge,
        Reason::NoPlace => words.no_place,
        Reason::CameraWaits => words.camera_waits,
        Reason::CameraRemoved => words.camera_removed,
        Reason::CameraUnproven => words.camera_unproven,
        Reason::CameraOffline => words.camera_offline,
        Reason::CameraStays => words.camera_stays,
        Reason::VideoGone => words.video_gone,
        Reason::VideoAtHome => words.video_at_home,
        Reason::VideoOnCamera => words.video_on_camera,
        Reason::BadSound => words.bad_sound,
        Reason::CantPlay => words.cant_play,
        Reason::StillPlaying => words.still_playing,
        Reason::NeedsTap => words.needs_tap,
        Reason::SpeakerFailed => words.speaker_failed,
        Reason::NoAnswer => words.no_answer,
        Reason::NotAsking => words.not_asking,
        Reason::NoSuchComputer => words.no_such_computer,
        Reason::IsMain => words.is_main,
        Reason::IsInCharge => words.is_in_charge,
        Reason::NotACameraAddress => words.not_a_camera_address,
        Reason::CameraNotFound => words.camera_not_found,
        Reason::AddressElsewhere => words.address_elsewhere,
        Reason::NoSuchCamera => words.no_such_camera,
    }
    .into()
}
