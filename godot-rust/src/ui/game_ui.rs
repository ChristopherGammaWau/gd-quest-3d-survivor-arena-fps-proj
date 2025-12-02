use godot::prelude::*;
use godot::register::GodotClass;
use godot::classes::{Control, IControl, Label, Node3D};

#[derive(GodotClass)]
#[class(base=Control)]
pub struct GameUi{
    base: Base<Control>,
    mob_death_counter: i32,
    mob_spawn_counter: i32
}

#[godot_api]
impl GameUi {

    fn on_mob_death_update_counter(&mut self){
        self.mob_death_counter += 1;
    }

    fn on_mob_spawner_3d_spawn_update_counter(&mut self, new_mob: Gd<Node3D>){
        self.mob_spawn_counter += 1;
    }

}

#[godot_api]
impl IControl for GameUi {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            mob_death_counter: 0,
            mob_spawn_counter: 0
        }
    }
}

