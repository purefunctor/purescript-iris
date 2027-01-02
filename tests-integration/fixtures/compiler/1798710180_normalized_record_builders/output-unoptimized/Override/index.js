import * as Library from "../Library/index.js";
import * as Record from "../Record/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
export function options(n) {
  return Record_Builder.buildFromScratch(Library.options(n));
}
export function merged(n) {
  return Record.merge({})({})(Record_Builder.build(Library.withY(n))({ x: 3 | 0 }))({ y: 5 | 0 });
}
export function withLiteral(k) {
  return (n) => {
    return k(Record_Builder.build(Library.withY(8 | 0))({ x: n }));
  };
}
export function withSource(k) {
  return (source) => {
    return k(Record_Builder.build(Library.withY(8 | 0))(source));
  };
}
