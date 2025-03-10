use std::fmt;

use std::collections::HashMap;
use std::time::SystemTime;

use rocket_i18n::I18n;
use url::percent_encoding::{DEFAULT_ENCODE_SET, utf8_percent_encode};

use hagrid_database::{
    Database, Query, Sqlite,
    types::{Email, Fingerprint, KeyID},
};

use crate::i18n_helpers::describe_query_error;
use crate::rate_limiter::RateLimiter;

use crate::mail;
use crate::web::vks::response::EmailStatus;
use crate::web::{MyResponse, RequestOrigin};

#[derive(Debug)]
pub enum Hkp {
    Fingerprint { fpr: Fingerprint },
    KeyID { keyid: KeyID },
    ShortKeyID { query: String },
    Email { email: Email },
}

impl fmt::Display for Hkp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Hkp::Fingerprint { fpr, .. } => write!(f, "{}", fpr),
            Hkp::KeyID { keyid, .. } => write!(f, "{}", keyid),
            Hkp::Email { email, .. } => write!(f, "{}", email),
            Hkp::ShortKeyID { query, .. } => write!(f, "{}", query),
        }
    }
}

impl std::str::FromStr for Hkp {
    type Err = anyhow::Error;
    fn from_str(search: &str) -> Result<Self, Self::Err> {
        let maybe_fpr = Fingerprint::from_str(search);
        let maybe_keyid = KeyID::from_str(search);

        let looks_like_short_key_id = !search.contains('@')
            && (search.starts_with("0x") && search.len() < 16 || search.len() == 8);
        let hkp = if looks_like_short_key_id {
            Hkp::ShortKeyID {
                query: search.to_string(),
            }
        } else if let Ok(fpr) = maybe_fpr {
            Hkp::Fingerprint { fpr }
        } else if let Ok(keyid) = maybe_keyid {
            Hkp::KeyID { keyid }
        } else {
            match Email::from_str(search) {
                Ok(email) => Hkp::Email { email },
                Err(_) => return Err(anyhow::anyhow!("Invalid search query!")),
            }
        };
        Ok(hkp)
    }
}

pub fn pks_add_ok(
    origin: &RequestOrigin,
    mail_service: &mail::Service,
    rate_limiter: &RateLimiter,
    token: String,
    status: HashMap<String, EmailStatus>,
    is_new_key: bool,
    key_fpr: String,
    primary_uid: Option<Email>,
) -> String {
    if primary_uid.is_none() {
        return format!(
            "Upload successful. Please note that identity information will only be published after verification. See {baseuri}/about/usage#gnupg-upload",
            baseuri = origin.get_base_uri()
        );
    }
    let primary_uid = primary_uid.unwrap();

    if is_new_key {
        if send_welcome_mail(origin, mail_service, key_fpr, &primary_uid, token) {
            rate_limiter.action_perform(format!("hkp-sent-{}", &primary_uid));
            return "Upload successful. This is a new key, a welcome email has been sent."
                .to_string();
        }
        return format!(
            "Upload successful. Please note that identity information will only be published after verification. See {baseuri}/about/usage#gnupg-upload",
            baseuri = origin.get_base_uri()
        );
    }

    let has_unverified = status.iter().any(|(_, v)| *v == EmailStatus::Unpublished);
    if !has_unverified {
        return "Upload successful.".to_string();
    }

    format!(
        "Upload successful. Please note that identity information will only be published after verification. See {baseuri}/about/usage#gnupg-upload",
        baseuri = origin.get_base_uri()
    )
}

fn send_welcome_mail(
    origin: &RequestOrigin,
    mail_service: &mail::Service,
    fpr: String,
    primary_uid: &Email,
    token: String,
) -> bool {
    mail_service
        .send_welcome(origin.get_base_uri(), fpr, primary_uid, &token)
        .is_ok()
}

pub fn key_to_hkp_index(db: &rocket::State<Sqlite>, i18n: I18n, query: Query) -> MyResponse {
    use sequoia_openpgp::policy::StandardPolicy;
    use sequoia_openpgp::types::RevocationStatus;

    let tpk = match db.lookup(&query) {
        Ok(Some(tpk)) => tpk,
        Ok(None) => return MyResponse::not_found_plain(describe_query_error(&i18n, &query)),
        Err(err) => {
            return MyResponse::ise(err);
        }
    };
    let mut out = String::default();
    let p = tpk.primary_key().key();

    let policy = &StandardPolicy::new();

    let ctime = format!(
        "{}",
        p.creation_time()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    );
    let is_rev = if tpk.revocation_status(policy, None) != RevocationStatus::NotAsFarAsWeKnow {
        "r"
    } else {
        ""
    };
    let algo: u8 = p.pk_algo().into();

    out.push_str("info:1:1\r\n");
    out.push_str(&format!(
        "pub:{}:{}:{}:{}:{}:{}{}\r\n",
        p.fingerprint().to_string().replace(" ", ""),
        algo,
        p.mpis().bits().unwrap_or(0),
        ctime,
        "",
        "",
        is_rev
    ));

    for uid in tpk.userids() {
        let uidstr = uid.userid().to_string();
        let u = utf8_percent_encode(&uidstr, DEFAULT_ENCODE_SET).to_string();
        let ctime = uid
            .binding_signature(policy, None)
            .ok()
            .and_then(|x| x.signature_creation_time())
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|x| format!("{}", x.as_secs()))
            .unwrap_or_default();
        let is_rev = if uid.revocation_status(policy, None) != RevocationStatus::NotAsFarAsWeKnow {
            "r"
        } else {
            ""
        };

        out.push_str(&format!("uid:{}:{}:{}:{}{}\r\n", u, ctime, "", "", is_rev));
    }

    MyResponse::plain(out)
}

#[cfg(test)]
mod tests {
    use ::rocket::local::blocking::Client;
    use rstest::rstest;

    use ::rocket::http::ContentType;
    use ::rocket::http::Status;

    use crate::mail::pop_mail;
    use crate::routes::tests::common::*;
    use crate::web::tests::common;
    use sequoia_openpgp::Cert;
    use sequoia_openpgp::serialize::Serialize;
    use tempfile::TempDir;

    #[rstest]
    fn hkp(
        base_uri: &str,
        #[from(cert)] (cert_name, tpk): (&str, Cert),
        #[from(client)] (tmpdir, client): (TempDir, Client),
    ) {
        let filemail_into = tmpdir.path().join("filemail");

        // eprintln!("LEAKING: {:?}", tmpdir);
        // ::std::mem::forget(tmpdir);

        // Prepare to /pks/add
        let mut armored = Vec::new();
        {
            use sequoia_openpgp::armor::{Kind, Writer};
            let mut w = Writer::new(&mut armored, Kind::PublicKey).unwrap();
            tpk.serialize(&mut w).unwrap();
            w.finalize().unwrap();
        }
        let mut post_data = String::from("keytext=");
        for enc in url::form_urlencoded::byte_serialize(&armored) {
            post_data.push_str(enc);
        }

        // Add!
        let response = client
            .post("/pks/add")
            .body(post_data.as_bytes())
            .header(ContentType::Form)
            .dispatch();
        assert_eq!(response.status(), Status::Ok);
        let body = response.into_string().unwrap();
        eprintln!("response: {}", body);

        // Check that we get a welcome mail
        let welcome_mail = pop_mail(filemail_into.as_path()).unwrap();
        assert!(welcome_mail.is_some());

        // Add!
        let response = client
            .post("/pks/add")
            .body(post_data.as_bytes())
            .header(ContentType::Form)
            .dispatch();
        assert_eq!(response.status(), Status::Ok);
        let body = response.into_string().unwrap();
        eprintln!("response: {}", body);

        // No second email right after the welcome one!
        let upload_mail = pop_mail(filemail_into.as_path()).unwrap();
        assert!(upload_mail.is_none());

        // We should not be able to look it up by email address.
        common::assert::check_null_responses_by_email(&client, cert_name);

        // And check that we can get it back via the machine readable
        // interface.
        common::assert::check_mr_responses_by_fingerprint(&client, &tpk, 0);

        // And check that we can see the human-readable result page.
        common::assert::check_hr_responses_by_fingerprint(&client, &tpk, 0, base_uri);

        // Upload the same key again, make sure the welcome mail is not sent again
        let response = client
            .post("/pks/add")
            .body(post_data.as_bytes())
            .header(ContentType::Form)
            .dispatch();
        assert_eq!(response.status(), Status::Ok);

        let welcome_mail = pop_mail(filemail_into.as_path()).unwrap();
        assert!(welcome_mail.is_none());

        assert::consistency(client.rocket());
    }

    #[rstest]
    fn hkp_add_two(
        base_uri: &str,
        #[from(cert)] (_, tpk_0): (&str, Cert),
        #[with(alt_cert_name())]
        #[from(cert)]
        (_, tpk_1): (&str, Cert),
        #[from(client)] (tmpdir, client): (TempDir, Client),
    ) {
        let filemail_into = tmpdir.path().join("filemail");

        // Prepare to /pks/add
        let mut armored_first = Vec::new();
        let mut armored_both = Vec::new();
        {
            use sequoia_openpgp::armor::{Kind, Writer};
            let mut w = Writer::new(&mut armored_both, Kind::PublicKey).unwrap();
            tpk_0.serialize(&mut w).unwrap();
            tpk_1.serialize(&mut w).unwrap();
            w.finalize().unwrap();
        }
        {
            use sequoia_openpgp::armor::{Kind, Writer};
            let mut w = Writer::new(&mut armored_first, Kind::PublicKey).unwrap();
            tpk_0.serialize(&mut w).unwrap();
            w.finalize().unwrap();
        }
        let mut post_data_first = String::from("keytext=");
        for enc in url::form_urlencoded::byte_serialize(&armored_first) {
            post_data_first.push_str(enc);
        }
        let mut post_data_both = String::from("keytext=");
        for enc in url::form_urlencoded::byte_serialize(&armored_both) {
            post_data_both.push_str(enc);
        }

        // Add!
        let response = client
            .post("/pks/add")
            .body(post_data_both.as_bytes())
            .header(ContentType::Form)
            .dispatch();
        assert_eq!(response.status(), Status::Ok);

        // Check that there is no welcome mail (since we uploaded two)
        let welcome_mail = pop_mail(filemail_into.as_path()).unwrap();
        assert!(welcome_mail.is_none());

        // Add the first again
        let response = client
            .post("/pks/add")
            .body(post_data_first.as_bytes())
            .header(ContentType::Form)
            .dispatch();
        assert_eq!(response.status(), Status::Ok);

        let upload_mail_1 = pop_mail(filemail_into.as_path()).unwrap();
        assert!(upload_mail_1.is_none());

        common::assert::check_mr_responses_by_fingerprint(&client, &tpk_0, 0);
        common::assert::check_mr_responses_by_fingerprint(&client, &tpk_1, 0);
        common::assert::check_hr_responses_by_fingerprint(&client, &tpk_0, 0, base_uri);
        common::assert::check_hr_responses_by_fingerprint(&client, &tpk_1, 0, base_uri);

        assert::consistency(client.rocket());
    }
}
