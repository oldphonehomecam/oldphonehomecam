//! One choice about a camera.

use crate::actions::saving::change::Change;
use crate::locales::w;
use domain::{Between, CameraSettings, Orientation, StoragePlaces};

// ---- a camera

/// One thing about a camera.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum CameraSet {
    Name(String),
    Height(u32),
    Fps(u32),
    Before(u32),
    After(u32),
    Between(Between),
    /// its own places; none: as the home
    Own(Option<StoragePlaces>),
    Away(bool),
    Orientation(Option<Orientation>),
    Voice(Option<u8>),
    Look(bool),
}

impl Change for CameraSet {
    type Of = (String, CameraSettings);

    fn put(&self, (name, s): &mut Self::Of) {
        match self {
            Self::Name(v) => name.clone_from(v),
            Self::Height(v) => s.max_height = *v,
            Self::Fps(v) => s.fps = *v,
            Self::Before(v) => s.pre_roll_s = *v,
            Self::After(v) => s.post_roll_s = *v,
            Self::Between(v) => s.between = *v,
            Self::Own(v) => s.places = *v,
            Self::Away(v) => s.retired = *v,
            Self::Orientation(v) => s.orientation = *v,
            Self::Voice(v) => s.voice = *v,
            Self::Look(v) => s.recognise = *v,
        }
    }

    fn now(&self, (name, s): &Self::Of) -> Self {
        match self {
            Self::Name(_) => Self::Name(name.clone()),
            Self::Height(_) => Self::Height(s.max_height),
            Self::Fps(_) => Self::Fps(s.fps),
            Self::Before(_) => Self::Before(s.pre_roll_s),
            Self::After(_) => Self::After(s.post_roll_s),
            Self::Between(_) => Self::Between(s.between),
            Self::Own(_) => Self::Own(s.places),
            Self::Away(_) => Self::Away(s.retired),
            Self::Orientation(_) => Self::Orientation(s.orientation),
            Self::Voice(_) => Self::Voice(s.voice),
            Self::Look(_) => Self::Look(s.recognise),
        }
    }

    fn field(&self) -> (u8, &'static str) {
        match self {
            Self::Name(_) => (NAME, "name"),
            Self::Height(_) => (QUALITY, "quality"),
            Self::Fps(_) => (2, w().camera_settings.pictures_a_second),
            Self::Before(_) => (3, w().camera_settings.start_before),
            Self::After(_) => (4, w().camera_settings.go_on_after),
            Self::Between(_) => (5, w().camera_settings.pictures_between_videos),
            Self::Own(_) => (WHERE, w().retention.where_videos_are_kept),
            Self::Away(_) => (7, w().camera_settings.put_away),
            Self::Orientation(_) => (8, w().camera_settings.how_the_picture_is_turned),
            Self::Voice(_) => (9, w().camera_settings.your_voice_there),
            Self::Look(_) => (LOOK, w().camera_settings.say_what_moves),
        }
    }
}

pub(crate) const NAME: u8 = 0;

pub(crate) const QUALITY: u8 = 1;

pub(crate) const WHERE: u8 = 6;

pub(crate) const LOOK: u8 = 10;

/// the question whether to remove it
pub(crate) const REMOVE: u8 = 20;
