import { BufferAttribute, BufferGeometry } from "three";

/** Reads the buffers made by `voxed_core::mesh::to_buffers`, which describes their layout. */
export function modelGeometry(bytes: ArrayBuffer): BufferGeometry {
	const [vertices, indices] = new Uint32Array(bytes, 0, 2);
	const colors = 8 + vertices * 12;
	const triangles = colors + vertices * 4;
	const geometry = new BufferGeometry();
	geometry.setAttribute(
		"position",
		new BufferAttribute(new Float32Array(bytes, 8, vertices * 3), 3),
	);
	geometry.setAttribute(
		"color",
		new BufferAttribute(new Uint8Array(bytes, colors, vertices * 4), 4, true),
	);
	geometry.setIndex(new BufferAttribute(new Uint32Array(bytes, triangles, indices), 1));
	return geometry;
}
