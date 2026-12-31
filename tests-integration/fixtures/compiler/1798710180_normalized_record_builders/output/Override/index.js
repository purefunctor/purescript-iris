import * as Library from "../Library/index.js";
import "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
import * as Record_Unsafe_Union from "../Record.Unsafe.Union/index.js";
import { copyRecord as Record_Builder_copyRecord } from "../Record.Builder/foreign.js";
export function options(n) {
  return Record_Builder.buildFromScratch(Library.options(n));
}
export function merged(n) {
  return Record_Unsafe_Union.unsafeUnionFn(Library.withY(n)(Record_Builder_copyRecord({ x: 3 | 0 })), { y: 5 | 0 });
}
export function withLiteral(k) {
  return (n) => {
    return k(Library.withY(8 | 0)(Record_Builder_copyRecord({ x: n })));
  };
}
export function withSource(k) {
  return (source) => {
    return k(Library.withY(8 | 0)(Record_Builder_copyRecord(source)));
  };
}
