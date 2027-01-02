import * as $runtime from "../runtime.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Effect from "../Effect/index.js";
export const Blob = "Blob";
export const ArrayBuffer = "ArrayBuffer";
export function test(source) {
  return ((partialDict) => {
    return Data_Functor.mapFlipped(Effect.functorEffect)(source)((section48) => {
      return ((partialDict$1) => {
        if (section48 === "blob") {
          return "Blob";
        }
        if (section48 === "arraybuffer") {
          return "ArrayBuffer";
        }
        throw $runtime.patternFailure();
      })(partialDict);
    });
  })({});
}
function test_(partialDict) {
  return (value) => {
    if (value === "blob") {
      return "Blob";
    }
    if (value === "arraybuffer") {
      return "ArrayBuffer";
    }
    throw $runtime.patternFailure();
  };
}
export function test2(partialDict) {
  return ($binaryType) => {
    if ($binaryType === "Blob") {
      return 17 | 0;
    } else {
      throw $runtime.patternFailure();
    }
  };
}
export function test3(value) {
  return ((partialDict) => test_(partialDict)(value))({});
}
export function test4(value) {
  return ((partialDict) => test2(partialDict)(value))({});
}
export function test5(source) {
  return ((partialDict) => {
    return Data_Functor.mapFlipped(Effect.functorEffect)(source)(($binaryType) => {
      if ($binaryType === "Blob") {
        return 17 | 0;
      } else {
        throw $runtime.patternFailure();
      }
    });
  })({});
}
export function test6(value) {
  return ((partialDict) => {
    return ((partialDict$1) => {
      return ($binaryType) => {
        if ($binaryType === "Blob") {
          return 23 | 0;
        } else {
          throw $runtime.patternFailure();
        }
      };
    })(partialDict)(value);
  })({});
}
export { test_ as "test'" };
