import {
	AxesHelper,
	BufferGeometry,
	ColorManagement,
	GridHelper,
	Group,
	LinearSRGBColorSpace,
	type Material,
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
import type { Bounds, Point, Shape, Vec3 } from "$lib/core/types";
import { type ViewName, viewDirection } from "./angles";
import type { AxisPixels, Handle, Pixels } from "./drag";
import { Handles } from "./handles";
import { modelGeometry } from "./modelMesh";
import { disposeAll, pointLabels, selectionOutline, sizeLabels } from "./overlays";

// Colours come from the core already shaded, and are shown exactly as they are.
ColorManagement.enabled = false;

const BACKGROUND = 0x626874;
const HANDLE_PIXELS = 11;
/** Further than any model reaches, so that nothing is clipped. */
const DISTANCE = 4000;
/** A press that moves less than this is a click. */
const CLICK_PIXELS = 4;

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
	readonly #model = new Mesh<BufferGeometry, Material>(
		new BufferGeometry(),
		new MeshBasicMaterial({ vertexColors: true }),
	);
	readonly #handles = new Handles();
	readonly #events: SceneEvents;
	readonly #resizes: ResizeObserver;
	#outline = new Group();
	#labels = new Group();
	#bounds: Bounds | null = null;
	#frame = 0;
	#press: { at: Pixels; handle: Handle | null } | null = null;

	constructor(canvas: HTMLCanvasElement, events: SceneEvents) {
		this.#events = events;
		this.#renderer = new WebGLRenderer({ canvas, antialias: true });
		this.#renderer.outputColorSpace = LinearSRGBColorSpace;
		this.#renderer.setClearColor(BACKGROUND);

		const floor = new GridHelper(64, 8, 0x4a4f59, 0x565c67);
		floor.rotation.x = Math.PI / 2;
		const axes = new AxesHelper(12).setColors(0xeb5a50, 0x6ed264, 0x64a0ff);
		this.#scene.add(floor, axes, this.#model, this.#outline, this.#labels, this.#handles.group);

		// Before the controls, which remember which way is up.
		this.#camera.up.set(0, 0, 1);
		this.#controls = new OrbitControls(this.#camera, canvas);
		this.#controls.addEventListener("change", () => this.#redraw());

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
		this.#model.geometry.dispose();
		this.#model.geometry = bytes ? modelGeometry(bytes) : new BufferGeometry();
		this.#bounds = bounds;
		this.#redraw();
	}

	setSelection(shape: Shape | null): void {
		this.#outline = this.#replace(this.#outline, selectionOutline(shape));
		this.#handles.show(shape);
		this.#redraw();
	}

	setPoints(points: readonly Point[]): void {
		this.#labels = this.#replace(this.#labels, pointLabels(points));
		this.#redraw();
	}

	/** Look from a named place, or from where one is, with the whole model in view. */
	look(from: ViewName | null): void {
		const { min, max } = this.#bounds ?? { min: [-12, -12, 0], max: [12, 12, 12] };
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
		cancelAnimationFrame(this.#frame);
		this.#resizes.disconnect();
		this.#controls.dispose();
		this.setSelection(null);
		this.setPoints([]);
		cancelAnimationFrame(this.#frame);
		this.#model.geometry.dispose();
		this.#renderer.dispose();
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
		this.#renderer.setPixelRatio(window.devicePixelRatio);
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
			sizeLabels(this.#labels, voxelsPerPixel);
			this.#renderer.render(this.#scene, this.#camera);
		});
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
		const [hit] = this.#rayAt(event).intersectObjects(this.#handles.meshes);
		return hit ? this.#handles.handleOf(hit.object) : null;
	}

	#cellAt(event: PointerEvent): Vec3 | null {
		const [hit] = this.#rayAt(event).intersectObject(this.#model);
		if (!hit?.face) return null;
		// Half a voxel into the face that was hit is the middle of its cell.
		const { x, y, z } = hit.point.addScaledVector(hit.face.normal, -0.5);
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
