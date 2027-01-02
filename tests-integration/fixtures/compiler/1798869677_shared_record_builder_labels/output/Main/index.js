import "../Control.Semigroupoid/index.js";
import "../Record.Builder/index.js";
import { copyRecord as Record_Builder_copyRecord } from "../Record.Builder/foreign.js";
export function adjust(decode) {
  return (transform) => {
    return (encode) => {
      return (color) => {
        const record = Record_Builder_copyRecord(color);
        record.red = decode(record.red);
        record.green = decode(record.green);
        record.blue = decode(record.blue);
        record.red = transform(record.red);
        record.green = transform(record.green);
        record.blue = transform(record.blue);
        record.red = encode(record.red);
        record.green = encode(record.green);
        record.blue = encode(record.blue);
        return record;
      };
    };
  };
}
