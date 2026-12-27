import {
	Box3,
	Box3Helper,
	CanvasTexture,
	Color,
	Group,
	type LineBasicMaterial,
	Sprite,
	SpriteMaterial,
	Vector3,
} from "three";
import type { Bounds, Point, Shape } from "$lib/core/types";

const OUTLINE = 0xffffff;
const POINT = "#ff50dc";

function outline({ min, max }: Bounds, opacity: number): Box3Helper {
	const helper = new Box3Helper(
		new Box3(new Vector3(...min), new Vector3(...max)),
		new Color(OUTLINE),
	);
	const material = helper.material as LineBasicMaterial;
	material.transparent = true;
	material.opacity = opacity;
	material.depthTest = false;
	helper.renderOrder = 5;
	return helper;
}

/** Boxes around the selected shape, and fainter around all its copies. */
export function selectionOutline(shape: Shape | null): Group {
	const group = new Group();
	if (!shape) return group;
	group.add(outline(shape.first, 0.9));
	if (shape.mirror || shape.repeat) group.add(outline(shape.bounds, 0.3));
	return group;
}

const LABEL_HEIGHT = 32;

/** A cross and the point's name. `userData.pixels` is its size on screen. */
function pointLabel(point: Point): Sprite {
	const canvas = document.createElement("canvas");
	const pen = canvas.getContext("2d");
	const font = "600 20px sans-serif";
	if (pen) pen.font = font;
	const text = pen?.measureText(point.name).width ?? 0;
	canvas.width = LABEL_HEIGHT + Math.ceil(text) + 6;
	canvas.height = LABEL_HEIGHT;
	if (pen) {
		pen.font = font;
		pen.lineJoin = "round";
		const middle = LABEL_HEIGHT / 2;
		const cross = () => {
			pen.beginPath();
			pen.moveTo(middle, 4);
			pen.lineTo(middle, LABEL_HEIGHT - 4);
			pen.moveTo(4, middle);
			pen.lineTo(LABEL_HEIGHT - 4, middle);
			pen.stroke();
		};
		pen.strokeStyle = "#141418";
		pen.lineWidth = 6;
		cross();
		pen.lineWidth = 4;
		pen.strokeText(point.name, LABEL_HEIGHT, 23);
		pen.strokeStyle = POINT;
		pen.fillStyle = POINT;
		pen.lineWidth = 3;
		cross();
		pen.fillText(point.name, LABEL_HEIGHT, 23);
	}
	const material = new SpriteMaterial({ map: new CanvasTexture(canvas), depthTest: false });
	const sprite = new Sprite(material);
	// The cross, not the middle of the picture, marks the place.
	sprite.center.set(LABEL_HEIGHT / 2 / canvas.width, 0.5);
	sprite.position.set(...point.position);
	sprite.renderOrder = 8;
	sprite.userData.pixels = [canvas.width / 2, canvas.height / 2];
	return sprite;
}

export function pointLabels(points: readonly Point[]): Group {
	const group = new Group();
	for (const point of points) group.add(pointLabel(point));
	return group;
}

/** Keep labels the same size on screen. */
export function sizeLabels(labels: Group, voxelsPerPixel: number): void {
	for (const label of labels.children) {
		const [width, height] = label.userData.pixels as [number, number];
		label.scale.set(width * voxelsPerPixel, height * voxelsPerPixel, 1);
	}
}

export function disposeAll(group: Group): void {
	group.traverse((object) => {
		if (object instanceof Sprite) {
			object.material.map?.dispose();
			object.material.dispose();
		} else if (object instanceof Box3Helper) object.dispose();
	});
}
