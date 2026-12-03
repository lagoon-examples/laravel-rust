use laravel::config::app::App;
use laravel::config::{self, Env};

#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);

    if env.get::<String>("APP_URL").is_none()
        && let Some(route) = env.get::<String>("LAGOON_ROUTE")
    {
        app.url = route.trim_end_matches('/').to_owned();
    }

    app
}
