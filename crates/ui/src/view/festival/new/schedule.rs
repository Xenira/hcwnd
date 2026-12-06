use api::{UiState, festival::new::EventCreateScheduleStep};
use chrono::Local;
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;
use url::Url;
use uuid::Uuid;

use crate::{
    component::FestivalCard,
    event::create::{self},
    primitive::{
        form::{Form, FormValidation},
        input::ImageInput,
    },
    view::{
        View,
        festival::new::{schedule, step_indicator},
    },
};

const CURRENT_STEP: usize = 1;

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct ScheduleStep<'a> {
    form: &'a EventCreateScheduleStep,
    event_name: &'a str,
}

impl ScheduleStep<'_> {}

impl View for ScheduleStep<'_> {
    fn render(&self, state: &UiState) -> Markup {
        // let name_step = name_step::render_hidden_inputs(step.name.as_str());
        // let days_step = days_step::render_hidden_inputs(step.start_date, step.days.as_deref());
        // let stages_step = stage_step::render_hidden_inputs(step.stages.as_deref());
        // let confirm_step =
        //     confirm_step::render_hidden_inputs(step.source.as_deref(), step.source_url.as_ref());

        let form_header = html! {
            header {
                (step_indicator(state, CURRENT_STEP))
                h1 {
                    (t!("event.create.schedule_step.title", locale = &state.locale, name = &self.event_name))
                }
            }
        };
        // TODO: Add hidden inputs

        let form = Form::builder()
            .state(state)
            .id("create_event_form")
            .url(api::routes::festival::new::stages_step::form::url())
            // .content(form_content)
            .header(form_header)
            .submit_label(t!("event.create.next", locale = &state.locale))
            .build();

        // let preview = EventCard::builder()
        //     .id(Uuid::nil())
        //     .name(step.name.unwrap_or_default())
        //     .location()

        html! {
            #create_event_schedule {
                (form)
                aside {
                    h2 {
                        (t!("event.create.details_step.preview.title", locale = &state.locale))
                    }
                    #preview {
                        (FestivalCard::builder()
                            .id(Uuid::nil())
                            .name("")
                            .location(t!("event.create.details_step.preview.location", locale = &state.locale).to_string())
                            .start_time(Local::now())
                            .end_time(Local::now())
                            .image("")
                            .flair(t!("event.create.details_step.preview.flair", locale = &state.locale).to_string())
                            .non_interactive()
                            .build())
                    }
                }
            }
        }
    }

    fn title(&self, state: &UiState) -> std::borrow::Cow<'_, str> {
        t!("event.create.details_step.title", locale = &state.locale)
    }
}

#[must_use]
pub fn render_hidden_inputs(
    description: Option<&str>,
    website: Option<&Url>,
    image_url: Option<&Url>,
) -> Markup {
    html! {
        @if let Some(description) = description {
            input type="hidden" name="description" value=(description) {}
        }
        @if let Some(website) = website {
            input type="hidden" name="website" value=(website) {}
        }
        @if let Some(image_url) = image_url {
            input type="hidden" name="image_url" value=(image_url) {}
        }
    }
}
