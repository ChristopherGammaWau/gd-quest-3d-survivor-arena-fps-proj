use godot::prelude::*;
use godot::register::GodotClass;
// Entity
use godot::classes::{Area3D, IArea3D};

#[derive(GodotClass)]
#[class(base=Area3D)]
pub struct Bullet3D {
    base: Base<Area3D>,
    speed: f32,
    range: f32,
    distance_traveled: f32
}

#[godot_api]
impl Bullet3D {
    fn on_area_entered_delete(&mut self, body: Gd<Node3D>){
        let contact_with = body.get_name().to_string();
        // Checks if the name starts with one of these prefixes (for handling names when multiple instances exists simultaneously)
        if  ["Mob", "@Mob@"].iter().any(|s| contact_with.starts_with(*s)) {
            self.base_mut().queue_free();
        }
    }
}

#[godot_api]
pub impl IArea3D for Bullet3D {
    fn init(base: Base<Area3D>) -> Self {
        Self {
            base,
            speed: 40.0,
            range: 200.0,
            distance_traveled: 0.0
        }
    }

    fn ready(&mut self) {
        // Signal setup
        // Get from self, not from base ref
        self.signals().
        body_entered().
        connect_self(Self::on_area_entered_delete);
        }

    fn physics_process(&mut self, delta: f64){
        let speed = self.speed;
        let mut base_mut_ref = self.base_mut();
        // Bullet travel
        let mut position = base_mut_ref.get_position();
        position -= base_mut_ref.get_transform().basis.col_c() * Vector3::splat(speed) * Vector3::splat(delta as f32);
        base_mut_ref.set_position(position);
        // Delete after set distance traveled
        drop(base_mut_ref);
        self.distance_traveled += speed * (delta as f32);
        if self.distance_traveled > self.range {
            self.base_mut().queue_free();
        }
    }
}