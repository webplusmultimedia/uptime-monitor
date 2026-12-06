use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Mailpit {
    #[env("MAILPIT_URL", default = "http://127.0.0.1:8026")]
    pub url: String,
}

#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Registration {
    /// Set to false once your own account exists, so strangers can't sign up.
    #[env("REGISTRATION_OPEN", default = true)]
    pub open: bool,
}
