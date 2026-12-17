use std::fmt::Display;

use api::UiState;
use maud::{Markup, Render, html};
use typed_builder::TypedBuilder;
use validatrix::DiagnosticError;

use crate::{
    component::{Icons, icon},
    htmx::HxEncoding,
    primitive::button::{Button, ButtonType},
};

pub trait FormValidationError {
    fn name(&self) -> &str;
    fn message(&self, state: &UiState) -> &str;
}

pub trait FormElement: Render {
    fn set_form(&mut self, id: &str);
    fn name(&self) -> String;
    fn add_diagnostic(&mut self, diagnostic: Box<dyn FormValidationError>);
    fn assign_matching_diagnostic(&mut self, diagnostic: Box<dyn FormValidationError>) -> bool {
        if self.name() == diagnostic.name() {
            self.add_diagnostic(diagnostic);
            true
        } else {
            false
        }
    }
    fn render_validated(&self, state: &UiState, validate: bool) -> Markup {
        self.render()
    }
    fn required(&self) -> bool {
        false
    }
    fn validate(&self) -> Option<FormValidation> {
        None
    }
}

pub enum Element<'a> {
    FormElement(Box<dyn FormElement + 'a>),
    Render(Markup),
}

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
#[builder(mutators(
    #[mutator(requires = [id, validation_result])]
    pub fn add_form_element(&mut self, element: impl FormElement + 'a) -> &mut Self {
        self.elements.push(Element::FormElement(Box::new(element)));

        self
    }

    pub fn add_element(&mut self, element: impl Render) -> &mut Self {
        self.elements.push(Element::Render(element.render()));

        self
    }
))]
pub struct Form<'a> {
    id: String,
    url: String,
    submit_label: String,
    #[builder(setter(!into))]
    state: &'a UiState,
    #[builder(default)]
    submit_icon: Option<Icons>,
    #[builder(default)]
    back_action: Option<BackAction>,
    #[builder(default)]
    method: Method,
    #[builder(default)]
    header: Option<Markup>,
    #[builder(default="main".to_string())]
    hx_target: String,
    #[builder(default = true)]
    hx_boost: bool,
    #[builder(default = true)]
    hx_push_url: bool,
    #[builder(default)]
    hx_encoding: Option<HxEncoding>,
    #[builder(via_mutators(init = vec![]))]
    elements: Vec<Element<'a>>,
    validation_result: Result<(), DiagnosticError>,
}

impl Form<'_> {
    pub fn add_form_element(&mut self, element: impl FormElement + 'static) -> &mut Self {
        self.elements.push(Element::FormElement(Box::new(element)));

        self
    }

    pub fn add_element(&mut self, element: impl Render) -> &mut Self {
        self.elements.push(Element::Render(element.render()));

        self
    }
}

impl Render for Form<'_> {
    fn render(&self) -> Markup {
        let valid = self
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::FormElement(e) => Some(e),
                _ => None,
            })
            .any(|e| !e.validate().is_some());

        let submit_button = Button::builder()
            .label(&self.submit_label)
            .button_type(ButtonType::Submit)
            .icon_opt(self.submit_icon.clone())
            .form_id(&self.id)
            .disabled(self.validation_result.is_err())
            .build();

        html! {
            section {
                form id=(self.id)
                    action=(self.url)
                    method=(self.method.to_string())
                    hx-target=(self.hx_target)
                    hx-boost=(self.hx_boost)
                    hx-push-url=(self.hx_push_url)
                    hx-encoding=[self.hx_encoding.as_ref().map(ToString::to_string)]
                {
                }

                @if let Some(header) = &self.header {
                    header {
                        (header)
                    }
                }
                @for element in &self.elements {
                    @match element {
                        Element::FormElement(e) => {
                            (e.render_validated(&self.state, true))
                        }
                        Element::Render(e) => {
                            (e)
                        }
                    }
                }
                footer {
                    @if let Some(back_action) = &self.back_action {
                        button.secondary
                            type="submit"
                            form=(self.id)
                            formaction=(back_action.url)
                            formnovalidate
                        {
                            @if let Some(i) = &back_action.icon {
                                (icon(i, None))
                            }
                            (back_action.label)
                        }
                    } @else {
                        span {}
                    }

                    (submit_button)
                }
            }
        }
    }
}

#[derive(TypedBuilder)]
#[builder(field_defaults(setter(into, strip_option(ignore_invalid, fallback_suffix = "_opt"))))]
pub struct BackAction {
    url: String,
    label: String,
    form_id: String,
    #[builder(default)]
    icon: Option<Icons>,
}

#[derive(Default)]
pub enum Method {
    Get,
    #[default]
    Post,
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "get"),
            Method::Post => write!(f, "post"),
        }
    }
}

#[derive(Debug)]
pub enum FormValidation {
    Valid(Option<String>),
    Info(String),
    Warning(String),
    Error(String),
    Critical(String),
}

impl Render for FormValidation {
    fn render(&self) -> Markup {
        match self {
            FormValidation::Valid(msg) => html! {
                span.success {
                    (icon(&Icons::ValidationSuccess, None))
                    @if let Some(msg) = msg  {
                        (msg)
                    }
                }
            },
            FormValidation::Info(msg) => html! {
                span.info {
                    (icon(&Icons::ValidationInfo, None))
                    (msg)
                }
            },
            FormValidation::Warning(msg) => html! {
                span.warning {
                    (icon(&Icons::ValidationWarning, None))
                    (msg)
                }
            },
            FormValidation::Error(msg) => html! {
                span.error {
                    (icon(&Icons::ValidationError, None))
                    (msg)
                }
            },
            FormValidation::Critical(msg) => html! {
                span.error {
                    (icon(&Icons::ValidationCritical, None))
                    (msg)
                }
            },
        }
    }
}
