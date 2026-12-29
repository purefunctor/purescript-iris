import { partialBind } from "./index.js";

export const initialFailure = (() => {
  try {
    partialBind({})("Empty");
    return "no error";
  } catch (error) {
    return String(error);
  }
})();
