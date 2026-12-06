use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;

use crate::{
    component::{Icons, icon},
    primitive::card_svg::CardSvg,
};

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct Card {
    #[builder(default)]
    header: Option<Markup>,
    #[builder(default)]
    body: Markup,
    #[builder(default)]
    footer: Option<Markup>,
    #[builder(default)]
    image: CardImage,
}

impl Render for Card {
    fn render(&self) -> Markup {
        html! {
            article {
                @match &self.image {
                    CardImage::Svg(svg) => {
                        (svg)
                    }
                    CardImage::Url(url) => {
                        img src=(url) {}
                    }
                    CardImage::None => {
                    }
                }
                section {
                    @if let Some(header) = &self.header {
                        header {
                            (header)
                        }
                    }
                   (self.body)
                    @if let Some(footer) = &self.footer {
                        footer {
                            (footer)
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum CardImage {
    #[default]
    None,
    Svg(CardSvg),
    Url(String),
}

impl From<Option<&String>> for CardImage {
    fn from(url: Option<&String>) -> Self {
        match url {
            Some(url) if !url.is_empty() => CardImage::Url(url.clone()),
            _ => CardImage::None,
        }
    }
}
