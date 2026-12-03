use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::lagoon::Lagoon;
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
        .with_middleware(|middleware, config| {
            let lagoon = config.section::<Lagoon>();
            if !lagoon.routes.is_empty() {
                // The Lagoon router terminates TLS, so its X-Forwarded-Proto makes URLs use https...
                middleware.trust_proxies(["*"]);
                middleware.trust_hosts(lagoon.routes.iter().map(|route| host_of(route)));
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

fn host_of(route: &str) -> String {
    let route = route.trim();
    let authority = route.split_once("://").map_or(route, |(_, rest)| rest);
    authority.split(['/', ':']).next().unwrap_or_default().to_owned()
}

pub fn create() -> Application {
    configure().create()
}
