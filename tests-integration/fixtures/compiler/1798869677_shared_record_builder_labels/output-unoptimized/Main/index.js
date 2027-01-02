import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
export function adjust(decode) {
  return (transform) => {
    return (encode) => {
      return (color) => {
        return Record_Builder.build(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "red" })("Proxy")(decode))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "green" })("Proxy")(decode))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "blue" })("Proxy")(decode))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "red" })("Proxy")(transform))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "green" })("Proxy")(transform))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "blue" })("Proxy")(transform))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "red" })("Proxy")(encode))(Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder)(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "green" })("Proxy")(encode))(Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "blue" })("Proxy")(encode))))))))))(color);
      };
    };
  };
}
