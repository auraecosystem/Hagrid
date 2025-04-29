use rocket_prometheus::prometheus;
use std::sync::LazyLock;

use crate::anonymize_utils;

use hagrid_database::types::Email;

static KEY_UPLOAD: LazyLock<LabelCounter> =
    LazyLock::new(|| LabelCounter::new("hagrid_key_upload", "Uploaded keys", &["result"]));

static MAIL_SENT: LazyLock<LabelCounter> = LazyLock::new(|| {
    LabelCounter::new(
        "hagrid_mail_sent",
        "Sent verification mails",
        &["type", "domain"],
    )
});

static KEY_ADDRESS_PUBLISHED: LazyLock<LabelCounter> = LazyLock::new(|| {
    LabelCounter::new(
        "hagrid_key_address_published",
        "Verified email addresses",
        &["domain"],
    )
});

static KEY_ADDRESS_UNPUBLISHED: LazyLock<LabelCounter> = LazyLock::new(|| {
    LabelCounter::new(
        "hagrid_key_address_unpublished",
        "Unpublished email addresses",
        &["domain"],
    )
});

pub fn register_counters(registry: &prometheus::Registry) {
    KEY_UPLOAD.register(registry);

    MAIL_SENT.register(registry);

    KEY_ADDRESS_PUBLISHED.register(registry);
    KEY_ADDRESS_UNPUBLISHED.register(registry);
}

pub fn inc_key_upload(upload_result: &str) {
    KEY_UPLOAD.inc(&[upload_result]);
}

pub fn inc_mail_sent(mail_type: &str, email: &Email) {
    let anonymized_adddress = anonymize_utils::anonymize_address_fallback(email);
    MAIL_SENT.inc(&[mail_type, &anonymized_adddress]);
}

pub fn inc_address_published(email: &Email) {
    let anonymized_adddress = anonymize_utils::anonymize_address_fallback(email);
    KEY_ADDRESS_PUBLISHED.inc(&[&anonymized_adddress]);
}

pub fn inc_address_unpublished(email: &Email) {
    let anonymized_adddress = anonymize_utils::anonymize_address_fallback(email);
    KEY_ADDRESS_UNPUBLISHED.inc(&[&anonymized_adddress]);
}

struct LabelCounter {
    prometheus_counter: prometheus::IntCounterVec,
}

impl LabelCounter {
    fn new(name: &str, help: &str, labels: &[&str]) -> Self {
        let opts = prometheus::Opts::new(name, help);
        let prometheus_counter = prometheus::IntCounterVec::new(opts, labels).unwrap();
        Self { prometheus_counter }
    }

    fn register(&self, registry: &prometheus::Registry) {
        registry
            .register(Box::new(self.prometheus_counter.clone()))
            .unwrap();
    }

    fn inc(&self, values: &[&str]) {
        self.prometheus_counter.with_label_values(values).inc();
    }
}
