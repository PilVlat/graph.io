use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;
use std::any::Any;
use std::sync::Mutex;
use std::f32::consts::PI;
use std::any::TypeId;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use utils::*;

const DISPLAY_STIFFNESS : f32 = 0.5; 
static STATE_DISPLAY : Mutex<Option<State>> = Mutex::new(None);

static LAST_SIMULATED_TICK : Mutex<u128> = Mutex::new(0);
static LAST_VERIF_TICK : Mutex<u128> = Mutex::new(0);

static PARAM_FUNCS : Mutex<Option<ParamFunc>> = Mutex::new(None);
static CTX : Mutex<Option<web_sys::CanvasRenderingContext2d>> = Mutex::new(None);

const DEFAULT_STATE : Option<State> = None;
const DEFAULT_INP : Option<Input> = None;
static BUFFER_STATE : Mutex<[Option<State>; BUFF_SIZE]> = Mutex::new([DEFAULT_STATE;BUFF_SIZE]);
static BUFFER_INP : Mutex<[Option<Input>; BUFF_SIZE]> = Mutex::new([DEFAULT_INP;BUFF_SIZE]);

#[derive(Clone,Serialize)]
pub struct Packet {
    input : Input,
    packet_id : i32
}


#[derive(Serialize)]
#[derive(Clone)]
pub struct Input {
    movement_dir : MovementDirections,
    projectile_dir : ProjectileDirections
}

#[derive(Clone, Serialize)]
#[wasm_bindgen]
pub enum ProjectileDirections {
    Backwards,
    Forwards
}

#[derive(Clone, Serialize)]
#[wasm_bindgen]
pub enum MovementDirections {
    Left,
    Right,
    Down,
    Up
}

#[derive(Deserialize)]
pub struct ServerState {
    state : State,
    curr_tick : u128,
    packet_id : i32
}

#[derive(Clone, Deserialize, Debug)]
pub struct State {
    player : Player,
    opponents : Vec<Opponent>,
    food : Vec<Food>
}

#[derive(Clone, Deserialize, Debug)]
pub struct Player {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub t : f32,
    pub id : i32,
    pub func : Function
}

impl Player {
    fn process_inputs(&mut self, input : Input) {
        let (dx, dy) = PLAYER_MOVEMENT[input.movement_dir as usize];
        let projectile_dir = PROJECTILE_MOVEMENT[input.projectile_dir as usize];
        self.center_x = (self.center_x + dx * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        self.center_y = (self.center_y + dy * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        self.t = (self.t + PROJECTILE_MOVEMENT[projectile_dir as usize]).max(-PI).min(PI);

    }
}

impl PlayerLike for Player {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32) {
        let guard = PARAM_FUNCS.lock().unwrap();
        let (offset_x_perc, offset_y_perc) = guard.as_ref().unwrap().give_percent_offset(self.func.clone() as usize, self.t);
        (self.center_x, self.center_y, self.size, PROJ_AREA_FACTOR * self.size * offset_x_perc, PROJ_AREA_FACTOR * self.size * offset_y_perc, PROJ_RATIO * self.size)
    }
}

#[wasm_bindgen]
pub fn update_state_serv(resp : String) {
    log(format!("SERVLFSKJFKDS {}", resp).as_str());
    let response : ServerState = serde_json::from_str(resp.as_str()).unwrap();
    let mut buff_state = BUFFER_STATE.lock().unwrap();
    buff_state[response.curr_tick as usize % BUFF_SIZE] = Some(response.state.clone());
    let mut verif_tick: std::sync::MutexGuard<'_, u128> = LAST_VERIF_TICK.lock().unwrap();
    *verif_tick = response.curr_tick; 
}

#[wasm_bindgen(start)]
pub fn initialise() {
    console_error_panic_hook::set_once();
    init_param();
    init_tick();
}
pub fn draw_background(ctx : &CanvasRenderingContext2d) {
    ctx.set_fill_style_str(COLOR_BACKGROUND);
    ctx.fill_rect(0.0, 0.0, GRID_SIZE as f64, GRID_SIZE as f64);
    const NUM_LINES : i32 = 10;
    const WIDTH : f64 = GRID_SIZE as f64 / NUM_LINES as f64;
    ctx.set_stroke_style_str(COLOR_CELL_LINES);
    for i in 0..NUM_LINES {
        ctx.begin_path();
        ctx.move_to(0 as f64, WIDTH * i as f64);
        ctx.line_to(GRID_SIZE as f64, WIDTH * i as f64);
        ctx.move_to(WIDTH * i as f64, 0 as f64);
        ctx.line_to(WIDTH * i as f64, GRID_SIZE as f64);
        ctx.stroke();
    }
}

pub fn draw_food(food : &Food, ctx : &CanvasRenderingContext2d) {
    ctx.begin_path();
    let size : f32 = food.food_type.clone() as i32 as f32;
    ctx.round_rect_with_f64((food.x - size) as f64, (food.y - size) as f64, (size * 2.0) as f64, (size * 2.0) as f64, size as  f64).expect("Failed to draw food");
    ctx.set_fill_style_str(COLOR_FOOD);
    ctx.fill();
}

pub fn draw_player<T : PlayerLike + 'static> (player : &T,  ctx : &CanvasRenderingContext2d) {
    let is_opponent : bool = player.type_id() == TypeId::of::<Opponent>();
    let (x, y, size, offset_x, offset_y, proj_size) = player.get_position();
    ctx.begin_path();
    ctx.round_rect_with_f64((x - size) as f64, (y - size) as f64, 2.0 * size as f64, 2.0 * size as f64, size as f64).expect("Can't draw player on canvas");
    ctx.set_fill_style_str(if is_opponent {COLOR_ENEMY_BODY} else {COLOR_PLAYER_BODY});
    ctx.fill();
    ctx.begin_path();
    ctx.set_fill_style_str(if is_opponent {COLOR_ENEMY_PROJECTILE} else {COLOR_PLAYER_PROJECTILE});
    ctx.round_rect_with_f64((x + offset_x - proj_size) as f64, (y + offset_y - proj_size) as f64, 2.0 * proj_size as f64, 2.0 * proj_size as f64, proj_size as f64).expect("Can't draw projectile on canvas");
    ctx.fill();
}

pub fn render(state_idx : usize) {
    if !is_ctx_init() {init_canvas_ctx();}
    let state : State;
    {
        let state_guard = BUFFER_STATE.lock().unwrap();
        if (*state_guard)[state_idx].is_none() {
            log(format!("TICK {} not set", state_idx).as_str());
            return;
        }
        state = (*state_guard)[state_idx].as_ref().unwrap().clone();
    }
    let mut display_state : State;
    {
        let display_guard = STATE_DISPLAY.lock().unwrap();
        if display_guard.is_none() {
            display_state = state.clone();
        } else {
            display_state = display_guard.as_ref().unwrap().clone();
        }
    }
    log(format!("{:?} {:?}", display_state, state).as_str());
    let ctx_guard = CTX.lock().unwrap();
    display_state = average(display_state, state);
    log(format!("DISPLAY STATE : {:?}", display_state).as_str());
    match &*ctx_guard {
        Some(ctx) => {
            ctx.reset();
            draw_background(ctx);
            for food in display_state.food.iter() {
                draw_food(food, ctx);
            } 
            for opp in display_state.opponents.iter() {
                draw_player(opp, ctx);
            }
            draw_player(&display_state.player, ctx);
        },
        None => {panic!("...");}
    }
    log("STATE UPDATED");
    {
        let mut display_guard = STATE_DISPLAY.lock().unwrap();
        *display_guard = Some(display_state);
    }
}

pub fn simulate_actions(state_idx : usize, input : Input) {
    {
        let mut inp_guard = BUFFER_INP.lock().unwrap();
        if inp_guard[state_idx].is_none() {
            inp_guard[state_idx] = Some(input.clone());
        }
    }
    let mut states_guard = BUFFER_STATE.lock().unwrap();
    let mut prev_state;
    match &((*states_guard)[state_idx]) {
        Some(state) => {
            prev_state = state.clone();
        },
        None => {
            log(format!("State {}, is None", state_idx).as_str());
            return;
        }
    };
    prev_state.player.process_inputs(input);
    states_guard[(state_idx + 1) % BUFF_SIZE] = Some(prev_state);
}

#[wasm_bindgen]
pub fn process_inputs(movement_dir : MovementDirections, projectile_dir : ProjectileDirections, latency_rolling_average : Vec<f32>) {
    let verif_tick;
    let sim_tick;
    log(format!("{:?}", latency_rolling_average).as_str());
    let ticks_ahead : u128 = (TICKRATE * latency_rolling_average.iter().sum::<f32>()  / (2 * latency_rolling_average.len() * 1000) as f32) as u128;
    log(format!("LATENCY : {} TICKS", ticks_ahead).as_str());
    {
        let tick_guard = LAST_VERIF_TICK.lock().unwrap();
        verif_tick = tick_guard.clone();
    }
    {
        let tick_guard = LAST_SIMULATED_TICK.lock().unwrap();
        sim_tick = tick_guard.clone();
    }
    log(format!("B4 verif : {}, simulated : {}, ticks ahead : {}", verif_tick, sim_tick, ticks_ahead).as_str());
    let inp = Input{movement_dir, projectile_dir};
    let sim_tick = ((sim_tick + (verif_tick + ticks_ahead)) / 2).max(verif_tick);
    if sim_tick > verif_tick {
        log(format!("Should simulate from {} to {}", verif_tick, sim_tick).as_str());
        for tick in verif_tick..=sim_tick {
            simulate_actions(tick as usize % BUFF_SIZE, inp.clone());
        }
    } 
    {
        let mut tick_guard = LAST_SIMULATED_TICK.lock().unwrap();
        *tick_guard = sim_tick;
        log(format!("Updated ticks verified : {}, simulated : {}", verif_tick, *tick_guard).as_str());
    }
    render(sim_tick as usize % BUFF_SIZE);
}

#[wasm_bindgen]
pub fn serialise_inp(movement_dir : MovementDirections, projectile_dir : ProjectileDirections, id : i32) -> String {
    log(format!("ID => {}", id).as_str());
    serde_json::to_string(&Packet{input:Input{movement_dir, projectile_dir}, packet_id:id}).unwrap()
}

#[wasm_bindgen(js_namespace = performance)]
extern {
    fn now() -> f64;
}

#[wasm_bindgen(js_namespace = console)]
extern {
    fn log(s : & str);
}

pub fn init_param() {
    let mut guard = PARAM_FUNCS.lock().unwrap();
    *guard = Some(ParamFunc{scale_x:[0.5;NUMBER_FUNCTIONS], scale_y:[0.5;NUMBER_FUNCTIONS]});
    guard.as_mut().unwrap().init();
}

pub fn init_tick() {
    {
        let mut guard = LAST_SIMULATED_TICK.lock().unwrap();
        *guard = 0;
    }
    {
        let mut guard = LAST_VERIF_TICK.lock().unwrap();
        *guard = 0;
    }
}

fn init_canvas_ctx() {
    let document = web_sys::window().expect("Window not found").document().expect("No document");
    let canvas = document.get_element_by_id("canvas").expect("Canvas not found");
    let canvas = canvas.dyn_into::<web_sys::HtmlCanvasElement>().expect("Canvas not convertible to htmlCanvas");
    let ctx = canvas
    .get_context("2d")
    .expect("Failed to convert canvas to ctx")
    .expect("Conversion from canvas to ctx returned null")
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .expect("Ctx conversion to Ctx2d failed");
    let mut ctx_guard = CTX.lock().unwrap();
    ctx_guard.replace(ctx);
}

pub fn is_ctx_init() -> bool {
    {
        match &*CTX.lock().unwrap() {
            None => {
                return false;
            },
            Some(_val) => {
                return true;
            }
        }
    }
}

pub fn avg_val(display_val : f32, val : f32) -> f32 {
    return val * DISPLAY_STIFFNESS + display_val * (1.0 - DISPLAY_STIFFNESS);
}

pub fn average_player(display_player : Player, player : Player) -> Player {
    log(format!("PLA. Disp : {:?}, Real : {:?} => Avg {:?}", (display_player.center_x, display_player.center_y), (player.center_x, player.center_y), (avg_val(display_player.center_x, player.center_x), avg_val(display_player.center_y, player.center_y))).as_str());
    return Player {
        center_x : avg_val(display_player.center_x, player.center_x),
        center_y : avg_val(display_player.center_y, player.center_y),
        size : avg_val(display_player.size, player.size),
        t : avg_val(display_player.t, player.t),
        id : player.id,
        func : player.func
    };
}

pub fn average_opp(display_opp : Opponent, opp : Opponent) -> Opponent {
    log(format!("OPP. Disp : {:?}, Real : {:?} => Avg {:?}", (display_opp.center_x, display_opp.center_y), (opp.center_x, opp.center_y), (avg_val(display_opp.center_x, opp.center_x), avg_val(display_opp.center_y, opp.center_y))).as_str());
    return Opponent {
        center_x: avg_val(display_opp.center_x, opp.center_x),
        center_y : avg_val(display_opp.center_y,  opp.center_y),
        size : avg_val(display_opp.size, opp.size),
        proj_off_x : avg_val(display_opp.proj_off_x, opp.proj_off_x),
        proj_off_y : avg_val(display_opp.proj_off_y, opp.proj_off_y),
        id : opp.id
    };
}

pub fn average(display_state : State, state : State) -> State {
    let mut opps : Vec<Opponent> = vec![];
    for opp1 in state.opponents.iter() {
        let mut found : bool = false;
        for opp2 in display_state.opponents.iter() {
            if opp2.id == opp1.id {
                opps.push(average_opp(opp1.clone(), opp2.clone()));
                found = true;
                break;
            }
        }
        if !found {
            opps.push(opp1.clone());
        }
    }
    // TODO : REMOVE
    log(format!("disp : {:?} real : {:?} => avg : {:?}", display_state.player.clone(), state.player.clone(), average_player(display_state.player.clone(), state.player.clone())).as_str());
    return State{
        player:average_player(display_state.player, state.player),
        opponents:opps,
        food:state.food
    };
}
