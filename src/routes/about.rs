use crate::web::{MyResponse, RequestOrigin};
use rocket_codegen::get;
use rocket_i18n::I18n;

#[get("/about")]
pub fn about(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/about", i18n, origin)
}

#[get("/about/news")]
pub fn news(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/news", i18n, origin)
}

#[get("/about/faq")]
pub fn faq(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/faq", i18n, origin)
}

#[get("/about/usage")]
pub fn usage(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/usage", i18n, origin)
}

#[get("/about/privacy")]
pub fn privacy(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/privacy", i18n, origin)
}

#[get("/about/api")]
pub fn apidoc(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/api", i18n, origin)
}

#[get("/about/stats")]
pub fn stats(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("about/stats", i18n, origin)
}

#[cfg(test)]
mod tests {
    use crate::routes::tests::assert;
    use crate::web::tests::common::*;
    use ::rocket::http::{ContentType, Header, Status};
    use ::rocket::local::blocking::Client;
    use rstest::rstest;
    use tempfile::TempDir;

    mod get_about {
        use super::*;

        const URI: &str = "/about";

        #[rstest]
        fn landing_page_is_visible_with_translations(
            #[from(client)] (_tmpdir, client): (TempDir, Client),
        ) {
            assert::response(
                client
                    .get(URI)
                    .header(Header::new("Accept-Language", "de"))
                    .dispatch(),
                Status::Ok,
                ContentType::HTML,
                "Hagrid",
            );
            // TODO check translation
        }

        #[rstest]
        fn privacy_policy_is_visible(#[from(client)] (_tmpdir, client): (TempDir, Client)) {
            assert::response(
                client.get(URI).dispatch(),
                Status::Ok,
                ContentType::HTML,
                "distribution and discovery",
            );
        }
    }

    mod get_about_privacy {
        use super::*;

        const URI: &str = "/about/privacy";

        #[rstest]
        fn privacy_policy_is_visible(#[from(client)] (_tmpdir, client): (TempDir, Client)) {
            assert::response(
                client.get(URI).dispatch(),
                Status::Ok,
                ContentType::HTML,
                "Public Key Data",
            );
        }
    }

    mod get_about_api {
        use super::*;

        const URI: &str = "/about/api";

        #[rstest]
        fn api_docs_are_visible(#[from(client)] (_tmpdir, client): (TempDir, Client)) {
            assert::response(
                client.get(URI).dispatch(),
                Status::Ok,
                ContentType::HTML,
                "/vks/v1/by-keyid",
            );
        }
    }
}
