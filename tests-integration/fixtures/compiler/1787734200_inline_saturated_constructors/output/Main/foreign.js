import { records, repeated } from "./index.js";

const first = records(n => n)[0];
export const duringInitialization = repeated(n => n * first.current)[2];
