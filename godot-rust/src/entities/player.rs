use std::collections::HashMap;

use godot::classes::input::MouseMode;
use godot::prelude::*;
use godot::register::GodotClass;

// Entity
use godot::classes::{Camera3D, CharacterBody3D, ICharacterBody3D, Input, Marker3D, RayCast3D, Timer};
// Controls
use godot::classes::InputEvent;

use crate::entities::bullet_3d::Bullet3D;

#[derive(GodotClass)]
#[class(base=CharacterBody3D)]
pub struct Player {
    base: Base<CharacterBody3D>,
    speed: f32,
    mouse_sensitivity: f32,
    // TEST: Map for mouse cursor toggle
    is_menu_open: bool,
    cursor_toggle_map: HashMap<bool, MouseMode>,
}

#[godot_api]
impl Player {
    // START: Custom functions
    fn shoot_bullet(mut marker_3d: Gd<Marker3D>, mut auto_fire_timer: Gd<Timer>) {
        let BULLET_3D = load::<PackedScene>("res://bullet_3d.tscn");
        let mut new_bullet = BULLET_3D.instantiate_as::<Bullet3D>();
        marker_3d.add_child(&new_bullet  );
        new_bullet.set_global_transform(marker_3d.get_global_transform());

        auto_fire_timer.start();

    }
    // END
}

#[godot_api]
impl ICharacterBody3D for Player {
    fn init(base: Base<CharacterBody3D>) -> Self {
        Self {
            base,
            speed: 5.5,
            mouse_sensitivity: 0.2,
            is_menu_open: true,
            cursor_toggle_map: HashMap::from([
                (true, MouseMode::VISIBLE),
                (false, MouseMode::CAPTURED),
            ]),
        }
    }

    // TODO: Create main scene class for GUI functions later
    fn ready(&mut self) {
        self.is_menu_open = !self.is_menu_open;
        Input::singleton().set_mouse_mode(
            self.cursor_toggle_map
                .get(&self.is_menu_open)
                .copied()
                .unwrap_or(MouseMode::VISIBLE),
        );
    }

    // TEST: Use input() for GUI until it's moved to main scene class since it takes priority
    fn input(&mut self, event: Gd<InputEvent>) {
        if event.is_action_pressed("ui_cancel") {
            self.is_menu_open = !self.is_menu_open;
            Input::singleton().set_mouse_mode(
                self.cursor_toggle_map
                    .get(&self.is_menu_open)
                    .copied()
                    .unwrap_or(MouseMode::VISIBLE),
            );
        }
    }
    // GUI END

    // Runs every frame, not just when input
    fn physics_process(&mut self, delta: f64) {
        // Character x & z axis movement
        let input_direction_2d: Vector2 =
            Input::singleton().get_vector("move_left", "move_right", "move_forward", "move_back");

        let input_direction_3d: Vector3 =
            Vector3::new(input_direction_2d.x, 0.0, input_direction_2d.y);

        let mut direction_3d: Vector3 = self.base().get_transform().basis * input_direction_3d;
        let speed: f32 = self.speed;
        let mut final_velocity_3d = direction_3d * Vector3::splat(speed);

        // Character y axis movement
        final_velocity_3d.y = self.base().get_velocity().y;
        final_velocity_3d.y -= (20.0 * delta) as f32; // Gravity
        if Input::singleton().is_action_just_pressed("move_jump") && self.base().is_on_floor() {
            final_velocity_3d.y = 10.0;
        } else if Input::singleton().is_action_just_released("move_jump")
            && final_velocity_3d.y > 0.0
        {
            final_velocity_3d.y *= 0.5 as f32; // Smoother velocity reduction
        }

        self.base_mut().set_velocity(final_velocity_3d);
        self.base_mut().move_and_slide();


        // Adjust marker to crosshair then fire
        // TODO: Move to ready, but must store in struct
        let raycast_3d = self.base().get_node_as::<RayCast3D>("Camera3D/RayCast3D");
        let mut marker_3d = self.base().get_node_as::<Marker3D>("Camera3D/Marker3D");

        let collision_object = raycast_3d.get_collider().ok_or("Raycast3D: NaN");
        let auto_fire_timer = self.base().get_node_as::<Timer>("Timer");
        if Input::singleton().is_action_pressed("player_shoot") && auto_fire_timer.is_stopped(){
            match  collision_object {
                // Set bullet angle to object
                Ok(e) =>{
                    marker_3d.look_at(raycast_3d.get_collision_point());
                }
                // Reset rotation if not looking at anything
                Err(e) => {
                    marker_3d.set_rotation_degrees(Vector3::new(0.0, 0.0, 0.0));
                }
            }
            // TODO: Play firing animation
            Self::shoot_bullet(
                marker_3d,
                auto_fire_timer
            );
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        match event.try_cast::<godot::classes::InputEventMouseMotion>() {
            Ok(e) => {
                // TODO: Replace hardcoded sensitivity with settings value
                // Rotate player
                // NOTE: Refer to self BEFORE getting mutable reference
                let mouse_sensitivity = self.mouse_sensitivity;
                let mut base_ref = self.base_mut();
                let mut new_player_vector: Vector3 = base_ref.get_rotation_degrees();
                new_player_vector.y -= e.get_relative().x * mouse_sensitivity;
                base_ref.set_rotation_degrees(new_player_vector);
                // Rotate camera
                let mut child = base_ref.get_node_as::<Camera3D>("Camera3D");
                let mut new_camera_vector: Vector3 = child.get_rotation_degrees();
                new_camera_vector.x -= e.get_relative().y * mouse_sensitivity;
                new_camera_vector.x = new_camera_vector.x.clamp(-60.0, 60.0);
                child.set_rotation_degrees(new_camera_vector);
                return;
            }
            Err(e) => {
                // Check another type of event
            }
        
        }
    }
}
