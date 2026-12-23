export const None = "None";
export const Some = ($value0) => ({
  tag: "Some",
  _1: $value0
});
export function encode(dictionary) {
  return dictionary.encode;
}
export function encodeOption(encodeADict) {
  return { encode: ($option) => "option" };
}
export function lastFieldConsType(lastFieldTADict) {
  return {};
}
export function encodeLast(dictionary) {
  return dictionary.encodeLast;
}
export function last(rowToListRLDict) {
  return (lastFieldLADict) => {
    return (encodeOptionADict) => {
      return { encodeLast: ($record) => /* @__PURE__ */ encode(encodeOptionADict)("None") };
    };
  };
}
export function labels(encodeOptionADict) {
  return (record) => [/* @__PURE__ */ encodeLast(/* @__PURE__ */ last({})(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict)(encodeOptionADict))(record), /* @__PURE__ */ encodeLast(/* @__PURE__ */ last({})(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict)(encodeOptionADict))(record)];
}
export const lastFieldTypeConsTypeNilType = {};
const lastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldTypeConsTypeNilType);
const lastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
const lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict = /* @__PURE__ */ lastFieldConsType(lastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldConsTypeLastFieldTypeConsTypeNilTypeDict);
