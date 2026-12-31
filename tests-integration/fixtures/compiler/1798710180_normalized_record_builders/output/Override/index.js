import * as Library from "../Library/index.js";
import "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
import { copyRecord as Record_Builder_copyRecord } from "../Record.Builder/foreign.js";
export function options(n) {
  return Record_Builder.buildFromScratch(Library.options(n));
}
export function merged(n) {
  return Record_Unsafe_Union.unsafeUnionFn({
    x: 3 | 0,
    y: n
  }, { y: 5 | 0 });
}
export function withLiteral(k) {
  return (n) => {
    return k({
      x: n,
      y: 8 | 0
    });
  };
}
export function withSource(k) {
  return (source) => {
    const record = Record_Builder_copyRecord(source);
    record.y = 8 | 0;
    const $result = record;
    return k($result);
  };
}
