use std::f32::consts::PI;
use serde::{Deserialize, Serialize};

pub const GRID_SIZE : f32 = 500.0;
pub const SPEED : f32 = 40.0; // units / s
pub const TICKRATE : f32 = 30.0;
pub const PROJ_RATIO : f32 = 0.5;
pub const PROJ_AREA_FACTOR : f32 = 4.0;
pub const START_SIZE : f32 = 10.0;
pub const BUFF_SIZE : usize = 1024;
pub const NUMBER_FUNCTIONS : usize = 2;
pub const FOOD_RADIUS : i32 = 5;

pub const COLOR_PLAYER_BODY : &str = "#245f8a";
pub const COLOR_PLAYER_PROJECTILE : &str = "#42f5e6";
pub const COLOR_ENEMY_BODY : &str = "#6f42f5";
pub const COLOR_ENEMY_PROJECTILE : &str = "#f54242";
pub const COLOR_BACKGROUND : &str = "#cdcdcd";
pub const COLOR_CELL_LINES : &str = "#c5c5c5";
pub const COLOR_FOOD : &str = "#b7f79c";


pub const PLAYER_MOVEMENT : [(f32, f32); 4] = [(-1.0,0.0),(1.0,0.0),(0.0,1.0),(0.0,-1.0)];
pub const PROJECTILE_MOVEMENT : [f32; 2] = [-0.1,0.1];

pub struct ParamFunc {
    pub scale_x : [f32;NUMBER_FUNCTIONS],
    pub scale_y : [f32;NUMBER_FUNCTIONS]
}

impl ParamFunc {
    pub fn init(&mut self) {
        for index in 0..NUMBER_FUNCTIONS {
            // TODO : Change the 0.5 to something more logical to handle y=0;
            self.scale_x[index] = 0.5;
            self.scale_y[index] = 0.5;
            for i in -1000..1000 {
                let t = (i as f32) * PI / 1000.0;
                let (x,y) = self.evaluate(index, t);
                self.scale_x[index] = self.scale_x[index].max(x.abs());
                self.scale_y[index] = self.scale_y[index].max(y.abs());
            }
        }
    }

    pub fn evaluate(&self, index : usize, t : f32) -> (f32, f32) {
        match index {
            0 => {
                cos_par(t)
            },
            1 => {
                sin_par(t)
            },
            _ => {
                panic!("GRRR");
            }
        }
    }

    pub fn give_percent_offset(&self, enum_ind : usize, t : f32) -> (f32, f32) {
        let (offset_x, offset_y) = self.evaluate(enum_ind, t);
        (offset_x / self.scale_x[enum_ind], -offset_y / self.scale_y[enum_ind])
    }
}

pub fn cos_par(t : f32) -> (f32, f32) {
    (t, f32::cos(t))
}

pub fn sin_par(t : f32) -> (f32, f32) {
    (t, f32::sin(t))
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum Function {
    Cos = 0,
    Sin = 1
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Opponent {
    pub center_x : f32,
    pub center_y : f32,
    pub size : f32,
    pub proj_off_x : f32,
    pub proj_off_y : f32,
    pub id : i32
}

pub trait PlayerLike {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32);
    // Should return centerx, centery, size, off_x, off_y, off_size
}

impl PlayerLike for Opponent {
    fn get_position(&self) -> (f32, f32, f32, f32, f32, f32) {
        (self.center_x, self.center_y, self.size, self.proj_off_x, self.proj_off_y, self.size * PROJ_RATIO)
    }
}

pub fn square(a : f32) -> f32 {
    return a * a;
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum FoodTypes {
    Small = 2,
    Medium = 4,
    Big = 8
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Food {
    pub x : f32,
    pub y : f32,
    pub food_type : FoodTypes
}