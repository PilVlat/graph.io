use wasm_bindgen::prelude::*;
use std::sync::Mutex;
use std::f32::consts::PI;

const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
const PROJ_RATIO : f32 = 0.5;
const PROJ_AREA : f32 = 20.0;
const START_SIZE : f32 = 10.0;

static PLAYER_DISPLAY : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});
static PLAYER_TRUE : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});

static LAST_VERIF_TICK : Mutex<i32> = Mutex::new(0);
static TIME_LAST_VERIF_TICK : Mutex<f64> = Mutex::new(0.0);

static COS : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:cos_par});
static SIN : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:sin_par});
static CTX : Mutex<Option<web_sys::CanvasRenderingContext2d>> = Mutex::new(None);

const DEFAULT_STATE : Option<State> = None;
const DEFAULT_INP : Option<Input> = None;
static BUFFER_STATE : Mutex<[Option<State>; 1024]> = Mutex::new([DEFAULT_STATE;1024]);
static BUFFER_INP : Mutex<[Option<Input>; 1024]> = Mutex::new([DEFAULT_INP;1024]);

struct Input {
    movement_dir : MovementDirections,
    projectile_dir : ProjectileDirections
}

struct State {
    player : Player,
    opponents : Vec<Opponent>
}

struct ParamFunc {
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

fn cos_par(t : f32) -> (f32, f32) {
    (t, f32::cos(t))
}

fn sin_par(t : f32) -> (f32, f32) {
    (t, f32::sin(t))
}

pub struct Opponent {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub proj_off_x : f32,
    pub proj_off_y : f32,
    pub id : i32
}

pub struct Player {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub t : f32,
    pub id : i32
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

pub fn init_tick() {
    {
        let mut guard = LAST_VERIF_TICK.lock().unwrap();
        *guard = 0;
    }
    {
        let mut guard = TIME_LAST_VERIF_TICK.lock().unwrap();
        *guard = now();
    }
}

#[wasm_bindgen(start)]
pub fn initialise() {
    console_error_panic_hook::set_once();
    let mut cos = COS.lock().unwrap();
    cos.init();
    let mut sin = SIN.lock().unwrap();
    sin.init();
    init_tick();
}



#[wasm_bindgen]
pub fn process_inputs(movement_dir : MovementDirections, projectile_dir : ProjectileDirections) {
    if !is_ctx_init() {
        init_canvas_ctx();
    }
    let (dx, dy) = PLAYER_MOVEMENT[movement_dir as usize];
    let x : f32;
    let y : f32;
    let t : f32;
    let size : f32;
    {
        let mut guard = PLAYER_TRUE.lock().expect("Unable to lock PlayerTrue");
        guard.center_x = (guard.center_x + dx * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        guard.center_y = (guard.center_y + dy * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        guard.t = (guard.t + PROJECTILE_MOVEMENT[projectile_dir as usize]).max(-PI).min(PI);
        x = guard.center_x;
        y = guard.center_y;
        t = guard.t;
        size = guard.size;
    }
    let proj_size : f32= size * PROJ_RATIO;
    let offset_x : f32;
    let offset_y : f32;
    let scale_x : f32;
    let scale_y : f32;
    {
        let sin = SIN.lock().expect("Unable to lock sin");
        (offset_x, offset_y) = (sin.evaluate)(t);
        (scale_x, scale_y) = (sin.scale_x, sin.scale_y); 
    }
    let ctx_guard = CTX.lock().unwrap();
    match &*ctx_guard {
        Some(ctx) => {
            ctx.reset();
            ctx.begin_path();
            ctx.round_rect_with_f64((x - size / 2.0) as f64, (y - size / 2.0) as f64, size as f64, size as f64, (size / 2.0) as f64).expect("Can't draw player on canvas");
            ctx.set_fill_style_str("blue");
            ctx.fill();
            ctx.begin_path();
            ctx.set_fill_style_str("red");
            ctx.round_rect_with_f64((x + PROJ_AREA * offset_x / scale_x - proj_size / 2.0) as f64, (y - PROJ_AREA * offset_y / scale_y - proj_size / 2.0) as f64, proj_size as f64, proj_size as f64, (proj_size / 2.0) as f64).expect("Can't draw projectile on canvas");
            // y - offset because positive is down in canvas
            ctx.fill();

        },
        None => {panic!("...");}
    }
}

#[wasm_bindgen(js_namespace = performance)]
extern {
    fn now() -> f64;
}

#[wasm_bindgen(js_namespace = console)]
extern {
    fn log(s : & str);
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