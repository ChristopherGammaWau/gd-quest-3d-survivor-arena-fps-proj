use godot::prelude::*;
use godot::register::GodotClass;
use godot::{classes::animation_node_one_shot::OneShotRequest, global::randf_range};
// Entity
use crate::entities::player::{self, Player};
use godot::classes::{AnimationTree, Area3D, IRigidBody3D, RigidBody3D};
// Helper
use rand::Rng;

#[derive(GodotClass)]
#[class(base=RigidBody3D)]
pub struct Mob {
    base: Base<RigidBody3D>,
    hp: i32,
    speed: f32,
    target: Option<Gd<Player>>,
}

#[godot_api]
impl Mob {
    // For UI counting mobs killed
    #[signal]
    fn on_mob_death();
    // For Area3D detection (bullet isn't a physics object)
    fn on_area_entered_call_hit(&mut self, body: Gd<Area3D>) {
        let contact_with = body.get_name().to_string();
        // Checks if the name starts with one of these prefixes (for handling names when multiple instances exists simultaneously)
        if ["Bullet3D", "@Bullet3D@"]
            .iter()
            .any(|s| contact_with.starts_with(*s))
        {
            if self.hp > 0 {
                // Play hurt animation using AnimationTree
                let mut animation_tree: Gd<AnimationTree> = self
                    .base()
                    .get_node_as::<AnimationTree>("Bat/AnimationTree");
                animation_tree.set(
                    "parameters/OneShot/request",
                    &Variant::from(OneShotRequest::FIRE),
                );

                // Decrease health
                self.hp -= 1;
            }
            if self.hp <= 0 {
                self.base_mut().set_physics_process(false);
                self.base_mut().set_gravity_scale(1.0);
                // TODO: Death animation
                let mut animation_tree: Gd<AnimationTree> = self
                    .base()
                    .get_node_as::<AnimationTree>("Bat/AnimationTree");
                animation_tree.set(
                    "parameters/OneShotDeath/request",
                    &Variant::from(OneShotRequest::FIRE),
                );

                // TODO: After animation finishes, delete entity
            }
        }
    }

    // TODO: Use timer to call function so it's not checking every hurt animation
    fn on_death_animation_finished_delete_entity(&mut self, animation_name: StringName){
        if animation_name == "custom/death".into() {
            self.base_mut().queue_free();
            self.signals().on_mob_death().emit(); // For UI
        }
        
    }
}

#[godot_api]
pub impl IRigidBody3D for Mob {
    fn init(base: Base<RigidBody3D>) -> Self {
        Self {
            base,
            hp: 3,
            speed: rand::rng().random_range(2.0..4.0),
            target: Option::None,
        }
    }

    fn ready(&mut self) {
        // Signal setup
        // 1. Delete entity after death animation
        let main_mob = self.to_gd();
        // Since only Area3D can detect other Area3Ds
        let area_3d = self.base().get_node_as::<Area3D>("BulletHit_Area3D");
        area_3d
            .signals()
            .area_entered()
            .connect_other(&main_mob, Self::on_area_entered_call_hit);

        // Initiate Player entity ref
        // TODO: Let the root game scene initiate this instead
        let player = self.base().get_node_as::<Player>("/root/Game/Player");
        let _ = self.target.insert(player);

        // Delete entity when dead
        let mut animation_tree: Gd<AnimationTree> = self
        .base()
        .get_node_as::<AnimationTree>("Bat/AnimationTree");
        animation_tree.signals().animation_finished().connect_other(&main_mob,Self::on_death_animation_finished_delete_entity);

        // 2. Increase death counter after death
        
    }

    // Runs every frame, not just when input
    fn physics_process(&mut self, delta: f64) {
        if self.target.is_none() {
            // Initiate Player entity ref
            let player = self.base().get_node_as::<Player>("/root/Game/Player");
            let _ = self.target.insert(player);
        }
        // Shouldn't return None now
        let player_ref = self.target.clone().ok_or("Error");
        match player_ref {
            Ok(e) => {
                let mut direction = self
                    .base()
                    .get_global_position()
                    .direction_to(e.get_position());
                direction.y = 0.0;
                let speed = self.speed;
                self.base_mut().look_at(e.get_global_position());
                self.base_mut()
                    .set_linear_velocity(direction * Vector3::splat(speed));
            }
            Err(e) => {}
        }
    }
}
