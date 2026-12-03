use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Lagoon {
    #[env("LAGOON_ROUTES", separator = ",")]
    pub routes: Vec<String>,
}
