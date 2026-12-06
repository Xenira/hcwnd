use std::fmt::Display;

use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;

use crate::{
    component::Icons,
    htmx::{HxMethod, HxMethodOption as _, HxSwap},
    primitive::form::FormElement,
};

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct Button {
    label: String,
    #[builder(default)]
    icon: Option<Icons>,
    #[builder(default)]
    #[allow(clippy::struct_field_names)]
    class: ButtonClass,
    #[builder(default)]
    button_type: ButtonType,
    #[builder(default)]
    disabled: bool,
    #[builder(default)]
    hx_method: Option<HxMethod>,
    #[builder(default)]
    hx_target: Option<String>,
    #[builder(default)]
    hx_swap: Option<HxSwap>,
    #[builder(default)]
    form_id: Option<String>,
}

impl Render for Button {
    fn render(&self) -> Markup {
        html! {
            button
                type=(self.button_type)
                class=(self.class.as_str())
                disabled[self.disabled]
                form=[self.form_id.as_ref()]
                hx-get=[self.hx_method.get_option()]
                hx-post=[self.hx_method.post_option()]
                hx-put=[self.hx_method.put_option()]
                hx-delete=[self.hx_method.delete_option()]
                hx-target=[self.hx_target.as_ref()]
                hx-swap=[self.hx_swap.as_ref()]
            {
                (button_content(&self.label, self.icon.as_ref()))
            }
        }
    }
}

impl FormElement for Button {
    fn set_form(&mut self, id: &str) {
        self.form_id = Some(id.to_string());
    }
}

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct LinkButton {
    label: String,
    href: String,
    #[builder(default="main".to_string())]
    target: String,
    #[builder(default = true)]
    boost: bool,
    #[builder(default = true)]
    push_url: bool,
    #[builder(default)]
    icon: Option<Icons>,
    #[builder(default)]
    #[allow(clippy::struct_field_names)]
    button_class: ButtonClass,
}

impl Render for LinkButton {
    fn render(&self) -> Markup {
        html! {
            a
                role="button"
                href=(&self.href)
                class=(self.button_class.as_str())
                hx-boost=(self.boost)
                hx-target=(self.target)
                hx-push-url=(self.push_url)
            {
                (button_content(&self.label, self.icon.as_ref()))
            }
        }
    }
}

fn button_content(label: &str, icon: Option<&Icons>) -> Markup {
    let icon_markup = if let Some(i) = icon {
        crate::component::icon(i, None)
    } else {
        html! {}
    };

    html! {
        (icon_markup)
        @if !label.is_empty() {
            span {
                (label)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum ButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

impl Display for ButtonType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ButtonType::Button => write!(f, "button"),
            ButtonType::Submit => write!(f, "submit"),
            ButtonType::Reset => write!(f, "reset"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum ButtonClass {
    #[default]
    Primary,
    Secondary,
    Flat,
    Link,
}

impl ButtonClass {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonClass::Primary => "primary",
            ButtonClass::Secondary => "secondary",
            ButtonClass::Flat => "flat",
            ButtonClass::Link => "link",
        }
    }
}
