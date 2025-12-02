use godot::classes::{GDScript, INode3D, Marker3D, Node3D, ResourcePreloader, Timer};
use godot::prelude::*;
use godot::register::GodotClass;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct MobSpawner3D {
    #[export]
    entity_to_spawn: Option<Gd<PackedScene>>,
    base: Base<Node3D>,
}

#[godot_api]
impl MobSpawner3D {
    // For UI counting mobs spawned and setting up mob death signal
    #[signal]
    fn on_mob_spawned(new_mob: Gd<Node3D>);
    // Spawn new mobs when timer signal is sent
    fn on_timer_timeout_spawn_mob(&mut self){
        // Spawn mob scene
        // TODO: Add global none placeholder for scenes
        // Try to get the entity scene to spawn
        let entity_to_spawn = self.entity_to_spawn.clone();
        let try_get_entity = entity_to_spawn.ok_or(self.base().get_name());
        
        match try_get_entity{
            Ok(e) => {
                // Marker for spawn location
                let marker_3d = self.base().get_node_as::<Marker3D>("MobSpawnMarker3D");
                // HACK: No way to let user know (in the GUI) if the node doesn't inherit Node3D
                // Spawn mob
                let mut new_child = e.instantiate_as::<Node3D>();
                new_child.set_position(marker_3d.get_position());
                self.base_mut().add_child(&new_child);
                self.signals().on_mob_spawned().emit(&new_child); // Emit for UI
            }
            Err(e) => {
                godot_warn!("ERROR: Spawner \"{e}\" failed to spawn!");
            }
        }

    }

}

#[godot_api]
pub impl INode3D for MobSpawner3D {
    fn init(base: Base<Node3D>) -> Self {
        Self { 
            entity_to_spawn: None,
            base
         }
    }

    fn ready(&mut self) {
        // Signal setup
        // Spawn new mobs when timer signal is sent
        // Self ref
        let main = self.to_gd();

        let mut spawn_timer = self.base().get_node_as::<Timer>("MobSpawnTimer");
        spawn_timer.signals().timeout().connect_other(&main, Self::on_timer_timeout_spawn_mob);

    }
}
