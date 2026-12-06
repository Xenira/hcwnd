use std::{collections::HashMap, fmt::Display};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use crate::{
    day::{EventDay, NewEventDay},
    serde_utils::SwitchValue,
};

pub mod validation;

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct EventCreate {
    pub step: EventCreateStep,
    pub form: EventCreateForm,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub enum EventCreateStep {
    #[default]
    Details = 0,
    Schedule = 1,
    Stages = 2,
    Confirm = 3,
}

#[derive(Debug, Deserialize)]
pub enum EventCreateFormData {
    Details(EventCreateDetailsStep),
    Schedule(EventCreateScheduleStep),
    Stages(EventCreateStagesStep),
    Confirm(EventCreateConfirmStep),
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct EventCreateForm {
    #[serde(flatten)]
    pub details: EventCreateDetailsStep,
    #[serde(flatten)]
    pub schedule: EventCreateScheduleStep,
    #[serde(flatten)]
    pub stages: EventCreateStagesStep,
    #[serde(flatten)]
    pub confirm: EventCreateConfirmStep,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct EventCreateDetailsStep {
    // Details Step
    pub name: String,
    #[serde(default, deserialize_with = "crate::serde_utils::empty_string_as_none")]
    pub theme: Option<String>,
    pub event_type: EventType,
    #[serde(default, deserialize_with = "crate::serde_utils::empty_string_as_none")]
    pub description: Option<String>,
    pub venue: Option<Venue>,
    pub image_url: Option<Url>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EventCreateScheduleStep {
    // Schedule Step
    pub start_date: NaiveDate,
    pub days: Vec<NewEventDay>,
}

impl Default for EventCreateScheduleStep {
    fn default() -> Self {
        Self {
            start_date: chrono::Local::now().date_naive(),
            days: vec![NewEventDay {
                n: 1,
                start_time: None,
                end_time: None,
            }],
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EventCreateStagesStep {
    pub stages: Vec<EventStage>,
}

impl Default for EventCreateStagesStep {
    fn default() -> Self {
        Self {
            stages: vec![EventStage::default()],
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct EventCreateConfirmStep {
    // Review Step
    pub website: Option<Url>,
    pub source: String,
    #[serde(default, deserialize_with = "crate::serde_utils::empty_string_as_none")]
    pub source_url: Option<Url>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Venue {
    Existing(Uuid),
    New {
        name: String,
        address: String,
        city: String,
        postal_code: String,
        country: String,
    },
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub enum EventType {
    #[default]
    Indoor,
    Outdoor,
}

impl Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::Indoor => write!(f, "Indoor"),
            EventType::Outdoor => write!(f, "Outdoor"),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventStage {
    pub name: String,
    pub closed_days: HashMap<usize, SwitchValue>,
}

impl Default for EventStage {
    fn default() -> Self {
        Self {
            name: "Main Stage".to_string(),
            closed_days: HashMap::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct EventCreateStageStep {
    pub name: String,
    pub description: String,
    pub website: Url,
    pub image_url: Url,
    pub start_date: NaiveDate,
    pub days: Vec<EventDay>,
    #[serde(default)]
    pub stages: Vec<EventStage>,
    pub source: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_utils::empty_string_as_none")]
    pub source_url: Option<Url>,
}

impl EventCreateStageStep {
    pub fn populate_stages(&mut self) {
        if self.stages.is_empty() {
            self.stages.push(EventStage::default());
        }
    }
}
