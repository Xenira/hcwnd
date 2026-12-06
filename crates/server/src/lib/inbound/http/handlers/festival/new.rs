use std::future::{Ready, ready};

use actix_htmx::Htmx;
use actix_session::Session;
use actix_web::{
    HttpResponse, Responder,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
    post, web,
};
use anyhow::Context as _;
use api::{
    day::EventDay,
    festival::new::{EventCreate, EventCreateConfirmStep, EventCreateFormData, EventCreateStep},
    routes::festival::new as Route,
};
use domain::{
    festival::models::{
        day::CreateDayRequest,
        festival::{
            CreateEventRequest, EventDaysCreateRequests, EventDescription, EventName, ImageUrl,
            WebsiteUrl,
        },
    },
    proposal::ProposalSource,
};
use futures::future::LocalBoxFuture;
use maud::{Markup, Render};
use serde_qs::web::QsForm;
use thiserror::Error;
use ui::view::{View as _, festival::new::CreateForm};

use crate::inbound::http::{
    AppState,
    rbac::{New, Require},
    user::{RequestUser, UiStateExtractor},
};

pub mod confirm_step;
pub mod details_step;
pub mod schedule_step;
pub mod stages_step;

// #[derive(Error, Debug)]
// enum EventCreateError {
//     MissingDetails,
//     MissingSchedule,
//     MissingStages,
//     MissingConfirm,
// }

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope(api::routes::festival::new::details_step::SEG)
            .configure(details_step::configure),
    )
    .service(
        web::scope(api::routes::festival::new::schedule_step::SEG)
            .configure(schedule_step::configure),
    )
    .route(&Route::main::SEG, web::get().to(create_festival_form));
    // .service(web::scope(ui::view::event::new::stages::BASE_ROUTE).configure(stages_step::configure))
    // .service(
    //     web::scope(ui::event::create::confirm_step::BASE_ROUTE).configure(confirm_step::configure),
    // )
    // .service(create_event);
}

// struct CreateState;
//
// impl<S, B> Transform<S, ServiceRequest> for CreateState
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = actix_web::Error>,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<B>;
//     type Error = actix_web::Error;
//     type InitError = ();
//     type Transform = CreateStateMiddleware<S>;
//     type Future = Ready<Result<Self::Transform, Self::InitError>>;
//
//     fn new_transform(&self, service: S) -> Self::Future {
//         ready(Ok(CreateStateMiddleware { service }))
//     }
// }
//
// pub struct CreateStateMiddleware<S> {
//     service: S,
// }
//
// impl<S, B> Service<ServiceRequest> for CreateStateMiddleware<S>
// where
//     S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = actix_web::Error>,
//     S::Future: 'static,
//     B: 'static,
// {
//     type Response = ServiceResponse<B>;
//     type Error = actix_web::Error;
//     type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;
//
//     forward_ready!(service);
//
//     fn call(&self, req: ServiceRequest) -> Self::Future {
//         println!("Hi from start. You requested: {}", req.path());
//
//         let fut = self.service.call(req);
//
//         Box::pin(async move {
//             let res = fut.await?;
//
//             println!("Hi from response");
//             Ok(res)
//         })
//     }
// }

async fn create_festival_form(
    _: RequestUser,
    state: UiStateExtractor,
    session: Session,
    htmx: Htmx,
) -> impl Responder {
    let form: EventCreate = session
        .get("event_create")
        .unwrap_or_default()
        .unwrap_or_default();

    let event_create_form = CreateForm::builder()
        .form(&form.form)
        .current_step(&form.step)
        .build();

    if htmx.is_htmx {
        event_create_form.render(&state)
    } else {
        event_create_form.full_page(&state)
    }
}

async fn submit(
    user: Require<New>,
    state: UiStateExtractor,
    session: Session,
    form: QsForm<EventCreateFormData>,
    htmx: Htmx,
) -> impl Responder {
    let form = form.into_inner();
    session.update_or("event_create", EventCreate::default(), |mut data| {
        match form {
            EventCreateFormData::Details(details) => {
                data.form.details = details;
                data.step = EventCreateStep::Schedule;
            }
            EventCreateFormData::Schedule(schedule) => {
                data.form.schedule = schedule;
                data.step = EventCreateStep::Stages;
            }
            EventCreateFormData::Stages(stages) => {
                data.form.stages = stages;
                data.step = EventCreateStep::Confirm;
            }
            EventCreateFormData::Confirm(confirm) => data.form.confirm = confirm,
        }

        data
    });

    let form: EventCreate = session
        .get("event_create")
        .unwrap_or_default()
        .unwrap_or_default();

    let event_create_form = CreateForm::builder()
        .form(&form.form)
        .current_step(&form.step)
        .build();

    event_create_form.render(&state)
}

// fn get_form_view(
//     data: &EventCreateData,
//     state: &UiStateExtractor,
//     last_form: Option<EventCreate>,
// ) -> impl Render {
//     if let Some(last_form) = last_form {}
// }

// impl TryFrom<EventCreateConfirmStep> for CreateEventRequest {
//     type Error = anyhow::Error;
//
//     fn try_from(value: EventCreateConfirmStep) -> Result<Self, Self::Error> {
//         let source = value.source.context("Source is required")?;
//         let source = ProposalSource::try_new(source)?;
//         let source_url = value.source_url.map(|url| url.try_into()).transpose()?;
//
//         let name = EventName::try_new(value.name)?;
//         let description = EventDescription::try_new(value.description)?;
//         let website_url = WebsiteUrl::try_new(value.website)?;
//         let image_url = ImageUrl::try_new(value.image_url)?;
//         let start_date = value.start_date;
//
//         let days = value
//             .days
//             .into_iter()
//             .map(CreateDayRequest::try_from)
//             .collect::<Result<Vec<_>, _>>()?;
//         let days = EventDaysCreateRequests::try_new(days)?;
//
//         Ok(CreateEventRequest::new(
//             name,
//             description,
//             start_date,
//             days,
//             website_url,
//             image_url,
//             source,
//             source_url,
//         ))
//     }
// }

// impl TryFrom<EventDay> for CreateDayRequest {
//     type Error = anyhow::Error;
//
//     fn try_from(value: EventDay) -> Result<Self, Self::Error> {
//         // Implement the conversion logic here
//         Ok(CreateDayRequest::new(
//             value.day.try_into()?,
//             value.start_time,
//             value.end_time,
//         ))
//     }
// }

// #[post("")]
// async fn create_event(
//     app_state: web::Data<AppState>,
//     user: RequestUser,
//     form: QsForm<EventCreateConfirmStep>,
//     htmx: Htmx,
// ) -> impl Responder {
//     let req = form
//         .into_inner()
//         .try_into()
//         .expect("Failed to convert form into CreateEventRequest");
//     let event = app_state
//         .event_service
//         .create_event(&req, user.id())
//         .await
//         .expect("Failed to create event");
//
//     let event_url = format!("{}/{event}", ui::event::BASE_ROUTE);
//     if htmx.is_htmx {
//         htmx.redirect_with_swap(event_url.clone());
//         htmx.push_url(event_url);
//         HttpResponse::Created().finish()
//     } else {
//         HttpResponse::Created()
//             .append_header(("Location", event_url))
//             .finish()
//     }
// }
