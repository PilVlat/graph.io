use wasm_bindgen::prelude::*;
use std::sync::Mutex;
use std::f32::consts::PI;

const GRID_SIZE : f32 = 500.0;
const SPEED : f32 = 10.0; // units / s
const TICKRATE : f32 = 30.0;
const PROJ_RATIO : f32 = 0.5;
const PROJ_AREA : f32 = 20.0;
static PLAYER_DISPLAY : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});
static PLAYER_TRUE : Mutex<Player> = Mutex::new(Player{center_x:50.0, center_y:50.0, size:10.0, t:0.0, id:1});
static CURR_TICK : Mutex<i32> = Mutex::new(0);
static COS : Mutex<ParamFunc> = Mutex::new(ParamFunc{scale_x:0.0, scale_y:0.0, evaluate:cos_par});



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

#[wasm_bindgen(start)]
pub fn initialise() {
    let mut cos = COS.lock().unwrap();
    cos.init();
}

#[wasm_bindgen]
pub fn process_inputs(movement_dir : MovementDirections, projectile_dir : ProjectileDirections) {
    let ctx = get_canvas_ctx();
    let (dx, dy) = PLAYER_MOVEMENT[movement_dir as usize];
    ctx.reset();
    ctx.set_fill_style_str("pink");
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
    ctx.round_rect_with_f64((x - size / 2.0) as f64, (y - size / 2.0) as f64, size as f64, size as f64, (size / 2.0) as f64).expect("Can't draw player on canvas");
    let proj_size : f32= size * PROJ_RATIO;
    let offset_x : f32;
    let offset_y : f32;
    let scale_x : f32;
    let scale_y : f32;
    {
        let cos = COS.lock().expect("Unable to lock cos");
        (offset_x, offset_y) = (cos.evaluate)(t);
        (scale_x, scale_y) = (cos.scale_x, cos.scale_y); 
    }
    ctx.fill();
    ctx.set_fill_style_str("red");
    ctx.round_rect_with_f64((x + PROJ_AREA * offset_x / scale_x - proj_size / 2.0) as f64, (y + PROJ_AREA * offset_y / scale_y - proj_size / 2.0) as f64, proj_size as f64, proj_size as f64, (proj_size / 2.0) as f64).expect("Can't draw projectile on canvas");
    ctx.fill();
    log(format!("{} {}", scale_x, scale_y).as_str());
    log(format!("X:{}, Y:{}, PX:{}, PY:{}", x, y, x + PROJ_AREA * offset_x / scale_x, y + PROJ_AREA * offset_y / scale_y).as_str());
}

#[wasm_bindgen(js_namespace = console)]
extern {
    fn log(s : & str);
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