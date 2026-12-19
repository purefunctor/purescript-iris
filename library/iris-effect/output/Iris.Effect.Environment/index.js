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
      return ($function) => (environment) => insertKey(/* @__PURE__ */ Data_Symbol.reflectSymbol(isSymbolKeyDict)("Proxy"))($function(hasServiceServicesDict.getService(environment)))(environment);
    };
  };
}
export function join(dictionary) {
  return dictionary.join;
}
export function joinEnvironmentEnvironment(extendLeftRightServicesDict) {
  return { join: /* @__PURE__ */ union(extendLeftRightServicesDict) };
}
export function joinEnvironment(serviceKeyRightKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonRightAddedDict) => {
      return (extendLeftAddedServicesDict) => {
        return { join: (environment) => (service) => /* @__PURE__ */ insert(serviceKeyRightKeyDict)(isSymbolKeyDict)(singletonRightAddedDict)(extendLeftAddedServicesDict)(service)(environment) };
      };
    };
  };
}
export function joinEnvironment1(serviceKeyLeftKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonLeftAddedDict) => {
      return (extendRightAddedServicesDict) => {
        return { join: (service) => (environment) => /* @__PURE__ */ insert(serviceKeyLeftKeyDict)(isSymbolKeyDict)(singletonLeftAddedDict)(extendRightAddedServicesDict)(service)(environment) };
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
              return { join: (left) => (right) => /* @__PURE__ */ insert(serviceKeyLeftLeftKeyDict)(isSymbolLeftKeyDict)(singletonLeftLeftAddedDict)(extendRightAddedLeftAddedServicesDict)(left)(/* @__PURE__ */ singleton(serviceKeyRightRightKeyDict)(isSymbolRightKeyDict)(singletonRightRightAddedDict)(right)) };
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
