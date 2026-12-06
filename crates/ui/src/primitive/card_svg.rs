use std::{
    f32::consts::PI,
    hash::{DefaultHasher, Hash as _, Hasher},
};

use itertools::Itertools;
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;

#[derive(TypedBuilder, Clone, Debug)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct CardSvg {
    title: String,
}

impl Render for CardSvg {
    fn render(&self) -> Markup {
        html! {
            div class="card-svg" {
                svg xmlns="http://www.w3.org/2000/svg" role="img" {
                    rect width="100%" height="100%" fill=(self.color());
                }
                hgroup {
                    h1 {
                        (self.initials())
                    }
                    span {
                        (self.title)
                    }
                }
            }
        }
    }
}

impl CardSvg {
    fn color(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.title.hash(&mut hasher);
        let hue = (hasher.finish() % 360) as u32;

        format!("oklch(0.6 0.19 {hue})")
    }

    // Get the initials of the first two words
    // If only one word, return the first two letters of that word
    fn initials(&self) -> String {
        let mut words = self
            .title
            .split_whitespace()
            .map(|w| w.chars().filter(|c| c.is_alphabetic()))
            .filter_map(|mut chars| chars.next().map(|c| std::iter::once(c).chain(chars)))
            .take(2);

        match (words.next(), words.next()) {
            (Some(first), Some(second)) => first.interleave(second).take(2).collect::<String>(),
            (Some(first), None) => first.cycle().take(2).collect::<String>(),
            _ => String::new(),
        }
    }
    // Color
}
