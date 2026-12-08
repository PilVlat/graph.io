use axum::{
    Router, extract::ws::{Message::{self, Close}, WebSocket, WebSocketUpgrade}, response::{IntoResponse, Response}, routing::any, serve::Serve
};
use std::{f32::consts::PI, vec};
use rand::{RngExt, random_range};
use std::{sync::Mutex};
use tokio::net::TcpListener;
// use tokio::{time::interval};
use utils::*;
use std::time::Instant;
use std::collections::HashMap;
use futures_util::{sink::SinkExt, stream::{StreamExt}};
use serde::{Serialize, Deserialize};

const PROCESS_TICKS_DELAY : u128 = (TICKRATE) as u128;

static ROOMS : Mutex<Option<HashMap<i32, Room>>> = Mutex::new(None);
static PARAM_FUNCS : Mutex<Option<ParamFunc>> = Mutex::new(None);

#[derive(Clone, Deserialize)]
pub struct Packet {
    input : Input,
    packet_id : i32
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Input {
    movement_dir : MovementDirections,
    projectile_dir : ProjectileDirections
}
#[derive(Clone, Serialize, Deserialize)]
pub enum ProjectileDirections {
    Backwards,
    Forwards
}

#[derive(Clone, Serialize, Deserialize)]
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

impl Player {
    fn process_inputs(&mut self, input : Input) {
        let (dx, dy) = PLAYER_MOVEMENT[input.movement_dir as usize];
        let projectile_dir = PROJECTILE_MOVEMENT[input.projectile_dir as usize];
        self.center_x = (self.center_x + dx * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        self.center_y = (self.center_y + dy * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        self.t = (self.t + projectile_dir).max(-PI).min(PI);
    }
}

#[derive(Serialize)]
pub struct ServerResponse {
    state : StateAnonymised,
    curr_tick : u128,
    packet_id : i32
}        

#[derive(Serialize)]
pub struct StateAnonymised {
    player : Player,
    opponents : Vec<Opponent>,
    food : Vec<Food>
}    


#[derive(Clone)]
pub struct State {
    pub players : HashMap<i32,Player>,
    pub food : Vec<Food>
}

#[derive(Clone)]
pub struct Room {
    pub id : i32,
    pub start_time : Instant,
    pub last_computed_tick : u128,
    pub state_buffer : [State;1024],
    pub inp_buffer : [HashMap<i32,Input>;1024]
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
            last_computed_tick:0,
            state_buffer:core::array::from_fn(|_i| State{players:HashMap::new(), food:vec![]}),
            inp_buffer:core::array::from_fn(|_i| HashMap::new())});
    }        
    let app : Router = Router::new().route("/", any(handler));
    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}    

async fn handler(ws : WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

/// Populates room.state_buffer[room.last_computed ... ]
fn simulate_up_to(tick_limit : u128, room : &mut Room) {
    for i in (room.last_computed_tick)..tick_limit {
        let index = i  as usize % BUFF_SIZE;
        let mut new_players : HashMap<i32, Player> = HashMap::new();
        let old_state = room.state_buffer.get(index).unwrap();
        let mut new_food : Vec<Food> = vec![];
        if old_state.food.len() <= 5 {
            let food_type= match random_range(1..=3) {
                1 => FoodTypes::Small,
                2 => FoodTypes::Medium,
                3 => FoodTypes::Big,
                _ => panic!("Range issue")
            };
            new_food.push(Food{x:random_range(0.0..GRID_SIZE), y:random_range(0.0..GRID_SIZE), food_type:food_type});
        }
        for (player_id, player) in old_state.players.iter() {
            let input;
            match room.inp_buffer[index].get(player_id) {
                Some(val) => {input = val.clone();}
                None => {
                    input = Input{movement_dir:MovementDirections::Right, projectile_dir:ProjectileDirections::Forwards};
                }
            }
            let mut new_player = player.clone();
            new_player.process_inputs(input);
            new_players.insert(*player_id, new_player);
        }
        let mut removed : Vec<i32> = vec![];
        for (killer_id, killer) in new_players.iter() {
            let (cx, cy, _, ox, oy, proj_size) = killer.get_position();
            let (proj_x, proj_y) = (cx + ox, cy + oy);
            for (target_id, target) in new_players.iter() {
                if killer_id != target_id && is_eliminated(target, proj_x, proj_y, proj_size) {
                    removed.push(*target_id);
                    println!("{} KILLED {}", killer_id, target_id);
                    println!("{:?} => {:?}", killer.get_position(), target.get_position());
                    println!("{:?} => {:?}", (proj_x, proj_y), target.get_position());
                }
            }
        }
        for x in removed.iter() {
            new_players.remove(x);
        }
        for food in old_state.food.iter() {
            let mut survives : bool = true;
            for (_player_id, player) in new_players.iter_mut() {
                if food_player_collision(food, player) {
                    player.size = new_player_size(player.size, food.food_type.clone());
                    survives = false;
                    break;
                }
            }
            if survives {
                new_food.push(food.clone());
            }
        }
        room.state_buffer[(index + 1) % BUFF_SIZE] = State{players:new_players, food:new_food};
        room.last_computed_tick = tick_limit;
    }
}


async fn handle_socket(socket : WebSocket) {
    let (mut sender, mut receiver) = socket.split();
    let room_id = 67;
    let mut player_id; 
    let mut last_tick_input = 0;
    {
        let mut rng = rand::rng();
        player_id = rng.random_range(0..i32::MAX);
        let mut room_guard = ROOMS.lock().unwrap();
        let room = room_guard.as_mut().unwrap().get_mut(&room_id).unwrap();
        while room.state_buffer[(room.last_computed_tick as usize) % BUFF_SIZE].players.contains_key(&player_id) {        
            player_id = rng.random_range(0..i32::MAX);
        }
        room.state_buffer[(room.last_computed_tick as usize) % BUFF_SIZE].players.insert(player_id, Player{center_x:rng.random_range(0.0..=GRID_SIZE), center_y:rng.random_range(0.0..=GRID_SIZE), size:START_SIZE, t:0.0, id:player_id, func:Function::Cos});
    }
    println!("Created new player {} from new connection", player_id);
    while let Some(msg) = receiver.next().await {
        println!("Received : {:?} from {}", msg, player_id);
        if msg.is_err() {
            println!("ERROR GETTING THE MESSAGE, message was {:?}", msg);    
            return;
        }
        let resp = msg.unwrap();
        if matches!(resp, Message::Close(_)) {
            {
                let mut room_guard = ROOMS.lock().unwrap();
                let room = room_guard.as_mut().unwrap().get_mut(&room_id).unwrap();
                room.state_buffer[(room.last_computed_tick as usize) % BUFF_SIZE].players.remove(&player_id);
            }
            let _ = sender.close().await;
            println!("CLOSED CONNECTION");
            return;
        }
        let packet : Packet = serde_json::from_str(resp.to_text().unwrap()).unwrap(); 
        let inp = packet.input;
        let room_cloned: Room;
        let curr_tick: u128;
        {
            let mut guard= ROOMS.lock().unwrap();
            let room = guard.as_mut().unwrap().get_mut(&room_id).unwrap(); 
            curr_tick = room.start_time.elapsed().as_millis() * TICKRATE as u128 / 1000;
            let mut start_tick = last_tick_input;
            if curr_tick >= PROCESS_TICKS_DELAY {
                start_tick = start_tick.max(curr_tick - PROCESS_TICKS_DELAY);
            }
            println!("last = {} : {} -> {}", last_tick_input, start_tick, curr_tick);
            for val in start_tick..(curr_tick+PROCESS_TICKS_DELAY) {
                room.inp_buffer[(val as usize) % BUFF_SIZE].insert(player_id, inp.clone());
            }
            simulate_up_to(curr_tick, room);
            room_cloned = room.clone();
        }
        last_tick_input = curr_tick;
        let resp : ServerResponse = ServerResponse{state:anonymise_data(player_id, &room_cloned.state_buffer[curr_tick as usize % BUFF_SIZE]), curr_tick:curr_tick, packet_id:packet.packet_id};
        println!("{}", (serde_json::to_string(&resp).unwrap()).as_str());
        sender.send(Message::text(serde_json::to_string(&resp).unwrap())).await.unwrap();
    }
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
    }
    StateAnonymised{
        player    : player,
        opponents : opponents,
        food : state.food.clone()
    }
}


pub fn init_param() {
    let mut guard = PARAM_FUNCS.lock().unwrap();
    *guard = Some(ParamFunc{scale_x:[0.5;NUMBER_FUNCTIONS], scale_y:[0.5;NUMBER_FUNCTIONS]});
    guard.as_mut().unwrap().init();
}

fn food_player_collision(food : &Food, player : &Player) -> bool {
    return square(player.center_x - food.x) + square(player.center_y - food.y) <= square(food.food_type.clone() as i32 as f32 + player.size);
}

fn is_eliminated(player : &Player, proj_x : f32, proj_y : f32, proj_size : f32) -> bool {
    return square(player.center_x - proj_x) + square(player.center_y - proj_y) <= square(player.size + proj_size);
}

fn new_player_size(old_size : f32, food_type : FoodTypes) -> f32 {
    return (square(food_type as i32 as f32) + square(old_size)).sqrt();
}