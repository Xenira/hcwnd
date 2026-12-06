use actix_web::web::{self, ServiceConfig};

pub mod reload;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(web::scope(api::routes::_dev::reload::SEG).configure(reload::configure));
}
