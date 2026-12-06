use actix_htmx::Htmx;
use actix_web::{
    HttpResponse, Responder, ResponseError, get,
    web::{self, Data, ServiceConfig},
};
use anyhow::Context as _;
use domain::{festival::ports::EventService, user::models::user::User};
use thiserror::Error;
use ui::view::{Home, View};

use crate::inbound::http::{
    AppState,
    user::{Locale, UiStateExtractor},
};

pub mod artist;
pub mod assets;
pub mod create_artist;
#[cfg(debug_assertions)]
pub mod dev;
pub mod festival;
pub mod login;
pub mod logout;
pub mod signup;
pub mod swapbook;
pub mod venue;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(index)
        .service(web::scope("/_swapbook").configure(swapbook::configure))
        .service(
            web::scope(ui::view::artist::create::BASE_ROUTE).configure(create_artist::configure),
        )
        .service(web::scope(api::routes::assets::SEG).configure(assets::configure))
        .service(web::scope(api::routes::festival::SEG).configure(festival::configure))
        .service(web::scope(api::routes::artist::SEG).configure(artist::configure))
        .service(web::scope(api::routes::venue::SEG).configure(venue::configure))
        .service(web::scope(api::routes::sign_up::SEG).configure(signup::configure))
        .service(web::scope(api::routes::login::SEG).configure(login::configure))
        .service(web::scope(api::routes::logout::SEG).configure(logout::configure));

    #[cfg(debug_assertions)]
    cfg.service(web::scope(api::routes::_dev::SEG).configure(dev::configure));
}

#[derive(Error, Debug)]
pub enum HandlerError {
    #[error(transparent)]
    ServiceError(#[from] anyhow::Error),
}

impl ResponseError for HandlerError {
    fn error_response(&self) -> HttpResponse {
        match self {
            HandlerError::ServiceError(e) => {
                HttpResponse::InternalServerError().body(format!("Service error: {e}"))
            }
        }
    }
}

#[get("/")]
async fn index(
    state: UiStateExtractor,
    app_state: Data<AppState>,
    htmx: Htmx,
) -> Result<impl Responder, HandlerError> {
    let events = vec![];
    // let events = app_state
    //     .event_service
    //     .list_events()
    //     .await
    //     .context("Failed to list events")?
    //     .into_iter()
    //     .map(|event| app_state.event_mapper.map_event(&event))
    //     .collect::<Result<Vec<_>, _>>()?;
    // let list = EventListBuilder::default()
    //     .events(list_events(&event_repo, &image_repo, 1, 12).await?)
    //     .page(1)
    //     .has_more(false)
    //     .build()
    //     .expect("Failed to build event list");
    let view = Home::builder().events(events).build();
    let body = if htmx.is_htmx {
        view.render(&state)
    } else {
        view.full_page(&state)
    };

    Ok(HttpResponse::Ok()
        .content_type("text/html")
        .body(body.into_string()))
}
