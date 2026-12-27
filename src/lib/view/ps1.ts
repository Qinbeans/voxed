/** The model roughly as a PS1 would draw it: few pixels, and vertices that wobble. */

import { type Material, Vector2 } from "three";

/** Lines of pixels, whatever the size of the view. */
export const LINES = 240;

/** How many pixels to draw for each of the screen's, in a view this tall. */
export function pixelRatio(height: number, ofScreen: number): number {
	return Math.min(LINES / height, ofScreen);
}

/**
 * The grid that vertices snap to is that of the drawn pixels, as on a PS1. A coarser one tears
 * finely made models apart. These are its cells from the middle of the view to the right and top.
 */
export function snapGrid(width: number, height: number, ratio: number, into = new Vector2()) {
	return into.set(width, height).multiplyScalar(ratio / 2);
}

/**
 * Make a material move each vertex to the nearest corner of the grid on screen. As the view
 * turns or a part moves, edges then jump and do not glide. `grid` may be changed later.
 */
export function wobble(material: Material, grid: Vector2): void {
	material.onBeforeCompile = (shader) => {
		shader.uniforms.snapGrid = { value: grid };
		shader.vertexShader = `uniform vec2 snapGrid;\n${shader.vertexShader}`.replace(
			"#include <project_vertex>",
			`#include <project_vertex>
			gl_Position.xy = floor(gl_Position.xy / gl_Position.w * snapGrid + 0.5)
				/ snapGrid * gl_Position.w;`,
		);
	};
}
