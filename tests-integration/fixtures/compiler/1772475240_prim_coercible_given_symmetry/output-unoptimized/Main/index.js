import * as Safe_Coerce from "../Safe.Coerce/index.js";
export function test(coercibleBADict) {
  return Safe_Coerce.coerce({});
}
function test_(coercibleBADict) {
  return (value) => value;
}
export { test_ as "test'" };
