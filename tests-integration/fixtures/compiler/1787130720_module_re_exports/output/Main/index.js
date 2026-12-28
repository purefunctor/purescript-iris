import * as Direct from "../Direct/index.js";
import * as Origin from "../Origin/index.js";
import * as Transitive from "../Transitive/index.js";
export const constructorValue = {
  tag: "Just",
  _1: 42 | 0
};
export const operatorValue = 23 | 0;
export const localCollision = Direct.append;
export const foreignResult = Origin.foreignValue;
export const hostileResult = Origin.await;
export const measured = 41 | 0;
export const transitiveMarker = Transitive.marker;
export { append } from "../Direct/index.js";
export { Just, "await", foreignValue, measure, visible } from "../Origin/index.js";
export { marker } from "../Transitive/index.js";
