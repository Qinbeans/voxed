import { beforeEach, expect, it } from "vitest";
import type { Motion } from "$lib/core/types";
import { Player } from "./player.svelte";

const motion = (steps: number): Motion => ({
	frames: Array.from({ length: steps }, (_, step) => ({ at: step / 12, parts: [] })),
	bounds: null,
});
const clip = { name: "reload", duration: 1, loop: false, markers: [] };
const reload = { kind: "clip", name: "reload" } as const;

let player: Player;
beforeEach(() => {
	player = new Player();
	player.start(reload, motion(13), clip);
});

/** Screens refresh 60 times a second. */
function pass(seconds: number) {
	for (let n = 0; n < Math.round(seconds * 60); n++) player.advance(1000 / 60);
}

it("plays twelve steps a second and stays at the end", () => {
	pass(0.51);
	expect(player.step).toBe(6);
	pass(2);
	expect(player.step).toBe(12);
	expect(player.playing).toBe(false);
	player.toggle();
	expect([player.step, player.playing]).toEqual([0, true]);
});

it("goes slower, and repeats", () => {
	player.speed = "0.25";
	pass(1.02);
	expect(player.step).toBe(3);
	player.speed = "1";
	player.loop = true;
	pass(1);
	expect(player.step).toBe(2);
	expect(player.playing).toBe(true);
});

it("stops where one looks, and never beyond the ends", () => {
	player.seek(5);
	pass(1);
	expect([player.step, player.playing]).toEqual([5, false]);
	player.seek(-1);
	expect(player.step).toBe(0);
	player.seek(99);
	expect(player.step).toBe(12);
});

it("goes on when the clip is changed, also when it is shorter", () => {
	pass(0.51);
	player.update(motion(25));
	expect([player.step, player.playing]).toEqual([6, true]);
	player.update(motion(4));
	expect(player.step).toBe(3);
});
