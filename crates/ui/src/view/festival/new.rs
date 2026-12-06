use std::borrow::Cow;

use api::{
    UiState,
    festival::new::{
        EventCreateConfirmStep, EventCreateDetailsStep, EventCreateForm, EventCreateScheduleStep,
        EventCreateStagesStep, EventCreateStep, EventType,
    },
};
use chrono::Local;
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;
use url::Url;
use uuid::Uuid;

use crate::{
    component::FestivalCard,
    event::create::{self},
    partial::festival::new::venue::VenueSelectOrCreate,
    primitive::{
        form::{Form, FormValidation},
        input::{ImageInput, TextArea, TextField},
        select::Select,
    },
    view::{View, festival::new::schedule::ScheduleStep},
};
use crate::{component::StepIndicator, view::festival::new::details::DetailsStep};

pub mod details;
pub mod schedule;

pub(crate) fn step_indicator(state: &api::UiState, current_step: usize) -> StepIndicator {
    StepIndicator::builder()
        .steps(vec![
            t!(
                "event.create.details_step.step_name",
                locale = &state.locale
            )
            .to_string(),
            t!(
                "event.create.schedule_step.step_name",
                locale = &state.locale
            )
            .to_string(),
            t!("event.create.stage_step.step_name", locale = &state.locale).to_string(),
            t!(
                "event.create.confirm_step.step_name",
                locale = &state.locale
            )
            .to_string(),
        ])
        .current_step(current_step)
        .build()
}

const CURRENT_STEP: usize = 0;
pub const FORM_ID: &str = "create_event_form";

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct CreateForm<'a> {
    form: &'a EventCreateForm,
    current_step: &'a EventCreateStep,
}

impl View for CreateForm<'_> {
    fn title(&self, state: &UiState) -> Cow<'_, str> {
        t!("event.create.details_step.title", locale = &state.locale)
    }

    fn render(&self, state: &UiState) -> Markup {
        match &self.current_step {
            EventCreateStep::Details => DetailsStep::builder()
                .form(&self.form.details)
                .build()
                .render(state),
            EventCreateStep::Schedule => ScheduleStep::builder()
                .form(&self.form.schedule)
                .event_name(self.form.details.name.as_str())
                .build()
                .render(state),
            _ => html! {
                p { "Not implemented yet" }
            },
        }
    }
}
