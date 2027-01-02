import * as $runtime from "../runtime.js";
import * as $foreign from "./foreign.js";
export const Proxy = "Proxy";
export function built(dictionary) {
  return dictionary.built;
}
export function buildNext(addPreviousCurrentDict) {
  return (buildPreviousDict) => {
    return { built: crash(0 | 0) };
  };
}
export function buildValue(buildNumberDict) {
  return ($proxy) => built(buildNumberDict);
}
export function evaluateIf(condition) {
  if (condition) {
    const buildNextDict = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildZero)))))))))))))))))))))))))))))));
    const buildNextDict$1 = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict))))))))))))))))))))))))))))))));
    const $result = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict$1)))))));
    return buildValue($result)("Proxy");
  } else {
    return 0 | 0;
  }
}
export function evaluateCase(condition) {
  if (condition === true) {
    const buildNextDict = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildZero)))))))))))))))))))))))))))))));
    const buildNextDict$1 = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict))))))))))))))))))))))))))))))));
    const $result = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict$1)))))));
    return buildValue($result)("Proxy");
  }
  if (condition === false) {
    return 0 | 0;
  }
  throw $runtime.patternFailure();
}
export function evaluateGuard(condition) {
  if (condition) {
    const buildNextDict = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildZero)))))))))))))))))))))))))))))));
    const buildNextDict$1 = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict))))))))))))))))))))))))))))))));
    const $result = buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNext({})(buildNextDict$1)))))));
    return buildValue($result)("Proxy");
  }
  if (true) {
    return 0 | 0;
  }
  throw $runtime.patternFailure();
}
export const crash = $foreign["crash"];
export const buildZero = { built: 0 | 0 };
