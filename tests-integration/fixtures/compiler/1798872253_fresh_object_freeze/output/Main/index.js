import "../Foreign.Object/index.js";
import "../Foreign.Object.ST/index.js";
import { _copyST as Foreign_Object__copyST } from "../Foreign.Object/foreign.js";
export function other(input) {
  return () => {
    ({});
    return Foreign_Object__copyST(input)();
  };
}
export const fresh = (() => {
  return () => {
    return {};
  };
})();
