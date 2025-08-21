use crate::web::HagridState;
use rocket::fs::NamedFile;
use rocket_codegen::get;
use std::path::PathBuf;

#[get("/assets/<file..>")]
pub async fn files(file: PathBuf, state: &rocket::State<HagridState>) -> Option<NamedFile> {
    NamedFile::open(state.assets_dir.join(file)).await.ok()
}
