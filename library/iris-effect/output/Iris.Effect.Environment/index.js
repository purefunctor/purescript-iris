import * as $foreign from "./foreign.js";
export function singleton(serviceKeyServiceKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonServiceServicesDict) => {
      return (service) => insertKey(isSymbolKeyDict.reflectSymbol("Proxy"))(service)(none);
    };
  };
}
export function insert(serviceKeyServiceKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonServiceAddedDict) => {
      return (extendInputAddedOutputDict) => {
        return (service) => insertKey(isSymbolKeyDict.reflectSymbol("Proxy"))(service);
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
      return ($function) => (environment) => insertKey(isSymbolKeyDict.reflectSymbol("Proxy"))($function(hasServiceServicesDict.getService(environment)))(environment);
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
        return { join: (environment) => (service) => insertKey(isSymbolKeyDict.reflectSymbol("Proxy"))(service)(environment) };
      };
    };
  };
}
export function joinEnvironment1(serviceKeyLeftKeyDict) {
  return (isSymbolKeyDict) => {
    return (singletonLeftAddedDict) => {
      return (extendRightAddedServicesDict) => {
        return { join: (service) => (environment) => insertKey(isSymbolKeyDict.reflectSymbol("Proxy"))(service)(environment) };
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
              return { join: (left) => (right) => insertKey(isSymbolLeftKeyDict.reflectSymbol("Proxy"))(left)(insertKey(isSymbolRightKeyDict.reflectSymbol("Proxy"))(right)(none)) };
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
