mod api;
mod repository;
mod model;

use api::task::{
    get_task,
    submit_task,
    start_task,
    complete_task,
    pause_task,
    fail_task,
};

use repository::ddb::DDBRepository;
use actix_web::{ HttpServer, App, web::Data, middleware::Logger };

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    unsafe {
        std::env::set_var("RUST_LOG", "debug");
        std::env::set_var("RUST_BACKTRACE", "1");
    }
    env_logger::init();


    let ddb_repo = DDBRepository::init(String::from("task")).await;
    let ddb_data = Data::new(ddb_repo);

    HttpServer::new(move || {
        App::new()
        .wrap(Logger::default())
        .app_data(ddb_data.clone())
        .service(get_task)
        .service(submit_task)
        .service(start_task)
        .service(complete_task)
        .service(pause_task)
        .service(fail_task)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}