use wasm_bindgen::prelude::*;

const GRID_SIZE : f32 = 100.0;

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


#[wasm_bindgen]
pub struct Player {
    pub center_x:f32,
    pub center_y:f32,
    pub size:f32,
    pub t:f32
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(center_x : f32, center_y : f32, size : f32, t : f32) -> Player {
        Player {
            center_x : center_x,
            center_y : center_y,
            size : size,
            t : t
        }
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

#[wasm_bindgen]
pub fn tick(player : &mut Player, movement_dir : MovementDirections, projectile_dir : ProjectileDirections) {
    let (dx, dy) = PLAYER_MOVEMENT[movement_dir as usize];
    player.center_x += dx;
    player.center_y += dy;
    player.t += PROJECTILE_MOVEMENT[projectile_dir as usize];
}