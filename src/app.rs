use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            if let Ok(routes) = std::env::var("LAGOON_ROUTES") {
                // Only the Lagoon router reaches the pods.
                middleware.trust_proxies(["*"]);
                middleware.trust_hosts(lagoon_hosts(&routes));
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

fn lagoon_hosts(routes: &str) -> Vec<String> {
    routes
        .split(',')
        .map(str::trim)
        .filter_map(|route| {
            let authority = route.split_once("://").map_or(route, |(_, rest)| rest);
            let host = authority.split(['/', ':']).next().unwrap_or_default();
            (!host.is_empty()).then(|| host.to_owned())
        })
        .collect()
}

pub fn create() -> Application {
    configure().create()
}
