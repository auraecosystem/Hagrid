#![recursion_limit = "1024"]

use gettext_macros::init_i18n;

mod anonymize_utils;
pub mod app;
mod counters;
mod dump;
mod gettext_strings;
mod i18n;
mod i18n_helpers;
mod initializers;
mod mail;
mod rate_limiter;
mod routes;
mod sealed_state;
mod template_helpers;
mod tokens;
mod web;

#[cfg(debug_assertions)]
init_i18n!("hagrid", en, de, ja);

#[cfg(not(debug_assertions))]
init_i18n!(
    "hagrid", en, de, fr, it, ja, nb, pl, tr, zh_Hans, ko, nl, ru, ar, sv, es, ro
);
