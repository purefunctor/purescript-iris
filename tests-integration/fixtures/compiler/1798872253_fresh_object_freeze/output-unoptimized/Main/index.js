import * as Foreign_Object from "../Foreign.Object/index.js";
import "../Foreign.Object.ST/index.js";
export function other(input) {
  return () => {
    ({});
    return Foreign_Object.freezeST(input)();
  };
}
export const fresh = (() => {
  return () => {
    const object = {};
    return Foreign_Object.freezeST(object)();
  };
})();
