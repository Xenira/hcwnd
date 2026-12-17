use std::fmt::Display;

use maud::{Markup, html};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Icons {
    ActImagePlaceholder,
    AddAct,
    ArtistImagePlaceholder,
    Attendees,
    Close,
    Create,
    Date,
    Downvote,
    Dropdown,
    Edit,
    EditCancel,
    EndDate,
    EndTime,
    EventDetails,
    EventLineup,
    EventTimetable,
    FormStepArrow,
    FormStepComplete,
    Like,
    Loading,
    Location,
    MoreMenu,
    NoActs,
    NoTimetable,
    OpenCard,
    Stage,
    StartTime,
    Unlike,
    Upvote,
    ValidationCritical,
    ValidationError,
    ValidationInfo,
    ValidationSuccess,
    ValidationWarning,
    Verified,
    Website,
}

impl Display for Icons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ph-")?;

        #[allow(clippy::match_same_arms)]
        match self {
            Icons::ActImagePlaceholder => write!(f, "vinyl-record"),
            Icons::AddAct => write!(f, "user-circle-plus"),
            Icons::ArtistImagePlaceholder => write!(f, "vinyl-record"),
            Icons::Attendees => write!(f, "users"),
            Icons::Close => write!(f, "x"),
            Icons::Create => write!(f, "plus"),
            Icons::Date => write!(f, "calendar"),
            Icons::Downvote => write!(f, "thumbs-down"),
            Icons::Dropdown => write!(f, "caret-down"),
            Icons::Edit => write!(f, "pencil-simple"),
            Icons::EditCancel => write!(f, "pencil-simple-slash"),
            Icons::EndDate => write!(f, "calendar-slash"),
            Icons::EndTime => write!(f, "clock-countdown"),
            Icons::EventDetails => write!(f, "article"),
            Icons::EventLineup => write!(f, "users-three"),
            Icons::EventTimetable => write!(f, "calendar-dots"),
            Icons::FormStepArrow => write!(f, "arrow-right"),
            Icons::FormStepComplete => write!(f, "check"),
            Icons::Like => write!(f, "heart"),
            Icons::Loading => write!(f, "vinyl-record"),
            Icons::Location => write!(f, "map-pin"),
            Icons::MoreMenu => write!(f, "dots-three"),
            Icons::NoActs => write!(f, "user-circle-dashed"),
            Icons::NoTimetable => write!(f, "mask-sad"),
            Icons::OpenCard => write!(f, "caret-right"),
            Icons::Stage => write!(f, "map-pin-area"),
            Icons::StartTime => write!(f, "clock"),
            Icons::Unlike => write!(f, "heart-break"),
            Icons::Upvote => write!(f, "thumbs-up"),
            Icons::ValidationCritical => write!(f, "warning-octagon"),
            Icons::ValidationError => write!(f, "warning-circle"),
            Icons::ValidationInfo => write!(f, "info"),
            Icons::ValidationSuccess => write!(f, "check"),
            Icons::ValidationWarning => write!(f, "warning"),
            Icons::Verified => write!(f, "seal-check"),
            Icons::Website => write!(f, "globe"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Style {
    Bold,
    Duotone,
    Fill,
    Light,
    #[default]
    Regular,
    Thin,
}

impl Display for Style {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Style::Bold => write!(f, "ph-bold"),
            Style::Duotone => write!(f, "ph-duotone"),
            Style::Fill => write!(f, "ph-fill"),
            Style::Light => write!(f, "ph-light"),
            Style::Regular => write!(f, "ph"),
            Style::Thin => write!(f, "ph-thin"),
        }
    }
}

#[must_use]
pub fn icon(icon: &Icons, icon_style: Option<Style>) -> Markup {
    html! {
        i .(icon) .(icon_style.unwrap_or_default()) {}
    }
}
