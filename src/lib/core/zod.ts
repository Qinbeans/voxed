/** Import `z` from here, so that it is set up before any schema is made. */

import { z } from "zod";

// Compiling the schemas would need `eval`, which the content security policy blocks.
z.config({ jitless: true });

export { z };
