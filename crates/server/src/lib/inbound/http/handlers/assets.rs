use actix_web::{
    HttpResponse, Responder, get,
    web::{self, ServiceConfig},
};
use mime_guess::from_path;
use rust_embed::{Embed, RustEmbed};

#[derive(Embed)]
#[folder = "../../node_modules/@phosphor-icons/web/src/regular/"]
#[include = "*.woff2"]
#[include = "*.woff"]
#[include = "*.ttf"]
#[include = "*.css"]
struct IconsRegular;

#[derive(Embed)]
#[folder = "../../node_modules/@phosphor-icons/web/src/fill/"]
#[include = "*.woff2"]
#[include = "*.woff"]
#[include = "*.ttf"]
#[include = "*.css"]
struct IconsFill;

#[derive(Embed)]
#[folder = "../../node_modules/@fontsource/open-sans/"]
#[include = "files/*.woff2"]
#[include = "files/*.woff"]
#[include = "index.css"]
struct OpenSans;

#[derive(Embed)]
#[folder = "../../node_modules/@fontsource/outfit/files/"]
#[include = "*.woff2"]
#[include = "*.woff"]
struct Geist;

#[cfg(debug_assertions)]
const LIVE_RELOAD_JS: &str = include_str!("../../../../../../../assets/live_reload.js");

const MU_CSS: &str =
    include_str!("../../../../../../../node_modules/@digicreon/mucss/dist/mu.slate.css");
const STYLE_CSS: &str = include_str!(concat!(env!("ASSET_OUT_DIR"), "/style.css"));
const HTMX_JS: &str = include_str!("../../../../../../../node_modules/htmx.org/dist/htmx.min.js");

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(mu_css)
        .service(style_css)
        .service(htmx_js)
        .service(fonts)
        .service(geist_font);

    #[cfg(debug_assertions)]
    cfg.service(live_reload_js);

    // These need to be registered last, because they are catch-all routes that will match any path.
    cfg.service(icons_fill_index).service(icons_index);
}

#[get("{_:.*-Fill.*}")]
async fn icons_fill_index(path: web::Path<String>) -> impl Responder {
    handle_embedded_file::<IconsFill>(&path)
}

#[get("{_:.*}")]
async fn icons_index(path: web::Path<String>) -> impl Responder {
    handle_embedded_file::<IconsRegular>(&path)
}

#[get("/mu.css")]
async fn mu_css() -> impl Responder {
    HttpResponse::Ok().content_type("text/css").body(MU_CSS)
}

#[get("/style.css")]
async fn style_css() -> impl Responder {
    HttpResponse::Ok().content_type("text/css").body(STYLE_CSS)
}

#[get("/htmx.min.js")]
async fn htmx_js() -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/javascript")
        .body(HTMX_JS)
}

#[cfg(debug_assertions)]
#[get("/live_reload.js")]
async fn live_reload_js() -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/javascript")
        .body(LIVE_RELOAD_JS)
}

// #[get("/icons/{_:.*}")]
// async fn icons(path: web::Path<String>) -> impl Responder {
//     handle_embedded_file::<Icons>(&path)
// }

#[get("/fonts/{_:.*}")]
async fn fonts(path: web::Path<String>) -> impl Responder {
    handle_embedded_file::<OpenSans>(&path)
}

#[get("/files/{_:.*}")]
async fn geist_font(path: web::Path<String>) -> impl Responder {
    handle_embedded_file::<Geist>(&path)
}

fn handle_embedded_file<T: RustEmbed>(path: &str) -> HttpResponse {
    match T::get(path) {
        Some(content) => HttpResponse::Ok()
            .content_type(from_path(path).first_or_octet_stream().as_ref())
            .body(content.data.into_owned()),
        None => HttpResponse::NotFound().body("404 Not Found"),
    }
}
