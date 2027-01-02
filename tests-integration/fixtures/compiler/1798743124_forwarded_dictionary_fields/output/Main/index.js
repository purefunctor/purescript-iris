export function scale(dictionary) {
  return dictionary.scale;
}
export function micrometers(dictionary) {
  return dictionary.micrometers;
}
export function millimeters(dictionary) {
  return dictionary.millimeters;
}
export function centimeters(dictionary) {
  return dictionary.centimeters;
}
export function meters(dictionary) {
  return dictionary.meters;
}
export function kilometers(dictionary) {
  return dictionary.kilometers;
}
export function inches(dictionary) {
  return dictionary.inches;
}
export function feet(dictionary) {
  return dictionary.feet;
}
export function yards(dictionary) {
  return dictionary.yards;
}
export function miles(dictionary) {
  return dictionary.miles;
}
export function nauticalMiles(dictionary) {
  return dictionary.nauticalMiles;
}
export function distance1(scaleADict) {
  return {
    micrometers: scale(scaleADict)(1 | 0),
    millimeters: scale(scaleADict)(1e3 | 0),
    centimeters: scale(scaleADict)(1e4 | 0),
    meters: scale(scaleADict)(1e6 | 0),
    kilometers: scale(scaleADict)(1e9 | 0),
    inches: scale(scaleADict)(25400 | 0),
    feet: scale(scaleADict)(304800 | 0),
    yards: scale(scaleADict)(914400 | 0),
    miles: scale(scaleADict)(1609344e3 | 0),
    nauticalMiles: scale(scaleADict)(1852e6 | 0)
  };
}
export function distance(n) {
  return /* @__PURE__ */ Math.imul(304800 | 0, n);
}
export const scaleInt = { scale: (factor) => (n) => /* @__PURE__ */ Math.imul(factor, n) };
