import {
	BoxGeometry,
	type BufferGeometry,
	ConeGeometry,
	Group,
	Mesh,
	MeshBasicMaterial,
	SphereGeometry,
	Vector3,
} from "three";
import type { Shape, Vec3 } from "$lib/core/types";
import { DIRECTIONS } from "$lib/core/types";
import { axisOf, type Handle } from "./drag";

const AXIS_COLORS = [0xeb5a50, 0x6ed264, 0x64a0ff];
const END_COLOR = 0xffc83c;

const CUBE = new BoxGeometry(1, 1, 1);
const BALL = new SphereGeometry(0.65, 12, 8);
/** Pointing along +y, as three.js makes them. */
const ARROW = new ConeGeometry(0.6, 1.7, 12);

/** A handle's place: `anchor` in voxels, then `away` handle sizes further along its axis. */
interface Placed {
	mesh: Mesh<BufferGeometry, MeshBasicMaterial>;
	handle: Handle;
	/** The axis it slides along, hidden when that points at the viewer. */
	axis: number | null;
	anchor: Vector3;
	away: Vector3;
}

function handlesFor(shape: Shape): Placed[] {
	const { min, max } = shape.first;
	const middle = (axis: number) => (min[axis] + max[axis]) / 2;
	const placed: Placed[] = [];
	const put = (
		geometry: BufferGeometry,
		color: number,
		handle: Handle,
		axis: number | null,
		anchor: Vector3,
		away = new Vector3(),
	) => {
		// Always on top, so that handles inside the model can be reached.
		const material = new MeshBasicMaterial({ color, depthTest: false, transparent: true });
		const mesh = new Mesh(geometry, material);
		mesh.renderOrder = 10;
		placed.push({ mesh, handle, axis, anchor, away });
		return mesh;
	};
	const onSide = (axis: number, positive: boolean) => {
		const anchor = new Vector3(middle(0), middle(1), middle(2));
		return anchor.setComponent(axis, positive ? max[axis] : min[axis]);
	};

	for (const axis of [0, 1, 2]) {
		const away = new Vector3().setComponent(axis, 4.5);
		const color = AXIS_COLORS[axis];
		const arrow = put(ARROW, color, { kind: "move", axis }, axis, onSide(axis, true), away);
		arrow.quaternion.setFromUnitVectors(new Vector3(0, 1, 0), away.clone().normalize());
	}
	if (shape.size) {
		for (const side of DIRECTIONS) {
			const axis = axisOf(side);
			const anchor = onSide(axis, side[0] === "+");
			// A little outside, so that those of a small shape do not cover it and each other.
			const away = new Vector3().setComponent(axis, side[0] === "+" ? 1 : -1);
			put(CUBE, AXIS_COLORS[axis], { kind: "side", side }, axis, anchor, away);
		}
	}
	for (const end of ["from", "to"] as const) {
		const cell: Vec3 | undefined = shape[end];
		if (cell) put(BALL, END_COLOR, { kind: "end", end }, null, new Vector3(...cell).addScalar(0.5));
	}
	return placed;
}

/** The handles of the selected shape: arrows move it, cubes resize it, balls are line ends. */
export class Handles {
	readonly group = new Group();
	#placed: Placed[] = [];

	show(shape: Shape | null): void {
		for (const { mesh } of this.#placed) mesh.material.dispose();
		this.group.clear();
		this.#placed = shape ? handlesFor(shape) : [];
		for (const { mesh } of this.#placed) this.group.add(mesh);
	}

	/** Keep them the same size on screen. `size` is in voxels, `towards` points at the viewer. */
	place(size: number, towards: Vector3): void {
		for (const { mesh, axis, anchor, away } of this.#placed) {
			mesh.position.copy(anchor).addScaledVector(away, size);
			mesh.scale.setScalar(size);
			mesh.visible = axis === null || Math.abs(towards.getComponent(axis)) < 0.97;
		}
	}

	get meshes(): Mesh[] {
		return this.#placed.map(({ mesh }) => mesh).filter((mesh) => mesh.visible);
	}

	handleOf(mesh: unknown): Handle | null {
		return this.#placed.find((placed) => placed.mesh === mesh)?.handle ?? null;
	}

	/** Brighten the one under the mouse. */
	highlight(handle: Handle | null): void {
		for (const { mesh, handle: own } of this.#placed)
			mesh.material.opacity = own === handle ? 1 : 0.75;
	}
}
