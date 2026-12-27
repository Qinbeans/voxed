import {
	AxesHelper,
	Box3,
	ColorManagement,
	GridHelper,
	Group,
	LinearSRGBColorSpace,
	Mesh,
	MeshBasicMaterial,
	OrthographicCamera,
	Raycaster,
	Scene,
	Vector2,
	Vector3,
	WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import type { Bounds, PartPlaces, Point, Shape, Vec3 } from "$lib/core/types";
import { type ViewName, viewDirection } from "./angles";
import type { AxisPixels, Handle, Pixels } from "./drag";
import { Handles } from "./handles";
import { partGeometries } from "./modelMesh";
import {
	agentMarks,
	disposeAll,
	fadeMarks,
	pointLabels,
	selectionOutline,
	sizeLabels,
} from "./overlays";
import { pixelRatio, snapGrid, wobble } from "./ps1";

// Colours come from the core already shaded, and are shown exactly as they are.
ColorManagement.enabled = false;

const BACKGROUND = 0x626874;
const HANDLE_PIXELS = 11;
/** Further than any model reaches, so that nothing is clipped. */
const DISTANCE = 4000;
/** How long a mark where an agent did something takes to fade, in milliseconds. */
const MARK_TIME = 1200;
/** A press that moves less than this is a click. */
const CLICK_PIXELS = 4;

/** What an empty project is given to look at. */
const NOTHING: Bounds = { min: [-12, -12, 0], max: [12, 12, 12] };

const boxOf = ({ min, max }: Bounds) => new Box3(new Vector3(...min), new Vector3(...max));

export interface SceneEvents {
	/** The cell that was clicked, or null beside the model. */
	pick(cell: Vec3 | null): void;
	/** `moved` counts from where the drag began. */
	drag(handle: Handle, moved: Pixels, axes: AxisPixels): void;
	dragEnd(keep: boolean): void;
}

/** The 3D view. It draws what it is given and reports what is done to it. */
export class ModelView {
	readonly #renderer: WebGLRenderer;
	readonly #scene = new Scene();
	readonly #camera = new OrthographicCamera(-1, 1, 1, -1, 0.1, DISTANCE * 2);
	readonly #controls: OrbitControls;
	/** One mesh for each part, in the project's order. */
	readonly #model = new Group();
	readonly #paint = new MeshBasicMaterial({ vertexColors: true });
	/** The same, wobbling as on a PS1. */
	readonly #wobbly = new MeshBasicMaterial({ vertexColors: true });
	readonly #grid = new Vector2();
	#ps1 = false;
	/** Where each part stands, or null when all are as modelled. */
	#places: PartPlaces | null = null;
	/** Around everything a clip reaches. */
	#reach: Bounds | null = null;
	readonly #handles = new Handles();
	readonly #events: SceneEvents;
	readonly #resizes: ResizeObserver;
	#outline = new Group();
	#labels = new Group();
	#marks: { group: Group; since: number }[] = [];
	#bounds: Bounds | null = null;
	/** What the camera was last made to fit, for as long as it keeps up with a growing model. */
	#kept: Box3 | null = null;
	#frame = 0;
	#press: { at: Pixels; handle: Handle | null } | null = null;

	constructor(canvas: HTMLCanvasElement, events: SceneEvents) {
		this.#events = events;
		this.#renderer = new WebGLRenderer({ canvas, antialias: true });
		this.#renderer.outputColorSpace = LinearSRGBColorSpace;
		this.#renderer.setClearColor(BACKGROUND);
		wobble(this.#wobbly, this.#grid);

		const floor = new GridHelper(64, 8, 0x4a4f59, 0x565c67);
		floor.rotation.x = Math.PI / 2;
		const axes = new AxesHelper(12).setColors(0xeb5a50, 0x6ed264, 0x64a0ff);
		this.#scene.add(floor, axes, this.#model, this.#outline, this.#labels, this.#handles.group);

		// Before the controls, which remember which way is up.
		this.#camera.up.set(0, 0, 1);
		this.#controls = new OrbitControls(this.#camera, canvas);
		this.#controls.addEventListener("change", () => this.#redraw());
		this.#controls.addEventListener("start", () => {
			this.#kept = null;
		});

		// In the capture phase, to stop the controls from turning the view during a drag.
		canvas.addEventListener("pointerdown", this.#onDown, { capture: true });
		canvas.addEventListener("pointermove", this.#onMove);
		canvas.addEventListener("pointerup", this.#onUp);
		canvas.addEventListener("pointercancel", this.#onCancel);
		this.#resizes = new ResizeObserver(() => this.#resize());
		this.#resizes.observe(canvas);
		this.#resize();
		this.look("threeQuarter");
	}

	setModel(bytes: ArrayBuffer | null, bounds: Bounds | null): void {
		this.#clearModel();
		for (const geometry of bytes ? partGeometries(bytes) : []) {
			const mesh = new Mesh(geometry, this.#ps1 ? this.#wobbly : this.#paint);
			mesh.matrixAutoUpdate = false;
			this.#model.add(mesh);
		}
		this.#placeParts();
		this.#bounds = bounds;
		if (this.#kept && bounds && !this.#kept.containsBox(boxOf(bounds))) {
			this.look(null);
			this.#kept = boxOf(bounds);
		}
		this.#redraw();
	}

	/**
	 * Stand the parts somewhere else, or with null as they are modelled. Outlines, handles and
	 * points are where the model was made, so they are hidden meanwhile.
	 */
	setPlaces(places: PartPlaces | null, reach: Bounds | null): void {
		this.#places = places;
		this.#reach = reach;
		this.#placeParts();
		this.#showOverlays();
		this.#redraw();
	}

	setSelection(shape: Shape | null): void {
		this.#outline = this.#replace(this.#outline, selectionOutline(shape));
		this.#handles.show(shape);
		this.#showOverlays();
		this.#redraw();
	}

	setPoints(points: readonly Point[]): void {
		this.#labels = this.#replace(this.#labels, pointLabels(points));
		this.#showOverlays();
		this.#redraw();
	}

	/** Show the model roughly as a PS1 would draw it, or as it is. */
	setPs1(on: boolean): void {
		this.#ps1 = on;
		for (const mesh of this.#model.children) {
			(mesh as Mesh).material = on ? this.#wobbly : this.#paint;
		}
		// Large pixels, not a blur.
		this.#renderer.domElement.style.imageRendering = on ? "pixelated" : "";
		this.#showOverlays();
		this.#resize();
	}

	/** Point out where an agent did something, for a moment. */
	flash(places: readonly Bounds[]): void {
		if (this.#places) return;
		const group = agentMarks(places);
		this.#scene.add(group);
		const now = performance.now();
		// One step soon after the other: older marks make way, or they would pile up.
		for (const mark of this.#marks) mark.since -= (MARK_TIME - (now - mark.since)) / 2;
		this.#marks.push({ group, since: now });
		this.#redraw();
	}

	/**
	 * Look at a project that was just opened or started. While a new one is being built, the
	 * view makes room for it, until the person looks from somewhere else.
	 */
	begin(isNew: boolean): void {
		this.look("threeQuarter");
		if (isNew) this.#kept = boxOf(this.#bounds ?? NOTHING);
	}

	/** Look from a named place, or from where one is, with the whole model in view. */
	look(from: ViewName | null): void {
		this.#kept = null;
		const { min, max } = this.#reach ?? this.#bounds ?? NOTHING;
		const middle = new Vector3(...min).add(new Vector3(...max)).multiplyScalar(0.5);
		const size = new Vector3(...max).sub(new Vector3(...min));
		const direction = from
			? viewDirection(from)
			: this.#camera.position.clone().sub(this.#controls.target).normalize();
		this.#controls.target.copy(middle);
		this.#camera.position.copy(middle).addScaledVector(direction, DISTANCE);
		// The diagonal fits from every side.
		const canvas = this.#renderer.domElement;
		const room = Math.min(canvas.clientWidth, canvas.clientHeight) || 1;
		this.#camera.zoom = (room * 0.8) / Math.max(size.length(), 4);
		this.#camera.updateProjectionMatrix();
		this.#controls.update();
		this.#redraw();
	}

	/** Stop a drag and put everything back. */
	cancelDrag(): boolean {
		if (!this.#press?.handle) return false;
		this.#press = null;
		this.#events.dragEnd(false);
		return true;
	}

	dispose(): void {
		for (const { group } of this.#marks) disposeAll(group);
		cancelAnimationFrame(this.#frame);
		this.#resizes.disconnect();
		this.#controls.dispose();
		this.setSelection(null);
		this.setPoints([]);
		cancelAnimationFrame(this.#frame);
		this.#clearModel();
		this.#paint.dispose();
		this.#wobbly.dispose();
		this.#renderer.dispose();
	}

	#clearModel(): void {
		for (const mesh of this.#model.children) (mesh as Mesh).geometry.dispose();
		this.#model.clear();
	}

	#placeParts(): void {
		for (const [number, mesh] of this.#model.children.entries()) {
			const place = this.#places?.[number];
			if (place) mesh.matrix.set(...place, 0, 0, 0, 1);
			else mesh.matrix.identity();
			mesh.matrixWorldNeedsUpdate = true;
		}
	}

	#showOverlays(): void {
		const visible = this.#places === null;
		this.#outline.visible = visible;
		// Unreadable in so few pixels.
		this.#labels.visible = visible && !this.#ps1;
		this.#handles.group.visible = visible;
	}

	#replace(old: Group, next: Group): Group {
		this.#scene.remove(old);
		disposeAll(old);
		this.#scene.add(next);
		return next;
	}

	/** One unit of the camera is one pixel, so its zoom is the pixels to a voxel. */
	#resize(): void {
		const { clientWidth: width, clientHeight: height } = this.#renderer.domElement;
		if (width === 0 || height === 0) return;
		const screen = window.devicePixelRatio;
		const ratio = this.#ps1 ? pixelRatio(height, screen) : screen;
		snapGrid(width, height, ratio, this.#grid);
		this.#renderer.setPixelRatio(ratio);
		this.#renderer.setSize(width, height, false);
		this.#camera.left = -width / 2;
		this.#camera.right = width / 2;
		this.#camera.top = height / 2;
		this.#camera.bottom = -height / 2;
		this.#camera.updateProjectionMatrix();
		this.#redraw();
	}

	/** Draw once, soon. Nothing is drawn while nothing changes. */
	#redraw(): void {
		if (this.#frame) return;
		this.#frame = requestAnimationFrame(() => {
			this.#frame = 0;
			const voxelsPerPixel = 1 / this.#camera.zoom;
			const towards = this.#camera.position.clone().sub(this.#controls.target).normalize();
			this.#handles.place(HANDLE_PIXELS * voxelsPerPixel, towards);
			this.#fadeMarks();
			sizeLabels(this.#labels, voxelsPerPixel);
			this.#renderer.render(this.#scene, this.#camera);
		});
	}

	/** Draws on for as long as there are marks. */
	#fadeMarks(): void {
		const now = performance.now();
		this.#marks = this.#marks.filter(({ group, since }) => {
			const strength = 1 - (now - since) / MARK_TIME;
			if (strength > 0) {
				fadeMarks(group, strength);
				return true;
			}
			this.#scene.remove(group);
			disposeAll(group);
			return false;
		});
		if (this.#marks.length > 0) this.#redraw();
	}

	#rayAt(event: PointerEvent): Raycaster {
		const canvas = this.#renderer.domElement;
		const place = new Vector2(
			(event.offsetX / canvas.clientWidth) * 2 - 1,
			1 - (event.offsetY / canvas.clientHeight) * 2,
		);
		const ray = new Raycaster();
		this.#camera.updateMatrixWorld();
		ray.setFromCamera(place, this.#camera);
		return ray;
	}

	#handleAt(event: PointerEvent): Handle | null {
		if (this.#places) return null;
		const [hit] = this.#rayAt(event).intersectObjects(this.#handles.meshes);
		return hit ? this.#handles.handleOf(hit.object) : null;
	}

	#cellAt(event: PointerEvent): Vec3 | null {
		const [hit] = this.#rayAt(event).intersectObject(this.#model);
		if (!hit?.face) return null;
		// Half a voxel into the face that was hit is the middle of its cell.
		const modelled = hit.object.worldToLocal(hit.point);
		const { x, y, z } = modelled.addScaledVector(hit.face.normal, -0.5);
		return [Math.floor(x), Math.floor(y), Math.floor(z)];
	}

	#axisPixels(): AxisPixels {
		const right = new Vector3().setFromMatrixColumn(this.#camera.matrixWorld, 0);
		const up = new Vector3().setFromMatrixColumn(this.#camera.matrixWorld, 1);
		const zoom = this.#camera.zoom;
		const seen = (axis: number): Pixels => [
			right.getComponent(axis) * zoom,
			-up.getComponent(axis) * zoom,
		];
		return [seen(0), seen(1), seen(2)];
	}

	#onDown = (event: PointerEvent): void => {
		if (event.button !== 0) return;
		const handle = this.#handleAt(event);
		this.#press = { at: [event.offsetX, event.offsetY], handle };
		if (!handle) return;
		event.stopImmediatePropagation();
		this.#renderer.domElement.setPointerCapture(event.pointerId);
	};

	#onMove = (event: PointerEvent): void => {
		if (this.#press?.handle) {
			const [x, y] = this.#press.at;
			const moved: Pixels = [event.offsetX - x, event.offsetY - y];
			this.#events.drag(this.#press.handle, moved, this.#axisPixels());
		} else if (event.buttons === 0) {
			const handle = this.#handleAt(event);
			this.#handles.highlight(handle);
			this.#renderer.domElement.style.cursor = handle ? "grab" : "";
			this.#redraw();
		}
	};

	#onUp = (event: PointerEvent): void => {
		const press = this.#press;
		this.#press = null;
		if (!press || event.button !== 0) return;
		if (press.handle) {
			this.#events.dragEnd(true);
			return;
		}
		const moved = Math.hypot(event.offsetX - press.at[0], event.offsetY - press.at[1]);
		if (moved < CLICK_PIXELS) this.#events.pick(this.#cellAt(event));
	};

	#onCancel = (): void => {
		if (!this.cancelDrag()) this.#press = null;
	};
}
