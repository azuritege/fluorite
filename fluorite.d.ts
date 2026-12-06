/* tslint:disable */
/* eslint-disable */

export function add(left: number, right: number): number;

/**
 * Initializes the renderer on `canvas` and starts a `requestAnimationFrame`
 * loop that draws the current scene.
 */
export function initialize(canvas: HTMLCanvasElement): void;

/**
 * Sets the world position at the top-left of the canvas. A scene's `camera`
 * object with a `position` overrides this; see `setScene`.
 */
export function setCameraPos(x: number, y: number): void;

/**
 * Sets the camera rotation in radians, around the center of the canvas.
 */
export function setCameraRotation(radians: number): void;

/**
 * Sets the zoom factor (1 = normal). Must be finite and greater than 0.
 */
export function setCameraZoom(zoom: number): void;

/**
 * Replaces the current scene.
 *
 * ```js
 * setScene({ objects: [{ name: "Object", components: [
 *     { type: "position",  data: { x: 10, y: 10 } },
 *     { type: "rectangle", data: { width: 50, height: 50 } },
 * ]}]});
 * ```
 *
 * Supported components: position, rectangle, circle, text, anchor, outline,
 * camera (zoom), scale, rotation (degrees), opacity, area, body and behavior. Missing fields use the
 * editor's defaults. `area` adds a collider, and `body` makes the object move
 * under gravity (see the physics module). On error the existing scene is left
 * untouched.
 *
 * A `behavior` component holds a script, run by fluorite: `Create` events run once
 * when the scene is set, `Update` events every frame (before physics), and `Destroy`
 * events when a script destroys the object. See the `script` module for the format.
 * Script errors are written to the console and stop that object's script.
 *
 * An object with a `camera` component drives the camera every frame (the
 * first one wins if there are several): its zoom always applies, its
 * `position` is the world point shown at the center of the canvas, and its
 * `rotation` (degrees) rotates the view. A camera object without a `position`
 * or `rotation` leaves those to `setCameraPos` / `setCameraRotation`, and it
 * overrides `setCameraZoom`.
 */
export function setScene(scene: any): void;
