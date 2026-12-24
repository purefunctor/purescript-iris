export function convert(dictionary) {
  return dictionary.convert;
}
export function render(dictionary) {
  return dictionary.render;
}
export function makeConverter(prefix) {
  return ($int) => {
    return (convertIntBDict) => ($b) => prefix;
  };
}
export function useConverter(converter) {
  return ($int) => {
    return /* @__PURE__ */ converter(convertIntString)(/* @__PURE__ */ convertIntStringDictConvert(1 | 0));
  };
}
export function bind(converter) {
  return ($function) => {
    return /* @__PURE__ */ converter(convertIntString)(/* @__PURE__ */ convertIntStringDictConvert(1 | 0));
  };
}
export function map($function) {
  return (converter) => {
    return /* @__PURE__ */ converter(convertIntString)(/* @__PURE__ */ convertIntStringDictConvert(1 | 0));
  };
}
export function useScoped(converter) {
  return ($int) => {
    return /* @__PURE__ */ converter(convertIntString)(/* @__PURE__ */ convertIntStringDictConvert(1 | 0));
  };
}
export function scoped($int) {
  return useScoped(makeConverter(/* @__PURE__ */ renderStringDictRender(/* @__PURE__ */ convertIntStringDictConvert(1 | 0)))(2 | 0))(3 | 0);
}
export const convertIntString = { convert: ($int) => "converted" };
const convertIntStringDictConvert = /* @__PURE__ */ convert(convertIntString);
export const renderString = { render: (value) => value };
const renderStringDictRender = /* @__PURE__ */ render(renderString);
export const infix_ = useConverter(makeConverter(/* @__PURE__ */ renderStringDictRender(/* @__PURE__ */ convertIntStringDictConvert(1 | 0)))(2 | 0))(3 | 0);
export const operator = useConverter(makeConverter(/* @__PURE__ */ renderStringDictRender(/* @__PURE__ */ convertIntStringDictConvert(1 | 0)))(2 | 0))(3 | 0);
export const bound = bind(makeConverter(/* @__PURE__ */ renderStringDictRender(/* @__PURE__ */ convertIntStringDictConvert(1 | 0)))(2 | 0))(($int) => "unused");
export const mapped = map(($int) => "unused")(makeConverter(/* @__PURE__ */ renderStringDictRender(/* @__PURE__ */ convertIntStringDictConvert(1 | 0)))(2 | 0));
