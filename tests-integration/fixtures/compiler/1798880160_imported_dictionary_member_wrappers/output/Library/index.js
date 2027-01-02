import * as Data_Newtype from "../Data.Newtype/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function step(bindMDict) {
  return (action) => (next) => bindMDict.bind(action)(next);
}
export function ignore(functorFDict) {
  return (action) => functorFDict.map(($b) => Data_Unit.unit)(action);
}
export function same(eqADict) {
  return eqADict.eq;
}
export function describe(showADict) {
  return (value) => showADict.show(value);
}
export function order(ordADict) {
  return (left) => (right) => ordADict.compare(left)(right);
}
export function compared(ordADict) {
  return ordADict.compare;
}
export function shown(showADict) {
  return showADict.show;
}
export function joined(semigroupADict) {
  return semigroupADict.append;
}
export function shownEta(showADict) {
  return (value) => showADict.show(value);
}
export function unEta(newtypeTADict) {
  return (t) => Data_Newtype.unwrap(newtypeTADict)(t);
}
export function round(newtypeTADict) {
  return (t) => Data_Newtype.unwrap(newtypeTADict)(t);
}
export function tag(dictionary) {
  return dictionary.tag;
}
export function marked(markerADict) {
  return (x) => x;
}
export function useless(taggedADict) {
  return (x) => {
    const markerADict = taggedADict.Marker0();
    return x;
  };
}
export function shownAlways(showADict) {
  return showADict.show;
}
export function joinedAlways(semigroupADict) {
  return semigroupADict.append;
}
export function emptyAlways(monoidADict) {
  return monoidADict.mempty;
}
