//! Game project.
#[allow(unused_imports)]
use fyrox::graph::prelude::*;
use fyrox::{
    core::{pool::Handle, reflect::prelude::*, visitor::prelude::*}, event::Event, gui::{UiNode, UserInterface, button::ButtonMessage, message::UiMessage}, plugin::{Plugin, PluginContext, PluginRegistrationContext, error::GameResult},
};

// Re-export the engine.
pub use fyrox;

use crate::scripts::gizmo::GizmoMessage;

// module for your game scripts
mod scripts;

#[derive(Default, Visit, Reflect, Debug)]
#[reflect(non_cloneable)]
pub struct Game {
    gizmo_ui: GizmoUi
 }

#[derive(Default, Visit, Reflect, Clone, Debug)]
pub struct GizmoUi {
    next_button: Handle<UiNode>,
    previous_button: Handle<UiNode>,
}

impl Plugin for Game {
    fn register(&self, context: PluginRegistrationContext) -> GameResult {
        let script_constructors = &context.serialization_context.script_constructors;
        script_constructors.add::<scripts::player::Player>("Player");
         script_constructors.add::<scripts::gizmo::Gizmo>("Gizmo");
        Ok(())
    }

    fn init(&mut self, scene_path: Option<&str>, mut context: PluginContext) -> GameResult {
        context.load_scene_or_ui::<Self>(scene_path.unwrap_or("data/main.rgs"));

        context.load_ui("data/UI/gizmo.ui", |result, game: &mut Game, ctx| {
            let ui = result?.payload;

            game.gizmo_ui.next_button = ui.find_handle_by_name_from_root("NextButton");
            game.gizmo_ui.previous_button = ui.find_handle_by_name_from_root("PreviousButton");

            ctx.user_interfaces.add(ui);
            Ok(())
        });

        Ok(())
    }

    fn on_deinit(&mut self, _context: PluginContext) -> GameResult {
        // Do a cleanup here.
        Ok(())
    }

    fn update(&mut self, _context: &mut PluginContext) -> GameResult {
        // Add your global update code here.
        Ok(())
    }

    fn on_os_event(
        &mut self,
        _event: &Event<()>,
        _context: PluginContext,
    ) -> GameResult {
        // Do something on OS event here.
        Ok(())
    }

    fn on_ui_message(
        &mut self,
        context: &mut PluginContext,
        message: &UiMessage,
        _ui_handle: Handle<UserInterface>
    ) -> GameResult {

        let Some(scripted_scene) = context.script_processor.scripted_scenes.first() else {
            return Ok(());
        };
        let message_sender = scripted_scene.message_sender.clone();

        if let Some(ButtonMessage::Click) = message.data_from(self.gizmo_ui.next_button) {
            println!("send NEXT gizmo");
            message_sender.send_global(GizmoMessage::Next);
        }

        if let Some(ButtonMessage::Click) = message.data_from(self.gizmo_ui.previous_button) {
            println!("send PREVIOUS gizmo");
            message_sender.send_global(GizmoMessage::Previous);
        }
        
        Ok(())
    }
}