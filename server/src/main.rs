use axum::{
    extract::ws::{WebSocket,WebSocketUpgrade,Message},
    routing::any,
    response::{IntoResponse, Response},
    Router
};
use rand::RngExt;
use std::{sync::Mutex, time::Duration};
use tokio::net::TcpListener;
use tokio::{time::interval};
use utils::*;
use std::time::Instant;
use std::collections::HashMap;
use futures_util::{sink::SinkExt, stream::{StreamExt, SplitSink, SplitStream}};
use serde::{Serialize, Deserialize};

const PROCESS_TICKS_DELAY : i32 = 5;
const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
const PROJ_RATIO : f32 = 0.5;
const PROJ_AREA_FACTOR : f32 = 2.0;
const START_SIZE : f32 = 10.0;
const BUFF_SIZE : usize = 1024;

static LAST_VALID_TICK : Mutex<i32> = Mutex::new(0);
static ROOMS : Mutex<Option<HashMap<i32, Room>>> = Mutex::new(None);
static PARAM_FUNCS : Mutex<Option<ParamFunc>> = Mutex::new(None);


#[derive(Clone, Serialize)]
pub struct Input {
    movement_dir : MovementDirections,
    projectile_dir : ProjectileDirections
}
#[derive(Clone, Serialize)]
pub enum ProjectileDirections {
    Backwards,
    Forwards
}

#[derive(Clone, Serialize)]
pub enum MovementDirections {
    Left,
    Right,
    Down,
    Up
}

#[derive(Clone, Serialize)]
pub struct Player {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub t : f32,
    pub id : i32,
    pub func : Function
}

impl PlayerLike for Player {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32) {
        let guard = PARAM_FUNCS.lock().unwrap();
        let (offset_x_perc, offset_y_perc) = guard.as_ref().unwrap().give_percent_offset(self.func.clone() as usize, self.t);
        (self.center_x, self.center_y, self.size, PROJ_AREA_FACTOR * self.size * offset_x_perc, PROJ_AREA_FACTOR * self.size * offset_y_perc, PROJ_RATIO * self.size)
    }
}


#[derive(Serialize)]
pub struct StateAnonymised {
    player : Player,
    opponents : Vec<Opponent>
}


#[derive(Clone)]
pub struct State {
    pub players : HashMap<i32,Player>
}

#[derive(Clone)]
pub struct Room {
    pub id : i32,
    pub start_time : Instant,
    pub state_buffer : [State;1024],
    pub inp_buffer : [Input;1024]
}

#[tokio::main]
async fn main() {
    init_param();
    {
        let mut guard = ROOMS.lock().unwrap();
        *guard = Some(HashMap::new());
        (*guard).as_mut().unwrap().insert(67, Room{
            id:67,
            start_time:Instant::now(),
            state_buffer:core::array::from_fn(|_i| State{players:HashMap::new()}),
            inp_buffer:core::array::from_fn(|_i| Input{movement_dir:MovementDirections::Down, projectile_dir:ProjectileDirections::Forwards})});
    }
    let app : Router = Router::new().route("/", any(handler));
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handler(ws : WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}


fn anonymise_data(player_id : i32, state : &State) -> StateAnonymised {
    let mut player = Player { center_x: -1.0, center_y: -1.0, size: -1.0, t: -1.0, id: -1, func: Function::Cos };
    let mut opponents: Vec<Opponent> = vec![];
    for (key, person) in state.players.iter() {
        if *key == player_id {
            player = person.clone();
        } else {
            let (center_x, center_y, size, proj_off_x, proj_off_y, _) = person.get_position();
            opponents.push(Opponent { center_x, center_y, size, proj_off_x, proj_off_y, id: *key });
        }
        println!("Player with id {}", *key);
    }
    assert!(player.id != -1);
    StateAnonymised{
        player    : player,
        opponents : opponents
    }
}

async fn send(mut sender : SplitSink<WebSocket, Message>) {
    let room_id = 67;
    let mut player_id; 
    {
        let mut rng = rand::rng();
        player_id = rng.random_range(0..i32::MAX);
        let mut room_guard = ROOMS.lock().unwrap();
        let tick_guard = LAST_VALID_TICK.lock().unwrap();
        while room_guard.as_ref().unwrap()[&room_id].state_buffer[(*tick_guard) as usize].players.contains_key(&player_id) {        
            player_id = rng.random_range(0..i32::MAX);
        }
        room_guard.as_mut().unwrap().get_mut(&room_id).unwrap().state_buffer[0].players.insert(player_id, Player{center_x:0.0, center_y:0.0, size:10.0, t:0.0, id:player_id, func:Function::Cos});
    }
    let now: Instant = Instant::now();
    let mut interval = interval(Duration::from_secs_f32(1.0 / TICKRATE));
    loop {
        interval.tick().await;
        let room;
        {
            let guard= ROOMS.lock().unwrap();
            room = guard.as_ref().unwrap()[&room_id].clone();
        }
        let curr_tick = room.start_time.elapsed().as_millis() * TICKRATE as u128 / 1000;
        let anon : StateAnonymised = anonymise_data(player_id, &room.state_buffer[0]);
        sender.send(Message::text(serde_json::to_string(&anon).unwrap())).await.unwrap();
        // println!("HELLO time elapsed : {}, curr_tick = {}", now.elapsed().as_millis(), curr_tick);
    }
}

async fn receive(mut receiver : SplitStream<WebSocket>) {
    while let Some(msg  ) = receiver.next().await {
        println!("Received : {:?}", msg);
    }    
    println!("Closed connection");
}

async fn handle_socket(socket : WebSocket) {
    let (sender, receiver) = socket.split();
    tokio::spawn(send(sender));
    tokio::spawn(receive(receiver));
}




pub fn init_param() {
    let mut guard = PARAM_FUNCS.lock().unwrap();
    *guard = Some(ParamFunc{scale_x:[0.5;NUMBER_FUNCTIONS], scale_y:[0.5;NUMBER_FUNCTIONS]});
    guard.as_mut().unwrap().init();
}
