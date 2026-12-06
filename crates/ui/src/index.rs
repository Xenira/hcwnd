use std::fmt::Display;

use api::{UiState, user::User};
use maud::{DOCTYPE, Markup, Render, html};

use crate::{
    component::{Icons, menu_item},
    event,
    primitive::nav::{Nav, NavEntry, NavEntryAlignment, NavEntryDropdown, NavEntrySimple},
    user::{self},
    view,
};

pub fn full_page(state: &UiState, title: impl Display, content: Markup) -> Markup {
    let hx_config = r#"{"disableInheritance": true}"#;

    html! {
        (DOCTYPE)
        html lang=(state.locale){
            head {
                title { (format_title(&state.locale, title)) }
                meta content="text/html;charset=utf-8" http-equiv="Content-Type";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                meta charset="UTF-8";
                meta name="htmx-config" content=(hx_config);
                (styles())
                (scripts())
            }
            body {
                (nav_bar(&state))
                main.container #main {
                    (content)
                }
            }
        }
    }
}

fn format_title(locale: &str, title: impl Display) -> String {
    let name = t!("app.name", locale = locale);
    let slogan = t!("app.slogan", locale = locale);
    format!("{title} | {name} - {slogan}")
}

fn nav_bar(state: &UiState) -> Markup {
    let mut entries = Vec::new();

    entries.push(
        NavEntrySimple::builder()
            .label(t!("app.name", locale = &state.locale))
            .href("/")
            .build()
            .into(),
    );
    entries.push(
        NavEntrySimple::builder()
            .label(t!("app.menu.artists", locale = &state.locale))
            .href(api::routes::artist::url())
            .build()
            .into(),
    );
    entries.push(
        NavEntrySimple::builder()
            .label(t!("app.menu.create_event", locale = &state.locale))
            .href(api::routes::festival::new::main::url())
            .alignment(NavEntryAlignment::Right)
            .icon(Icons::Create)
            .build()
            .into(),
    );

    if let Some(user) = &state.user {
        entries.push(
            NavEntryDropdown::builder()
                .label(&user.name)
                .entries(vec![
                    NavEntrySimple::builder()
                        .label(t!("app.menu.user.profile", locale = &state.locale))
                        .href(api::routes::user::profile::url(user.id))
                        .build()
                        .into(),
                    NavEntrySimple::builder()
                        .label(t!("app.menu.user.logout", locale = &state.locale))
                        .href(api::routes::logout::url())
                        .build()
                        .into(),
                ])
                .alignment(NavEntryAlignment::Right)
                .build()
                .into(),
        );
    } else {
        entries.push(
            NavEntrySimple::builder()
                .label(t!("app.menu.user.login", locale = &state.locale))
                .href(api::routes::login::url())
                .alignment(NavEntryAlignment::Right)
                .build()
                .into(),
        );
        entries.push(
            NavEntrySimple::builder()
                .label(t!("app.menu.user.sign_up", locale = &state.locale))
                .href(api::routes::sign_up::url())
                .alignment(NavEntryAlignment::Right)
                .build()
                .into(),
        );
    }

    Nav::builder().entries(entries).build().render()
}

fn scripts() -> Markup {
    let live_reload_script = if cfg!(debug_assertions) {
        html! {
            script src=(api::routes::assets::file::url("live_reload.js")) {}
        }
    } else {
        html! {}
    };
    html! {
        script src=(api::routes::assets::file::url("htmx.min.js")) {}
        (live_reload_script)
    }
}

fn styles() -> Markup {
    html! {
        link rel="stylesheet" href=(api::routes::assets::file::url("style.css"));
    }
}
