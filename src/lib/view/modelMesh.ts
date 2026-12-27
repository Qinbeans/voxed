import { BufferAttribute, BufferGeometry, Sphere } from "three";

const HEADER = 12;

/**
 * Reads the buffers made by `voxed_core::mesh::to_buffers`, which describes their layout. Each
 * part gets a geometry of its own that draws its share of the same buffers.
 */
export function partGeometries(bytes: ArrayBuffer): BufferGeometry[] {
	if (bytes.byteLength < HEADER) return [];
	const [vertices, indices, parts] = new Uint32Array(bytes, 0, 3);
	const colors = HEADER + vertices * 12;
	const triangles = colors + vertices * 4;
	const position = new BufferAttribute(new Float32Array(bytes, HEADER, vertices * 3), 3);
	const color = new BufferAttribute(new Uint8Array(bytes, colors, vertices * 4), 4, true);
	const index = new BufferAttribute(new Uint32Array(bytes, triangles, indices), 1);
	const counts = new Uint32Array(bytes, triangles + indices * 4, parts);
	// Around the whole model, so worked out once.
	let sphere: Sphere | null = null;
	let start = 0;
	return Array.from(counts, (count) => {
		const geometry = new BufferGeometry();
		geometry.setAttribute("position", position);
		geometry.setAttribute("color", color);
		geometry.setIndex(index);
		geometry.setDrawRange(start, count);
		start += count;
		if (!sphere && vertices > 0) {
			geometry.computeBoundingSphere();
			sphere = geometry.boundingSphere;
		}
		geometry.boundingSphere = sphere ?? new Sphere();
		return geometry;
	});
}
