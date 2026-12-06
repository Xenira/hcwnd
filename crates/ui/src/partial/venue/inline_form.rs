use api::UiState;
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;

use crate::{
    component::{Icons, icon},
    htmx::{HxMethod, HxSwap},
    primitive::{
        button::{Button, ButtonClass},
        input::{InputType, TextField},
    },
};

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct VenueInlineForm<'a> {
    form_id: &'a str,
    state: &'a UiState,
    #[builder(default)]
    name: Option<String>,
    #[builder(default)]
    address: Option<String>,
    #[builder(default)]
    city: Option<String>,
    #[builder(default)]
    postal_code: Option<String>,
    #[builder(default)]
    country: Option<String>,
}

impl Render for VenueInlineForm<'_> {
    fn render(&self) -> Markup {
        let form_icon = icon(&Icons::Location, None);
        let name_input = TextField::builder()
            .form_id(self.form_id)
            .name("venue.name")
            .label(t!("venue.name.label", locale = &self.state.locale))
            .placeholder(t!("venue.name.placeholder", locale = &self.state.locale))
            .input_type(InputType::Text)
            .value_opt(self.name.clone())
            .required(true)
            .build();
        let address_input = TextField::builder()
            .form_id(self.form_id)
            .name("venue.address")
            .label(t!("venue.address.label", locale = &self.state.locale))
            .placeholder(t!("venue.address.placeholder", locale = &self.state.locale))
            .input_type(InputType::Text)
            .value_opt(self.address.clone())
            .required(true)
            .build();
        let city_input = TextField::builder()
            .form_id(self.form_id)
            .name("venue.city")
            .label(t!("venue.city.label", locale = &self.state.locale))
            .placeholder(t!("venue.city.placeholder", locale = &self.state.locale))
            .input_type(InputType::Text)
            .value_opt(self.city.clone())
            .required(true)
            .build();
        let postal_code_input = TextField::builder()
            .form_id(self.form_id)
            .name("venue.postal_code")
            .label(t!("venue.postal_code.label", locale = &self.state.locale))
            .placeholder(t!(
                "venue.postal_code.placeholder",
                locale = &self.state.locale
            ))
            .input_type(InputType::Text)
            .value_opt(self.postal_code.clone())
            .required(true)
            .build();
        let country_input = TextField::builder()
            .form_id(self.form_id)
            .name("venue.country")
            .label(t!("venue.country.label", locale = &self.state.locale))
            .placeholder(t!("venue.country.placeholder", locale = &self.state.locale))
            .input_type(InputType::Text)
            .value_opt(self.country.clone())
            .required(true)
            .build();

        let reset_button = Button::builder()
            .label("X")
            .class(ButtonClass::Link)
            .hx_method(HxMethod::Post(
                api::routes::festival::new::details_step::venue::reset::url(),
            ))
            .hx_swap(HxSwap::OuterHtml)
            .hx_target("closest label")
            .build();

        html! {
            section {
                header {
                    (form_icon)
                    (t!("venue.form.title", locale = &self.state.locale))
                    (reset_button)
                }
                (name_input)
                (address_input)
                .form_row {
                    (city_input)
                    (postal_code_input)
                }
                (country_input)
            }
        }
    }
}
