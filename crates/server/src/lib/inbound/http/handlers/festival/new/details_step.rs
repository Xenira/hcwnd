use std::{fs, ops::Deref};

use actix_htmx::{Htmx, SwapType};
use actix_multipart::form::{MultipartForm, bytes::Bytes, tempfile::TempFile};
use actix_session::Session;
use actix_web::{
    HttpResponse, Responder, get, post,
    web::{self, ServiceConfig},
};
use api::routes::festival::new::details_step as Route;
use api::{
    UiState,
    festival::new::{EventCreate, EventCreateDetailsStep},
};
use domain::user::models::user::User;
use imgproxy::{ImageUrl, SignedUrlRepo};
use log::info;
use maud::{Render as _, html};
use serde::Deserialize;
use serde_qs::web::QsForm;
use ui::{
    component::FestivalCard,
    event::create::{
        self,
        name_step::{self},
    },
    partial::venue::VenueInlineForm,
    primitive::form::FormValidation,
    view::{View as _, festival::new::details::DetailsStep},
};

use crate::inbound::http::{
    AppState,
    user::{RequestUser, UiStateExtractor},
};

mod venue;

pub fn configure(cfg: &mut ServiceConfig) {
    // cfg.service(web::scope(Route::venue::SEG).configure(venue::configure))
    //     .route(Route::form::SEG, web::get().to(details_step))
    //     .route(Route::form::SEG, web::post().to(details_step))
    //     // .route(Route::validate::SEG, web::post().to(validate))
    //     .route(Route::validate_name::SEG, web::post().to(validate_name))
    //     .route(
    //         Route::validate_description::SEG,
    //         web::post().to(validate_description),
    //     )
    //     .route(Route::upload_image::SEG, web::post().to(upload_image));
}

// async fn details_step(
//     _: RequestUser,
//     state: UiStateExtractor,
//     form: Option<QsForm<EventCreateDetailsForm>>,
//     htmx: Htmx,
// ) -> impl Responder {
//     let details = form.map_or_default(|f| f.into_inner());
//     let details_view = DetailsStep::builder().form(&details).build();
//
//     if htmx.is_htmx {
//         details_view.render(&state)
//     } else {
//         details_view.full_page(&state)
//     }
// }

// async fn submit(
//     _: RequestUser,
//

// async fn validate(
//     _: RequestUser,
//     state: UiStateExtractor,
//     image_repo: web::Data<SignedUrlRepo>,
//     form: QsForm<EventCreateDetailsStep>,
// ) -> impl Responder {
//     let card = FestivalCard::from_details_step(
//         &state,
//         &form,
//         form.image_url
//             .as_ref()
//             .map(|url| image_repo.get(&ImageUrl::new(url)).unwrap()),
//     );
//
//     let validation = DetailsStep::builder()
//         .details_step(form.deref())
//         .build()
//         .validate(&state);
//
//     html! {
//         (DetailsStep::validate_name(&state, &form.name.clone().unwrap_or_default()))
//         hx-partial hx-target="#preview" {
//             (card)
//         }
//     }
// }

async fn validate_name(
    _: RequestUser,
    state: UiStateExtractor,
    image_repo: web::Data<SignedUrlRepo>,
    form: QsForm<EventCreateDetailsStep>,
) -> impl Responder {
    let card = FestivalCard::from_details_step(
        &state,
        &form,
        form.image_url
            .as_ref()
            .map(|url| image_repo.get(&ImageUrl::new(url)).unwrap()),
    );

    html! {
        (DetailsStep::validate_name(&state, &form.name))
        hx-partial hx-target="#preview" {
            (card)
        }
    }
}

#[derive(Debug, MultipartForm)]
struct UploadImageForm {
    #[multipart(limit = "5MB")]
    image: TempFile,
}

async fn upload_image(
    _: RequestUser,
    state: UiStateExtractor,
    app_state: web::Data<AppState>,
    image_repo: web::Data<SignedUrlRepo>,
    htmx: Htmx,
    MultipartForm(form): MultipartForm<UploadImageForm>,
) -> impl Responder {
    info!("Received image upload request: {:?}", form.image);
    let bytes = fs::read(form.image.file.path()).unwrap();
    let url = app_state
        .event_service
        .upload_form_image(&bytes)
        .await
        .unwrap();

    let img = ImageUrl::new(&url);
    let href = image_repo.get(&img).unwrap();
    html! {
        (DetailsStep::image_success(&state, &url))
        hx-partial hx-target="#preview img,#preview .card-svg" hx-swap="outerHTML"{
            img src=(href);
        }
    }
}

async fn validate_description(
    _: RequestUser,
    state: UiStateExtractor,
    form: QsForm<EventCreateDetailsStep>,
) -> impl Responder {
    DetailsStep::validate_description(&state, &form.description.clone().unwrap_or_default())
}

// #[post("")]
// async fn details_step_form(
//     _: RequestUser,
//     state: UiStateExtractor,
//     htmx: Htmx,
//     form: QsForm<EventCreateDetailsStep>,
// ) -> impl Responder {
//     let details = form.into_inner();
//     let details_view = DetailsStep::builder().details_step(&details).build();
//
//     let body = if htmx.is_htmx {
//         details_view.render(&state)
//     } else {
//         details_view.full_page(&state)
//     };
//
//     HttpResponse::Ok()
//         .content_type("text/html")
//         .body(body.into_string())
// }
