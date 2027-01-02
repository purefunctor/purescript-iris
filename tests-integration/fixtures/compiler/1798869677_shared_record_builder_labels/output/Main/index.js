import * as Control_Semigroupoid from "../Control.Semigroupoid/index.js";
import * as Record_Builder from "../Record.Builder/index.js";
export function adjust(decode) {
  return (transform) => {
    return (encode) => {
      return (color) => {
        return Record_Builder.build($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_3("Proxy")(decode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_3("Proxy")(transform))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_1("Proxy")(encode))($specialized_Control_Semigroupoid_composeFlipped_0($specialized_Record_Builder_modify_2("Proxy")(encode))($specialized_Record_Builder_modify_3("Proxy")(encode))))))))))(color);
      };
    };
  };
}
const $specialized_Control_Semigroupoid_composeFlipped_0 = /* @__PURE__ */ Control_Semigroupoid.composeFlipped(Record_Builder.semigroupoidBuilder);
const $specialized_Record_Builder_modify_1 = /* @__PURE__ */ Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "red" });
const $specialized_Record_Builder_modify_2 = /* @__PURE__ */ Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "green" });
const $specialized_Record_Builder_modify_3 = /* @__PURE__ */ Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "blue" });
