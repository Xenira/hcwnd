use std::ops::Deref as _;

use actix_web::{
    Responder,
    web::{self, ServiceConfig},
};
use api::routes::festival::new::details_step::venue as Route;
use maud::Render as _;
use ui::{
    partial::{festival::new::venue::VenueSelectOrCreate, venue::VenueInlineForm},
    view::festival::new::details::FORM_ID,
};

use crate::inbound::http::user::{RequestUser, UiStateExtractor};

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.route(Route::new::SEG, web::get().to(new_venue))
        .route(Route::reset::SEG, web::post().to(reset));
}

async fn new_venue(_: RequestUser, state: UiStateExtractor) -> impl Responder {
    VenueInlineForm::builder()
        .form_id(FORM_ID)
        .state(state.deref())
        .build()
        .render()
}

async fn reset(_: RequestUser, state: UiStateExtractor) -> impl Responder {
    VenueSelectOrCreate::builder()
        .state(state.deref())
        .venue_opt(None)
        .build()
        .render()
}
