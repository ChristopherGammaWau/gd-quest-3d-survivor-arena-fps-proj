use godot::prelude::*;
struct GodotRustExtension;


#[gdextension]
unsafe impl ExtensionLibrary for GodotRustExtension {}

// Scripts for entities
mod entities;
mod ui;
