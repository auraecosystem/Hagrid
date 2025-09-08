use crate::web::{MyResponse, RequestOrigin};
use rocket_codegen::get;
use rocket_i18n::I18n;

#[get("/")]
pub fn root(origin: RequestOrigin, i18n: I18n) -> MyResponse {
    MyResponse::ok_bare("index", i18n, origin)
}

#[cfg(test)]
mod tests {
    use crate::web::tests::common::*;
    use ::rocket::http::{ContentType, Status};
    use ::rocket::local::blocking::Client;
    use rstest::rstest;
    use tempfile::TempDir;

    mod get_root {
        use super::*;

        #[rstest]
        #[case::landing_page_is_visible("/", Status::Ok, ContentType::HTML, "Hagrid")]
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
