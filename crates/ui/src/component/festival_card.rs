use std::ops::Not as _;

use api::{
    UiState,
    festival::{Festival, new::EventCreateDetailsStep},
};
use chrono::{DateTime, Local};
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;
use uuid::Uuid;

use crate::{
    component::{Icons, icon},
    primitive::{
        button::{ButtonClass, LinkButton},
        card::{Card, CardImage},
        card_svg::CardSvg,
        tag::Tag,
    },
};

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct FestivalCard {
    id: Uuid,
    name: String,
    #[builder(default)]
    theme: Option<String>,
    location: String,
    start_time: DateTime<Local>,
    end_time: DateTime<Local>,
    #[builder(default)]
    image: Option<String>,
    #[builder(default)]
    saved: bool,
    #[builder(default)]
    genres: Vec<String>,
    #[builder(default)]
    flair: Option<String>,
    #[builder(setter(!strip_option,strip_bool))]
    non_interactive: bool,
}

impl FestivalCard {
    #[must_use]
    pub fn from_details_step(
        state: &UiState,
        step: &EventCreateDetailsStep,
        imag_url: Option<String>,
    ) -> Self {
        Self::builder()
            .id(Uuid::nil())
            .name(&step.name)
            .theme_opt(step.theme.clone())
            .location(
                t!(
                    "event.create.details_step.preview.location",
                    locale = &state.locale
                )
                .to_string(),
            )
            .start_time(Local::now())
            .end_time(Local::now())
            .image_opt(imag_url)
            .flair(
                t!(
                    "event.create.details_step.preview.flair",
                    locale = &state.locale
                )
                .to_string(),
            )
            .non_interactive()
            .build()
    }
}

impl Render for FestivalCard {
    fn render(&self) -> Markup {
        let details_button = LinkButton::builder()
            .label("")
            .icon(Icons::OpenCard)
            .href(format!("/event/{}", self.id))
            .button_class(ButtonClass::Flat)
            .build();

        let image = if let Some(image) = &self.image {
            CardImage::Url(image.clone())
        } else {
            CardImage::Svg(
                CardSvg::builder()
                    .title(format!(
                        "{}{}",
                        self.name,
                        self.theme
                            .as_ref()
                            .map_or_default(|theme| format!(": {theme}"))
                    ))
                    .build(),
            )
        };

        let body = if self.genres.is_empty() {
            html! {}
        } else {
            html! {
                @if let Some(flair) = &self.flair {
                    .flair {
                        (Tag::builder()
                            .label(flair)
                            .build())
                    }
                }
                div {
                    @for (i, genre) in self.genres.iter().enumerate().take(5) {
                        (Tag::builder()
                            .label(genre.clone())
                            .index(i as u8)
                            .build())
                    }
                }
            }
        };

        let footer = html! {
            @if !self.non_interactive {
                (details_button)
            }
        };

        html! {
            .event-card {
                (Card::builder()
                    .image(image)
                    .header(html! {
                        strong {
                            (time_range(&self.start_time, &self.end_time))
                        }
                        hgroup {
                            h3 {
                                (self.name)
                                @if let Some(theme) = &self.theme {
                                    small {
                                        ": " (theme)
                                    }
                                }
                            }
                            p { (self.location) }
                        }
                    })
                    .body(body)
                    .footer(footer)
                    .build()
                    .render())
            }
        }
    }
}

impl From<&Festival> for FestivalCard {
    fn from(event: &Festival) -> Self {
        Self::builder()
            .id(event.id)
            .name(&event.name)
            .location("TBD")
            .start_time(Local::now())
            .end_time(Local::now())
            .image(&event.image_url)
            .saved(false)
            .build()
    }
}

fn time_range(start: &DateTime<Local>, end: &DateTime<Local>) -> String {
    if (*end - *start).num_days() < 1 {
        format!("{}", start.format("%d. %h %Y"))
    } else {
        format!("{} - {}", start.format("%d. %h"), end.format("%d. %h %Y"))
    }
}
