use std::{
    future::{Ready, ready},
    ops::Deref,
};

use actix_web::{FromRequest, HttpMessage, HttpRequest, dev::Payload};
use api::user::{Role, User as ApiUser};
use domain::user::models::user::User;
use log::info;

use crate::inbound::http::user::RequestUser;

pub trait HasRole {
    const ROLE: Role;
}

pub struct Admin;
impl HasRole for Admin {
    const ROLE: Role = Role::Admin;
}

pub struct New;
impl HasRole for New {
    const ROLE: Role = Role::New;
}

pub struct Require<R: HasRole>(pub User, std::marker::PhantomData<R>);

impl<R: HasRole> FromRequest for Require<R> {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        info!("Checking if user has required role {:?}", R::ROLE);
        let extensions = req.extensions();
        let Some(user) = extensions.get::<RequestUser>() else {
            info!("User not found in request extensions, returning unauthorized");
            return ready(Err(actix_web::error::ErrorUnauthorized(
                "authentication required",
            )));
        };

        if ApiUser::from(&user.0).roles().contains(&R::ROLE) {
            ready(Ok(Require(user.deref().clone(), std::marker::PhantomData)))
        } else {
            info!(
                "User does not have required role {:?}, returning forbidden",
                R::ROLE
            );
            ready(Err(actix_web::error::ErrorForbidden(
                "insufficient permissions",
            )))
        }
    }
}
