use std::{env, option_env};

pub fn get_commit_sha() -> String {
    option_env!("COMMIT_SHA_SHORT")
        .unwrap_or_else(|| env!("VERGEN_SHA_SHORT"))
        .to_string()
}
