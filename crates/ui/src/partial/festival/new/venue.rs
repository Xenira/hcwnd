use api::{UiState, festival::new::Venue};
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;

use crate::{
    component::{Icons, Lazy, SelectOrCreate, icon},
    partial::venue,
    primitive::input::{InputType, TextField},
    view::festival::new::details::FORM_ID,
};

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct VenueSelectOrCreate<'a> {
    state: &'a UiState,
    venue: Option<&'a Venue>,
}

impl Render for VenueSelectOrCreate<'_> {
    fn render(&self) -> Markup {
        let content = match self.venue.as_ref() {
            Some(Venue::Existing(id)) => SelectOrCreate::Selected(
                Lazy::<venue::inline_card::InlineCard>::builder()
                    .id(*id)
                    .build()
                    .render(),
            )
            .render(),
            Some(Venue::New {
                name,
                address,
                city,
                postal_code,
                country,
            }) => SelectOrCreate::Create(
                venue::VenueInlineForm::builder()
                    .form_id(FORM_ID)
                    .state(self.state)
                    .name(name.clone())
                    .address(address.clone())
                    .city(city.clone())
                    .postal_code(postal_code.clone())
                    .country(country.clone())
                    .build()
                    .render(),
            )
            .render(),
            None => SelectOrCreate::None {
                placeholder: t!(
                    "event.create.details_step.venue.placeholder",
                    locale = &self.state.locale
                ),
                search_url: api::routes::venue::search::url(),
                form_url: api::routes::festival::new::details_step::venue::new::url(),
            }
            .render(),
        };

        html! {
            label {
                (t!("event.create.details_step.venue.label", locale = &self.state.locale))
                (content)
            }
        }
    }
}

pub fn render_hidden_inputs(venue: &Venue) -> Markup {
    match venue {
        Venue::Existing(id) => html! {
            input form=(FORM_ID) type="hidden" name="venue.id" value=(id);
        },
        Venue::New {
            name,
            address,
            city,
            postal_code,
            country,
        } => html! {
            input form=(FORM_ID) type="hidden" name="venue.name" value=(name);
            input form=(FORM_ID) type="hidden" name="venue.address" value=(address);
            input form=(FORM_ID) type="hidden" name="venue.city" value=(city);
            input form=(FORM_ID) type="hidden" name="venue.postal_code" value=(postal_code);
            input form=(FORM_ID) type="hidden" name="venue.country" value=(country);
        },
    }
}
