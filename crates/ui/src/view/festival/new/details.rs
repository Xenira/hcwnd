use api::{
    UiState,
    festival::new::{EventCreateDetailsStep, EventType},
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
    view::{
        View,
        festival::new::{schedule, step_indicator},
    },
};

const CURRENT_STEP: usize = 0;
pub const BASE_ROUTE: &str = "/details";
pub const FORM_ID: &str = "create_event_form";

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct DetailsStep<'a> {
    form: &'a EventCreateDetailsStep,
}

impl DetailsStep<'_> {
    // pub fn validate(&self, state: &UiState) -> Markup {
    //     let default = EventCreateDetailsStep::default();
    //
    //     let mut validation_results = Vec::new();
    //
    //     if let Some(name) = &self.details_step.name {
    //         validation_results.push(Self::validate_name(state, name));
    //     }
    //
    //     html! {
    //         @for validation in validation_results {
    //             (validation)
    //         }
    //     }
    // }

    #[must_use]
    pub fn validate_name(state: &UiState, name: &str) -> Markup {
        if name.trim().is_empty() {
            FormValidation::Required(
                t!("event.create.details.name.required", locale = &state.locale).to_string(),
            )
            .render()
        } else if (1..=5).contains(&name.chars().count()) {
            FormValidation::Invalid(
                t!(
                    "event.create.details.name.too_short",
                    locale = &state.locale
                )
                .to_string(),
            )
            .render()
        } else if name.chars().count() > 100 {
            FormValidation::Invalid(
                t!("event.create.details.name.too_long", locale = &state.locale).to_string(),
            )
            .render()
        } else {
            FormValidation::Valid(None).render()
        }
    }

    #[must_use]
    pub fn validate_description(state: &UiState, description: &str) -> Markup {
        if description.chars().count() > 5000 {
            FormValidation::Invalid(
                t!(
                    "event.create.details.description.too_long",
                    locale = &state.locale
                )
                .to_string(),
            )
            .render()
        } else {
            FormValidation::Valid(None).render()
        }
    }

    #[must_use]
    pub fn image_success(state: &UiState, image_url: &Url) -> Markup {
        html! {
            (FormValidation::Valid(Some(
            t!(
                "event.create.details.image.upload_success",
                locale = &state.locale
            )
            .to_string(),
        )))
            input type="hidden" name="image_url" value=(image_url) {}
        }
    }

    #[must_use]
    pub fn image_input(state: &UiState, required: bool) -> ImageInput<'_> {
        let image = ImageInput::builder()
            .name("image")
            .upload_url(api::routes::festival::new::details_step::upload_image::url())
            .ui_state(state)
            .kind_label(t!(
                "event.create.details_step.image.label",
                locale = &state.locale
            ))
            .preferred_aspect_ratio_label("16:9")
            .required(required)
            .build();

        image
    }
}

impl View for DetailsStep<'_> {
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
                    (t!("event.create.details_step.title", locale = &state.locale))
                }
            }
        };

        // let venue_form = match self.details_step.venue {
        //     Some(Venue::New { name, address, city, postal_code, country }) => {
        //         VenueInlineForm::builder()
        //             .state(state)
        //             .name(name)
        //             .address(address)
        //             .city(city)
        //             .postal_code(postal_code)
        //             .country(country)
        //             .build()
        //     }
        //     None =>
        let venue = &self.form.venue;
        let venue_form = VenueSelectOrCreate::builder()
            .state(state)
            .venue_opt(venue.as_ref())
            .build();

        let event_name = TextField::builder()
            .name("name")
            .label(t!(
                "event.create.details_step.name.label",
                locale = &state.locale
            ))
            .placeholder(t!(
                "event.create.details_step.name.placeholder",
                locale = &state.locale
            ))
            .value(&self.form.name)
            .validation_endpoint(api::routes::festival::new::details_step::validate_name::url())
            .required(true)
            .build();
        let theme = TextField::builder()
            .name("theme")
            .label(t!(
                "event.create.details_step.theme.label",
                locale = &state.locale
            ))
            .placeholder(t!(
                "event.create.details_step.theme.placeholder",
                locale = &state.locale
            ))
            .value_opt(self.form.theme.clone())
            .build();
        let event_type = Select::builder()
            .name("event_type")
            .label(t!(
                "event.create.details_step.type.label",
                locale = &state.locale
            ))
            .options(vec![
                (
                    EventType::Indoor.to_string(),
                    t!(
                        "event.create.details_step.type.indoor",
                        locale = &state.locale
                    )
                    .to_string(),
                ),
                (
                    EventType::Outdoor.to_string(),
                    t!(
                        "event.create.details_step.type.outdoor",
                        locale = &state.locale
                    )
                    .to_string(),
                ),
            ])
            .value(self.form.event_type.to_string())
            .required()
            .build();
        let description = TextArea::builder()
            .name("description")
            .label(t!(
                "event.create.details_step.description.label",
                locale = &state.locale
            ))
            .placeholder(t!(
                "event.create.details_step.description.placeholder",
                locale = &state.locale
            ))
            .value_opt(self.form.description.clone())
            .validation_endpoint(
                api::routes::festival::new::details_step::validate_description::url(),
            )
            .build();
        let image = Self::image_input(state, false);

        // TODO: Add hidden inputs

        let form = Form::builder()
            .state(state)
            .id(FORM_ID)
            .url(api::routes::festival::new::schedule_step::form::url())
            .header(form_header)
            .submit_label(t!("event.create.next", locale = &state.locale))
            .add_form_element(event_name)
            .add_form_element(theme)
            .add_form_element(event_type)
            .add_element(venue_form)
            .add_form_element(description)
            .add_form_element(image)
            .build();

        // let preview = EventCard::builder()
        //     .id(Uuid::nil())
        //     .name(step.name.unwrap_or_default())
        //     .location()

        html! {
            #create_event_details {
                (form)
                aside {
                    h2 {
                        (t!("event.create.details_step.preview.title", locale = &state.locale))
                    }
                    #preview {
                        (FestivalCard::builder()
                            .id(Uuid::nil())
                            .name(&self.form.name)
                            .location(t!("event.create.details_step.preview.location", locale = &state.locale).to_string())
                            .start_time(Local::now())
                            .end_time(Local::now())
                            .image(self.form.image_url.as_ref().map_or_default(Url::to_string))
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
