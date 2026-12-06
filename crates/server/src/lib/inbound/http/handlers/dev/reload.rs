use std::time::Duration;

use actix_web::{
    HttpResponse, Responder, get,
    web::{self, ServiceConfig},
};
use api::routes;
use es_entity::prelude::tokio;
use futures::stream;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(dev_reload);
}

#[get("")]
async fn dev_reload() -> impl Responder {
    // Never-ending comment-only SSE stream; the client only cares about connect/disconnect.
    let body = stream::unfold((), |_| async {
        tokio::time::sleep(Duration::from_secs(10)).await;
        Some((
            Ok::<_, actix_web::Error>(web::Bytes::from_static(b": ping\n\n")),
            (),
        ))
    });

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .streaming(body)
}
