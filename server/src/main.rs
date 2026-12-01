use axum::{
    extract::ws::{WebSocket,WebSocketUpgrade},
    routing::any,
    response::{IntoResponse, Response},
    Router
};
use std::sync::Mutex;
use tokio::net::TcpListener;
use utils::*;

const PROCESS_DELAY : i32 = 5;
const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
const PROJ_RATIO : f32 = 0.5;
const PROJ_AREA_FACTOR : f32 = 2.0;
const START_SIZE : f32 = 10.0;
const BUFF_SIZE : usize = 1024;

static LAST_SENT_TICK : Mutex<i32> = Mutex::new(0);
static COS : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:cos_par});
static SIN : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:sin_par});



#[tokio::main]
async fn main() {
    let app : Router = Router::new().route("/", any(handler));
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handler(ws : WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket : WebSocket) {
    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(msg) => {
                println!("{:?}", msg);
            },
            Err(msg) => {
                panic!("ERR");
            }
        }
    }
}