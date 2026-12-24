import * as Hidden from "../Hidden/index.js";
export const Data = "Data";
export function convert(dictionary) {
  return dictionary.convert;
}
export function hidden(coercibleHiddenRowHiddenRowDict) {
  return (a) => /* @__PURE__ */ convertABDictConvert(a);
}
export function partial(coerciblePartialRowPartialRowDict) {
  return (a) => /* @__PURE__ */ convertABDictConvert(a);
}
export function given(coercibleHiddenRowHiddenRowDict) {
  return (a) => a;
}
export function injective(coercibleDataRowDataRowDict) {
  return (a) => /* @__PURE__ */ convertABDictConvert(a);
}
export const convert1 = { convert: (a) => a };
const convertABDictConvert = /* @__PURE__ */ convert(convert1);
export const wrong = Hidden.run(1 | 0)((coercibleHiddenRowHiddenRowDict) => /* @__PURE__ */ hidden(coercibleHiddenRowHiddenRowDict));
