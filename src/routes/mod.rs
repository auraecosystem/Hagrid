mod about;
mod api;
mod assets;
mod atom;
mod debug;
mod errors;
mod index;
pub mod maintenance;
pub mod manage;
mod pks;
pub mod vks;
mod wkd;

use rocket::{Route, routes};

pub fn routes() -> Vec<Route> {
    routes![
        // infra
        index::root,
        about::about,
        about::news,
        atom::news_atom,
        about::privacy,
        about::apidoc,
        about::faq,
        about::usage,
        assets::files,
        about::stats,
        errors::errors,
        // VKSv1
        api::rest::vks::vks_v1_by_email,
        api::rest::vks::vks_v1_by_fingerprint,
        api::rest::vks::vks_v1_by_keyid,
        api::rest::vks::upload_json,
        api::rest::vks::upload_fallback,
        api::rest::vks::request_verify_json,
        api::rest::vks::request_verify_fallback,
        // User interaction.
        vks::search,
        vks::upload,
        vks::upload_post_form,
        vks::upload_post_form_data,
        vks::request_verify_form,
        vks::request_verify_form_data,
        vks::verify_confirm,
        vks::verify_confirm_form,
        vks::quick_upload,
        vks::quick_upload_proceed,
        // Debug
        debug::debug_info,
        // HKP
        pks::pks_lookup,
        pks::pks_add_form,
        pks::pks_add_form_data,
        pks::pks_internal_index,
        // WKD
        wkd::wkd_policy,
        wkd::wkd_query,
        // Manage
        manage::vks_manage,
        manage::vks_manage_key,
        manage::vks_manage_post,
        manage::vks_manage_unpublish,
        // Maintenance error page
        maintenance::maintenance_error_web,
        maintenance::maintenance_error_json,
        maintenance::maintenance_error_plain,
    ]
}
