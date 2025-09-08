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
    use crate::web::tests::common::*;
    use ::rocket::http::{ContentType, Header, Status};
    use ::rocket::local::blocking::Client;
    use rstest::rstest;
    use tempfile::TempDir;

    mod get_about {
        use super::*;

        #[rstest]
        fn about_translation(#[from(client)] (_tmpdir, client): (TempDir, Client)) {
            // Check that we see the landing page.
            let response = client
                .get("/about")
                .header(Header::new("Accept-Language", "de"))
                .dispatch();
            assert_eq!(response.status(), Status::Ok);
            assert_eq!(response.content_type(), Some(ContentType::HTML));
            // TODO check translation
            assert!(response.into_string().unwrap().contains("Hagrid"));
        }

        #[rstest]
        #[case::privacy_policy_is_visible(
            "/about",
            Status::Ok,
            ContentType::HTML,
            "distribution and discovery"
        )]
        fn basics(
            #[from(client)] (_tmpdir, client): (TempDir, Client),
            #[case] uri: &str,
            #[case] status: Status,
            #[case] content_type: ContentType,
            #[case] page_text: &'static str,
        ) {
            let response = client.get(uri).dispatch();

            assert_eq!(response.status(), status);
            assert_eq!(response.content_type(), Some(content_type));
            assert!(response.into_string().unwrap().contains(page_text));
        }
    }

    mod get_about_privacy {
        use super::*;

        #[rstest]
        #[case::privacy_policy_is_visible(
            "/about/privacy",
            Status::Ok,
            ContentType::HTML,
            "Public Key Data"
        )]
        fn basics(
            #[from(client)] (_tmpdir, client): (TempDir, Client),
            #[case] uri: &str,
            #[case] status: Status,
            #[case] content_type: ContentType,
            #[case] page_text: &'static str,
        ) {
            let response = client.get(uri).dispatch();

            assert_eq!(response.status(), status);
            assert_eq!(response.content_type(), Some(content_type));
            assert!(response.into_string().unwrap().contains(page_text));
        }
    }

    mod get_about_api {
        use super::*;

        #[rstest]
        #[case::api_docs_are_visible(
            "/about/api",
            Status::Ok,
            ContentType::HTML,
            "/vks/v1/by-keyid"
        )]
        fn basics(
            #[from(client)] (_tmpdir, client): (TempDir, Client),
            #[case] uri: &str,
            #[case] status: Status,
            #[case] content_type: ContentType,
            #[case] page_text: &'static str,
        ) {
            let response = client.get(uri).dispatch();

            assert_eq!(response.status(), status);
            assert_eq!(response.content_type(), Some(content_type));
            assert!(response.into_string().unwrap().contains(page_text));
        }
    }
}
