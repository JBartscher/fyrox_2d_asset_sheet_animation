Instead of relying on sprite sheet animations, I propose using individual components that are animated at runtime.

## Sprite Sheet

Each image contains the complete _Entity_ that should be animated. The animation contains _n_ images that are flipped through like a flipbook. Animations loop and restart after the last image.

![sprite sheet](./sprite_sheet.png)

### Disadvantages

- Size is determined by the largest _Entity_ in an animation. Adding a new large _Entity_ requires resizing existing Entities. Smaller Entities take up more space than needed.
- Hard and tedious to draw for beginners.
- Duration is bound to image count and playback speed.
- Smoother animations require a lot of frames.

### Advantages

- Conceptually very straightforward.
- Can be implemented with basic engine features.
- Can combine multiple interactions into a single frame.
- Changing animation speed is very easy.

## Asset Sheet

An asset-sheet-based animation uses multiple smaller components that are animated via their basic component attributes: _Position_, _Rotation_, and _Scaling/Skewing_. Combining multiple components allows for complex and visually appealing animations. For each attribute, keyframes are set, and the animation interpolates the attribute state over time.

![asset sheet](./doc/asset_sheet.png)

### Disadvantages

- Makes effects that modify the complete sprite (e.g., shaders) more complex, since each component needs to be modified, or you need to use [Mesh Combining](https://docs.rs/fyrox/latest/i686-pc-windows-msvc/fyrox/scene/mesh/struct.MeshBuilder.html).
- Conceptually more advanced. Requires some sort of animation player or bone animation system.
- For complex animations (eye motion, faces, fingers), each part needs to be a separate component.
- Often done via [IK and FK bones](https://de.wikipedia.org/wiki/FK-_und_IK-Rigging), which are **not** available in fyrox right now.
- No atlas texture in fyrox yet. Cut atlas texture with tools like [TexturePacker]()

### Advantages

- If an animation or sprite needs to change ⇒ no redraw of existing animations.
- Hand-drawn animations don’t forgive mistakes—drawing is extremely tedious for newcomers. Asset-based animations can be tweaked visually.
- Asset sheets based on vector graphics are extremely forgiving while drawing. Brush strokes are not final and can be _changed_ instead of _repeated_.
- Vector graphics scale seamlessly ⇒ changing the size of the game/objects/characters is easy.
- The size of individual components can be variable.
- Individual interpolated _attributes_ can use easing functions, which can also be drawn (using curves).
- Should support [Animation Blending*](https://chatgpt.com/c/%5BAdvantages%5D\(https://fyrox-book.github.io/animation/blending.html\))

## Proposal

Use individual, hand-drawn images of limbs, torso, and head in different directions (side, up, down). Create animations for **Walk** and **Idle** states. Use the fyrox animation player.

![skitze](./Skitze.png)

### Ticket Ideas

#### Set up animation of torso, head, and feet for asset-based animation

Draw and animate the player character using individual components.

##### Advancements
- Add facial expressions.
- Separate the torso into a base and “individualization” (e.g., color or an image on a shirt).
    - Add character-individualization UI.
    - Sync via network.
- Different torso sprites.

#### Animate hands to follow cursor direction in a bounding box

Hands could be simple circles that rotate in the direction of the mouse.

![hand_rotation](./hand_rotation.gif)

This would allow interactable objects to have an interaction method.

##### Advancements
- Keep hands in a bounding box and replace simple rotation with “mouse follow”.
- Slightly rotate the head in the direction of the mouse look.
- Sync hand state over the network.
    - Batch hand movements and sync hand state so you don’t track individual movements.

#### Advanced torso and head animation with damped oscillator

Add “juice” by animating the torso and head with a [harmonically damped oscillator](https://en.wikipedia.org/wiki/Harmonic_oscillator).

For the head and torso, a simple “stretch and skew” animation is sufficient, but angling the body in relation to player speed/acceleration can really improve game feel.

[Example in Godot](https://www.youtube.com/watch?v=YBgCUQVDRkw)

![damped_oscillator](./damped_oscillator.gif)

##### Advancements
- Add acceleration to the player.
- sync animation