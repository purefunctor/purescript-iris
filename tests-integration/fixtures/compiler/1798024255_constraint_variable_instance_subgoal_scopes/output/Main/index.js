export const Proxy = "Proxy";
export const Dict = ($value0) => ({
  tag: "Dict",
  _1: $value0
});
export const Supplier = ($value0) => ({
  tag: "Supplier",
  _1: $value0
});
export const Key = ($value0) => ({
  tag: "Key",
  _1: $value0
});
export function value(dictionary) {
  return dictionary.value;
}
export function make($proxy) {
  return (inner) => {
    return {
      tag: "Dict",
      _1: (dictionary) => /* @__PURE__ */ inner(dictionary)
    };
  };
}
export function name(dictionary) {
  return dictionary.name;
}
export function nameDict(dictionary) {
  return { name: ($dict) => {
    if ($dict.tag === "Dict") {
      const { _1: inner } = $dict;
      return /* @__PURE__ */ inner(dictionary);
    } else {
      throw new Error("Pattern match failure");
    }
  } };
}
export function makeSupplier($proxy) {
  return (supply$1) => {
    return {
      tag: "Supplier",
      _1: supply$1
    };
  };
}
export function supply($supplier) {
  if ($supplier.tag === "Supplier") {
    const { _1: run } = $supplier;
    return (inner) => {
      return run((dictionary) => /* @__PURE__ */ inner(dictionary));
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export function lookup(dictionary) {
  return dictionary.lookup;
}
export function withLookup(lookupABDict) {
  return (key) => (use) => use(/* @__PURE__ */ lookup(lookupABDict)(key));
}
export function supplyTwice(supplier) {
  return (key) => {
    return /* @__PURE__ */ withLookup(lookupKeyDict)(key)((dict) => [supply(supplier)((dictionary) => /* @__PURE__ */ nameDictCDictName(dict)), supply(supplier)((dictionary$1) => /* @__PURE__ */ nameDictCDictName(dict))]);
  };
}
export function supplyValue(inner) {
  return /* @__PURE__ */ inner(valueInt);
}
const nameDictCDictName = /* @__PURE__ */ name(nameDict);
export const valueInt = { value: 42 | 0 };
export const lookupKeyDict = /* @__PURE__ */ (() => {
  return { lookup: ($key) => {
    if ($key.tag === "Key") {
      const { _1: dict } = $key;
      return dict;
    } else {
      throw new Error("Pattern match failure");
    }
  } };
})();
export const test = supplyTwice(makeSupplier("Proxy")(supplyValue))({
  tag: "Key",
  _1: make("Proxy")((valueIntDict) => /* @__PURE__ */ value(valueIntDict))
});
