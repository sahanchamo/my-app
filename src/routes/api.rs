use crate::app::http::controllers::auth_controller;
use syntara_core::router::SyntaraRouter;

pub fn register(router: SyntaraRouter) -> SyntaraRouter {
    router
        .post("/auth/register", auth_controller::register)
        .post("/auth/login", auth_controller::login)
        .get("/auth/me", auth_controller::me)
        // API routes (stateless, token auth)
        // .get("/users", crate::app::http::controllers::user_controller::index)
        // .post("/users", crate::app::http::controllers::user_controller::store)
        // .get("/users/:id", crate::app::http::controllers::user_controller::show)
        // .put("/users/:id", crate::app::http::controllers::user_controller::update)
        // .delete("/users/:id", crate::app::http::controllers::user_controller::destroy)
}
