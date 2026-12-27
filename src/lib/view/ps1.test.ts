import {
	MeshBasicMaterial,
	ShaderLib,
	Vector2,
	type WebGLProgramParametersWithUniforms,
} from "three";
import { expect, it } from "vitest";
import { pixelRatio, snapGrid, wobble } from "./ps1";

it("draws 240 lines, and never more than the screen has", () => {
	expect(pixelRatio(720, 1)).toBeCloseTo(1 / 3);
	expect(pixelRatio(720, 2)).toBeCloseTo(1 / 3);
	expect(pixelRatio(120, 1)).toBe(1);
});

it("snaps to the drawn pixels", () => {
	// 320 by 240 drawn, so that many cells across the view.
	expect(snapGrid(960, 720, 1 / 3).toArray()).toEqual([160, 120]);
});

it("moves vertices onto the grid in the shader that three draws with", () => {
	const material = new MeshBasicMaterial();
	const grid = new Vector2(80, 60);
	wobble(material, grid);
	const shader = {
		uniforms: {} as Record<string, { value: unknown }>,
		vertexShader: ShaderLib.basic.vertexShader,
	};
	material.onBeforeCompile(shader as WebGLProgramParametersWithUniforms, null as never);
	expect(shader.uniforms.snapGrid.value).toBe(grid);
	expect(shader.vertexShader).toContain("* snapGrid + 0.5)");
});
