import "../Record.Builder/index.js";
import { copyRecord as Record_Builder_copyRecord } from "../Record.Builder/foreign.js";
export function transform(f) {
  return (g) => {
    return (point) => {
      const record = Record_Builder_copyRecord(point);
      record.x = f(g(f(g(f(g(f(g(f(g(f(g(f(g(f(g(record.x))))))))))))))));
      return record;
    };
  };
}
