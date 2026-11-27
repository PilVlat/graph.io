use wasm_bindgen::prelude::*;
use std::sync::Mutex;

const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
static playerDisplay : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});
static playerTrue : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});
static currTick : Mutex<i32> = Mutex::new(0);

trait ParametricFunction {
    fn evaluate(t : f32) -> (f32, f32);
}

struct Cos;
struct Sin;
struct Y0;
struct X0;
struct Id;

impl ParametricFunction for Cos {
    fn evaluate(t : f32) -> (f32, f32) {
        (t, f32::cos(t))
    }
}

impl ParametricFunction for Sin {
    fn evaluate(t : f32) -> (f32, f32) {
        (t, f32::sin(t))
    }
}

impl ParametricFunction for Y0 {
    fn evaluate(t : f32) -> (f32, f32) {
        (t, 0.0)
    }
}

impl ParametricFunction for X0 {
    fn evaluate(t : f32) -> (f32, f32) {
        (0.0, t)
    }
}

impl ParametricFunction for Id {
    fn evaluate(t : f32) -> (f32, f32) {
        (t,t)
    }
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

fn get_canvas_ctx() -> web_sys::CanvasRenderingContext2d {
    let document = web_sys::window().expect("Window not found").document().expect("No document");
    let canvas = document.get_element_by_id("canvas").expect("Canvas not found");
    let canvas = canvas.dyn_into::<web_sys::HtmlCanvasElement>().expect("Canvas not convertible to htmlCanvas");
    let ctx = canvas
        .get_context("2d")
        .expect("Failed to convert canvas to ctx")
        .expect("Conversion from canvas to ctx returned null")
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .expect("Ctx conversion to Ctx2d failed");
    return ctx;
}

#[wasm_bindgen]
pub fn process_inputs(movement_dir : MovementDirections, projectile_dir : ProjectileDirections) {
    let ctx = get_canvas_ctx();
    let (dx, dy) = PLAYER_MOVEMENT[movement_dir as usize];
    ctx.reset();
    ctx.set_fill_style_str("pink");
    {
        let mut guard = playerTrue.lock().expect("Unable to lock PlayerTrue");
        guard.center_x = (guard.center_x + dx * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        guard.center_y = (guard.center_y + dy * SPEED / TICKRATE).max(0.0).min(GRID_SIZE);
        ctx.round_rect_with_f64((guard.center_x - guard.size / 2.0) as f64, (guard.center_y - guard.size / 2.0) as f64, guard.size as f64, guard.size as f64, (guard.size / 2.0) as f64).expect("Can't draw on canvas");
    }
    ctx.fill();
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