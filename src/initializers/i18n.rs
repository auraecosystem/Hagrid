use crate::app::config::Configuration;
use crate::i18n;
use gettext_macros::compile_i18n;
use rocket::Build;
use rocket::Rocket;

compile_i18n!();

pub fn init(
    _config: &Configuration,
) -> super::InfallibleResult<Vec<(&'static str, gettext::Catalog)>> {
    Ok(Some(i18n::get_i18n()))
}

pub fn register(
    rocket: Rocket<Build>,
    _config: &Configuration,
    state: Vec<(&'static str, gettext::Catalog)>,
) -> Rocket<Build> {
    rocket.manage(state)
}
