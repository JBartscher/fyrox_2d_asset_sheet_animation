use fyrox::core::algebra::Vector3;
use fyrox::core::color::Color;
use fyrox::event::Event;
use fyrox::keyboard::KeyCode;
use fyrox::plugin::error::GameResult;
use fyrox::scene::debug::Line;
use fyrox::core::reflect::{FieldMut, FieldMetadata, FieldRef, Reflect};
use fyrox::core::type_traits::prelude::*;
use fyrox::core::math::aabb::AxisAlignedBoundingBox;
use fyrox::script::{ScriptContext, ScriptTrait};
use fyrox::core::visitor::{Visit, VisitResult, Visitor};
use strum::{IntoEnumIterator, EnumIter};

#[derive(Visit, Reflect, Debug,Default, Clone, TypeUuidProvider, ComponentProvider)]
#[type_uuid(id = "4f2e4ac0-1cf9-4605-9829-a12749013a22")]
// implements serialization/deserialization functionality, it is used by the editor to save your object to a scene fil
#[visit(optional)]
pub struct Player;

impl ScriptTrait for Player {

    // Called once at initialization.
    fn on_init(&mut self, context: &mut ScriptContext) -> GameResult {
        Ok(())
    }

    // Put start logic - it is called when every other script is already initialized.
    fn on_start(&mut self, context: &mut ScriptContext) -> GameResult {
        Ok(())
    }

    // Called whenever there is an event from OS (mouse click, keypress, etc.)
    fn on_os_event(&mut self, _event: &Event<()>, context: &mut ScriptContext) -> GameResult {
        Ok(())
    }

    // Called every frame at fixed rate of 60 FPS.
    fn on_update(&mut self, context: &mut ScriptContext) -> GameResult {
        Ok(())
    }
}