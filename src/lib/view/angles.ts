import { Vector3 } from "three";

/** Named places to look from, as in `voxed_core::render::View`. */
export type ViewName = "front" | "right" | "top" | "threeQuarter";

/** The direction from the model to the viewer. */
export function viewDirection(view: ViewName): Vector3 {
	switch (view) {
		case "front":
			return new Vector3(0, -1, 0);
		case "right":
			return new Vector3(1, 0, 0);
		case "top":
			// A hair to the front, so that "up" on screen stays +y.
			return new Vector3(0, -1e-4, 1).normalize();
		case "threeQuarter": {
			const [yaw, pitch] = [35, 30].map((degrees) => (degrees * Math.PI) / 180);
			return new Vector3(
				Math.cos(pitch) * Math.sin(yaw),
				-Math.cos(pitch) * Math.cos(yaw),
				Math.sin(pitch),
			);
		}
	}
}
