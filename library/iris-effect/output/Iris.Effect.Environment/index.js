import * as Data_Symbol from "../Data.Symbol/index.js";
import * as $foreign from "./foreign.js";
export function singleton(serviceKeyServiceKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonServiceServicesDict) => {
      return (service) => insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(service)(none);
    };
  };
}
export function insert(serviceKeyServiceKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonServiceAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (service) => insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(service);
      };
    };
  };
}
export function union(extendLeftRightOutputDict) {
  return unionUnsafe;
}
export function update(hasServiceServicesDict) {
  return (serviceKeyServiceKeyDict) => {
    return (isSymbolKeyDict) => {
      return ($function) => {
        return (environment) => {
          const $function$1 = insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"));
          const getService = hasServiceServicesDict.getService;
          return $function$1($function(getService(environment)))(environment);
        };
      };
    };
  };
}
export function join(dictionary) {
  return dictionary.join;
}
export function joinEnvironmentEnvironment(extendLeftRightServicesDict) {
  return { join: unionUnsafe };
}
export function joinEnvironment(serviceKeyRightKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonRightAddedDict) => {
      return (extendLeftAddedServicesDict) => {
        return { join: (environment) => (service) => /* @__PURE__ */ insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(service)(environment) };
      };
    };
  };
}
export function joinEnvironment1(serviceKeyLeftKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonLeftAddedDict) => {
      return (extendRightAddedServicesDict) => {
        return { join: (service) => (environment) => /* @__PURE__ */ insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))(service)(environment) };
      };
    };
  };
}
export function join1(serviceKeyLeftLeftKeyDict) {
  return (isSymbolLeftKeyDict) => {
    return (singletonLeftLeftAddedDict) => {
      return (serviceKeyRightRightKeyDict) => {
        return (isSymbolRightKeyDict) => {
          return (singletonRightRightAddedDict) => {
            return (extendRightAddedLeftAddedServicesDict) => {
              return { join: (left) => (right) => /* @__PURE__ */ insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolLeftKeyDict)("Proxy"))(left)(/* @__PURE__ */ singleton(serviceKeyRightRightKeyDict)(isSymbolRightKeyDict)(singletonRightRightAddedDict)(right)) };
            };
          };
        };
      };
    };
  };
}
export const none = $foreign["none"];
const insertKey = $foreign["insertKey"];
const unionUnsafe = $foreign["unionUnsafe"];
