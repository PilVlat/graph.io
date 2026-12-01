use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;
use std::any::Any;
use std::ops::DerefMut;
use std::sync::Mutex;
use std::f32::consts::PI;
use std::any::TypeId;

const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
const PROJ_RATIO : f32 = 0.5;
const PROJ_AREA_FACTOR : f32 = 2.0;
const START_SIZE : f32 = 10.0;
const BUFF_SIZE : usize = 1024;


static PLAYER_DISPLAY : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1, func:Function::Cos});
static PLAYER_TRUE : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1, func:Function::Cos});

static LAST_VERIF_TICK : Mutex<i32> = Mutex::new(0);
static TIME_TICK_ZERO : Mutex<f64> = Mutex::new(0.0);

static COS : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:cos_par});
static SIN : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:sin_par});
static CTX : Mutex<Option<web_sys::CanvasRenderingContext2d>> = Mutex::new(None);

const DEFAULT_STATE : Option<State> = None;
const DEFAULT_INP : Option<Input> = None;
static BUFFER_STATE : Mutex<[Option<State>; BUFF_SIZE]> = Mutex::new([DEFAULT_STATE;BUFF_SIZE]);
static BUFFER_INP : Mutex<[Option<Input>; BUFF_SIZE]> = Mutex::new([DEFAULT_INP;BUFF_SIZE]);

pub struct Input {
    movement_dir : MovementDirections,
    projectile_dir : ProjectileDirections
}

#[derive(Clone)]
pub struct State {
    player : Player,
    opponents : Vec<Opponent>
}

pub struct ParamFunc {
    scale_x : f32,
    scale_y : f32,
    evaluate : fn(f32) -> (f32, f32)
}

impl ParamFunc {
    fn init(&mut self) {
        // TODO : Change the 0.5 to something more logical to handle y=0;
        self.scale_x = 0.5;
        self.scale_y = 0.5;
        for i in -1000..1000 {
            let t = (i as f32) * PI / 1000.0;
            let (x,y) = (self.evaluate)(t);
            self.scale_x =  self.scale_x.max(x.abs());
            self.scale_y = self.scale_y.max(y.abs());
        }
    }
}

pub fn cos_par(t : f32) -> (f32, f32) {
    (t, f32::cos(t))
}

pub fn sin_par(t : f32) -> (f32, f32) {
    (t, f32::sin(t))
}

#[derive(Clone)]
pub enum Function {
    Cos,
    Sin
}

pub trait PlayerLike {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32);
    // Should return centerx, centery, size, off_x, off_y, off_size
}
 
#[derive(Clone)]
pub struct Opponent {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub proj_off_x : f32,
    pub proj_off_y : f32,
    pub id : i32
}

#[derive(Clone)]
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
        let offset_x:f32;
        let offset_y:f32;
        let scale_x:f32;
        let scale_y:f32;
        match self.func {
            Function::Cos => {
                let cos = COS.lock().expect("Unable to lock cos");
                (offset_x, offset_y) = (cos.evaluate)(self.t);
                (scale_x, scale_y) = (cos.scale_x, cos.scale_y); 
            },
            Function::Sin => {
                let sin = SIN.lock().expect("Unable to lock sin");
                (offset_x, offset_y) = (sin.evaluate)(self.t);
                (scale_x, scale_y) = (sin.scale_x, sin.scale_y); 
            }
        }
        (self.center_x, self.center_y, self.size, PROJ_AREA_FACTOR * self.size * offset_x / scale_x, PROJ_AREA_FACTOR * self.size * offset_y / scale_y, PROJ_RATIO * self.size)
    }
}

impl PlayerLike for Opponent {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32) {
        (self.center_x, self.center_y, self.size, self.proj_off_x, self.proj_off_y, self.size * PROJ_RATIO)
    }
}

#[wasm_bindgen]
pub enum ProjectileDirections {
    Backwards,
    Forwards
}
#[wasm_bindgen]
pub enum MovementDirections {
    Left,
    Right,
    Down,
    Up
}
const PLAYER_MOVEMENT : [(f32, f32); 4] = [(-1.0,0.0),(1.0,0.0),(0.0,1.0),(0.0,-1.0)];
const PROJECTILE_MOVEMENT : [f32; 2] = [-1.0,1.0];


#[wasm_bindgen(start)]
pub fn initialise() {
    console_error_panic_hook::set_once();
    let mut cos = COS.lock().unwrap();
    cos.init();
    let mut sin = SIN.lock().unwrap();
    sin.init();
    init_tick();
    init_state();
}

pub fn draw_player<T : PlayerLike + 'static> (player : &T,  ctx : &CanvasRenderingContext2d) {
    let is_opponent : bool = player.type_id() == TypeId::of::<Opponent>();
    let (x, y, size, offset_x, offset_y, proj_size) = player.get_position();
    ctx.begin_path();
    ctx.round_rect_with_f64((x - size / 2.0) as f64, (y - size / 2.0) as f64, size as f64, size as f64, (size / 2.0) as f64).expect("Can't draw player on canvas");
    ctx.set_fill_style_str(if is_opponent {"#6f42f5"} else {"#245f8a"});
    ctx.fill();
    ctx.begin_path();
    ctx.set_fill_style_str(if is_opponent {"#f54242"} else {"#42f5e6"});
    ctx.round_rect_with_f64((x + offset_x - proj_size / 2.0) as f64, (y - offset_y - proj_size / 2.0) as f64, proj_size as f64, proj_size as f64, (proj_size / 2.0) as f64).expect("Can't draw projectile on canvas");
    // y - offset because positive is down in canvas
    ctx.fill();

}

pub fn render(state_idx : usize) {
    if !is_ctx_init() {init_canvas_ctx();}
    let state_guard = BUFFER_STATE.lock().unwrap();
    let state = (*state_guard)[state_idx].as_ref().unwrap();
    let ctx_guard = CTX.lock().unwrap();
    
    match &*ctx_guard {
        Some(ctx) => {
            ctx.reset();
            draw_player(&state.player, ctx);
            for opp in state.opponents.iter() {
                draw_player(opp, ctx);
            }
        },
        None => {panic!("...");}
    }

}

pub fn simulate_actions(state_idx : usize, input : Input) {
    let mut states_guard = BUFFER_STATE.lock().unwrap();
    let mut prev_state;
    match &((*states_guard)[state_idx]) {
        Some(state) => {
            prev_state = state.clone();
        },
        None => {
            panic!("state_idx not defined yet.")
        }
    };
    prev_state.player.process_inputs(input);
    states_guard[(state_idx + 1) % BUFF_SIZE] = Some(prev_state);
}

#[wasm_bindgen]
pub fn process_inputs(movement_dir : MovementDirections, projectile_dir : ProjectileDirections) {
    let mut tick_guard = LAST_VERIF_TICK.lock().unwrap();
    render(*tick_guard as usize);
    simulate_actions(*tick_guard as usize, Input{movement_dir, projectile_dir});
    *tick_guard = (*tick_guard + 1) % BUFF_SIZE as i32;
    // let tick: &mut i32 = tick_guard.deref_mut();
    // *tick = (*tick + 1) % BUFF_SIZE as i32;
}

#[wasm_bindgen(js_namespace = performance)]
extern {
    fn now() -> f64;
}

#[wasm_bindgen(js_namespace = console)]
extern {
    fn log(s : & str);
}

pub fn init_state() {
    let mut state = BUFFER_STATE.lock().unwrap();
    state[0] = Some(State{player:Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1, func:Function::Cos}, opponents:vec![Opponent{center_x:100.0,center_y:100.0,size:30.0, proj_off_x:-5.0, proj_off_y:-5.0, id:2}]});
}

pub fn init_tick() {
    {
        let mut guard = LAST_VERIF_TICK.lock().unwrap();
        *guard = 0;
    }
    {
        let mut guard = TIME_TICK_ZERO.lock().unwrap();
        *guard = now();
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

// #[wasm_bindgen]
// impl Player {
//     #[wasm_bindgen(constructor)]
//     pub fn new(center_x : f32, center_y : f32, size : f32, t : f32, id : i32) -> Player {
//         Player {
//             center_x : center_x,
//             center_y : center_y,
//             size : size,
//             t : t,
//             id : id
//         }
//     }
// }