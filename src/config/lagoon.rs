use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Lagoon {
    #[env("LAGOON_PROJECT")]
    pub project: Option<String>,
    #[env("LAGOON_ENVIRONMENT")]
    pub environment: Option<String>,
    #[env("LAGOON_ROUTES", separator = ",")]
    pub routes: Vec<String>,
}
