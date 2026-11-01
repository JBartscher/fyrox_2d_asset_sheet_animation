use fyrox::core::algebra::{Matrix4, Point3, Vector3};
use fyrox::core::color::Color;
use fyrox::core::math::frustum::Frustum;
use fyrox::event::Event;
use fyrox::keyboard::KeyCode;
use fyrox::plugin::error::GameResult;
use fyrox::scene::debug::Line;
use fyrox::core::reflect::{FieldMut, FieldMetadata, FieldRef, Reflect};
use fyrox::core::type_traits::prelude::*;
use fyrox::core::math::aabb::AxisAlignedBoundingBox;
use fyrox::script::{ScriptContext, ScriptMessageContext, ScriptMessagePayload, ScriptTrait};
use fyrox::core::visitor::{Visit, VisitResult, Visitor};
use fyrox::graph::SceneGraph;
use fyrox::gui::text::TextMessage;
use strum::{IntoEnumIterator, EnumIter};

#[derive(Visit, Reflect, Debug, Clone, TypeUuidProvider, ComponentProvider)]
#[type_uuid(id = "7a12f511-9d1a-4752-9f0c-e96ff4634063")]
// implements serialization/deserialization functionality, it is used by the editor to save your object
#[visit(optional)]
pub struct Gizmo{
    #[reflect(hidden)]
    #[visit(skip)]
    current_dbg_gizmo: DebugGizmo,
    #[reflect(hidden)]
    #[visit(skip)]
    dbg_gizmo_iter: DebugGizmoIter,
}

impl Default for Gizmo {
    fn default() -> Self {
        Self { 
            current_dbg_gizmo: Default::default(), 
            dbg_gizmo_iter: DebugGizmo::iter(),
        }
    }
}

#[derive(Debug, Reflect, Visit, EnumIter, Clone,Default)]
enum DebugGizmo {
    #[default]
    Line,
    Arrow,
    Triangle,
    Pyrimid,
    Rectangle,
    Sphere,    
    WireSphere,    
    SphereSection,
    AxisAlignedBoundingBox,
    Capsule,
    Circle, 
    CircleSegment,
    Cone,
    Cylinder,
    FlatCapsule,
    Frustrum,
    ObjectOrientedBoundingBox,
    Transform,
}

#[derive(Debug)]
pub enum GizmoMessage {
    Next,
    Previous,
    Current(String)
}
impl ScriptMessagePayload for GizmoMessage {}

impl Gizmo {
    fn display_current_gizmo(&self, context: &mut ScriptMessageContext) {
        println!("display current: {:?}",self.current_dbg_gizmo);
        context
            .message_sender
            .send_to_target(context.handle, GizmoMessage::Current(format!("{:?}", self.current_dbg_gizmo)));
    }
}

impl ScriptTrait for Gizmo {

    // Called once at initialization.
    fn on_init(&mut self, _context: &mut ScriptContext) -> GameResult {
        Ok(())
    }

    // Put start logic - it is called when every other script is already initialized.
    fn on_start(&mut self, context: &mut ScriptContext) -> GameResult {

        // Subscript to next messages.
        context.message_dispatcher.subscribe_to::<GizmoMessage>(context.handle);

        // set text with the current gizmo
        let ui = context.user_interfaces.first_mut();
            let text_handle = ui.find_handle_by_name_from_root("GizmoName");
            ui.send(text_handle, TextMessage::Text(format!("{:?}", self.current_dbg_gizmo)));
        Ok(())
    }

    fn on_message(
        &mut self,
        message: &mut dyn ScriptMessagePayload,
        context: &mut ScriptMessageContext,
    ) -> GameResult {

        if let Some(GizmoMessage::Next) = message.downcast_ref::<GizmoMessage>() {
            match self.dbg_gizmo_iter.next() {
                Some(gizmo) => self.current_dbg_gizmo = gizmo,
                None => {
                    // reset iter
                    self.dbg_gizmo_iter = DebugGizmo::iter();
                }
            }
            self.display_current_gizmo(context);
        }

        if let Some(GizmoMessage::Previous) = message.downcast_ref::<GizmoMessage>() {
            match self.dbg_gizmo_iter.next_back() {
                Some(gizmo) => self.current_dbg_gizmo = gizmo,
                None => {
                    // reset iter
                    self.dbg_gizmo_iter = DebugGizmo::iter();
                }
            }
            self.display_current_gizmo(context);
        }

        if let Some(GizmoMessage::Current(name)) = message.downcast_ref::<GizmoMessage>() {
            let ui = context.user_interfaces.first_mut();
            let text_handle = ui.find_handle_by_name_from_root("GizmoName");
            ui.send(text_handle, TextMessage::Text(name.clone()));
        }

        Ok(())
    }

    // Called whenever there is an event from OS (mouse click, keypress, etc.)
    fn on_os_event(&mut self, _event: &Event<()>, _context: &mut ScriptContext) -> GameResult {
        Ok(())
    }

    // Called every frame at fixed rate of 60 FPS.
    fn on_update(&mut self, context: &mut ScriptContext) -> GameResult {       
        // -- DEBUG DRAWING CONTEXT ---
        let self_position = context.scene.graph[context.handle].global_position();
        let transform = context.scene.graph[context.handle].global_transform();
        let drawing_context = &mut context.scene.drawing_context;

        drawing_context.clear_lines();
        match self.current_dbg_gizmo {
            DebugGizmo::Line => {
                let line= Line{
                    begin: Vector3::new(-0.5, 0.5, 0.0),
                    end: Vector3::new(0.5, 0.5, 0.0),
                    color: Color::GREEN_YELLOW
                };
                drawing_context.add_line(line);
            },
            DebugGizmo::Arrow => {
                // `draw_arrow` derives the head size from `radius` (head_radius = radius * 2,
                // head_height = radius * 4), so a radius of 0.5 blows the head up to 1.0/2.0 -
                // much bigger than the other ~0.5..1.5 unit gizmos. Use a slimmer radius instead.
                drawing_context.draw_arrow(8, Color::ORANGE, 1.0, 0.15, transform);
            },
            DebugGizmo::Triangle => {
                drawing_context.draw_triangle(
                    Vector3::new(-0.5, 0.5, 0.0),
                    Vector3::new(0.5, -0.5, 0.0),
                    Vector3::new(-0.5, -0.5, 0.0),
                     Color::LIGHT_GOLDEN_ROD_YELLOW
                    );
            },
            DebugGizmo::Pyrimid => {
                // All four base corners used to be the same point, collapsing the pyramid into
                // zero-area triangles. Give it an actual square base under an apex, sized like
                // the other ~0.5..1.5 unit gizmos (same footprint as the Cone).
                drawing_context.draw_pyramid(
                    Vector3::new(0.0, 1.0, 0.0),
                    Vector3::new(-0.5, -0.25, -0.5),
                    Vector3::new(0.5, -0.25, -0.5),
                    Vector3::new(0.5, 0.0, 0.5),
                    Vector3::new(-0.5, 0.0, 0.5),
                    Color::MEDIUM_VIOLET_RED,
                    transform
                );
            },
            DebugGizmo::Rectangle => {
                drawing_context.draw_rectangle(0.5, 0.5, transform, Color::MIDNIGHT_BLUE);
            },
            DebugGizmo::Sphere => {
                 drawing_context.draw_sphere(self_position, 10, 10, 1.0, Color::RED);
            },
            DebugGizmo::WireSphere => {
                drawing_context.draw_wire_sphere(self_position, 1.0, 8, Color::DARK_CYAN);
            },
            DebugGizmo::SphereSection => {
                drawing_context.draw_sphere_section(1.0, 
                    std::ops::Range { start: 0.0, end: 1.5},
                    4,
                    std::ops::Range { start: 1.5, end: 3.0},
                    4,
                    transform,
                    Color::DEEP_PINK);
            },
            DebugGizmo::AxisAlignedBoundingBox => {
                        let mut aabb = AxisAlignedBoundingBox::from_point(self_position);
                        aabb.inflate( Vector3::new(1.5, 1.5, 1.5));
                        drawing_context.draw_aabb(&aabb, Color::BLUE);
            },
            DebugGizmo::Circle => {
                drawing_context.draw_circle(self_position, 0.5, 9, transform, Color::ORCHID);
            },
            DebugGizmo::CircleSegment => {
                drawing_context.draw_circle_segment(self_position, 0.5, 9, 0.0, 4.5, transform, Color::DODGER_BLUE);
            },
            DebugGizmo::Cone => {
                drawing_context.draw_cone(10, 0.5, 1.0, transform, Color::YELLOW_GREEN, true);
            },
            DebugGizmo::Cylinder => {
                drawing_context.draw_cylinder(10, 0.5, 1.0, true, transform, Color::RED);
            },
            DebugGizmo::Capsule => {
                drawing_context.draw_capsule(0.5, 1.0, transform, Color::VIOLET);
            },
            DebugGizmo::FlatCapsule => {
                drawing_context.draw_flat_capsule(0.5, 1.0, 16, transform, Color::BLUE);
            },
            DebugGizmo::Frustrum => {
                // `Frustum::default()` spans 0.01..1024 world units, dwarfing the other gizmos
                // (which are all roughly 0.5..1.5 units), so build a small local frustum and
                // move it into place using the node's transform.
                let local_projection = Matrix4::new_perspective(1.0, std::f32::consts::FRAC_PI_3, 0.2, 1.0);
                let local_frustum = Frustum::from_view_projection_matrix(local_projection).unwrap();

                let corners = local_frustum.corners().map(|corner| transform.transform_point(&Point3::from(corner)).coords);
                let [left_top_front, left_bottom_front, right_bottom_front, right_top_front, left_top_back, left_bottom_back, right_bottom_back, right_top_back] = corners;

                let front = [left_top_front, right_top_front, right_bottom_front, left_bottom_front];
                let back = [left_top_back, right_top_back, right_bottom_back, left_bottom_back];

                for face in [front, back] {
                    for i in 0..face.len() {
                        drawing_context.add_line(Line {
                            begin: face[i],
                            end: face[(i + 1) % face.len()],
                            color: Color::YELLOW,
                        });
                    }
                }

                for (begin, end) in front.into_iter().zip(back) {
                    drawing_context.add_line(Line { begin, end, color: Color::YELLOW });
                }
            },
            DebugGizmo::ObjectOrientedBoundingBox => {
                let mut aabb = AxisAlignedBoundingBox::from_point(self_position);
                        aabb.inflate( Vector3::new(1.5, 1.5, 1.5));
                drawing_context.draw_oob(&aabb, transform, Color::CYAN);
            },
            DebugGizmo::Transform => {
                let matrix = Matrix4::identity();
                drawing_context.draw_transform(matrix);
            },
        }
        Ok(())
    }
}