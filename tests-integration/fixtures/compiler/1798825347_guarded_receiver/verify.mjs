import { strictEqual } from "node:assert/strict";
import {
  aliased, aliasMethod, bound, branchMethod, caseMethod, constantMethod, curried, curriedMethod,
  destructured, directMethod, fallback, folded, guardAlias, guardMethod, helperMethod, innerMethod, later,
  literal, literalArgument, localMethod, matched, multiple, named, namedLiteral, nested, nestedMethod,
  negativeMethod, passed, passedMethod, productMethod, projected, projectedMethod, scrutinee,
  selected, shadowed, strictMethod, substituted, unpacked
} from "./output/Main/index.js";

const row = {
  run(value) {
    if (this === row) return value;
    if (this?.call === row.run) return value + 100;
    return -value;
  },
  other(value) {
    return this === undefined ? value - 200 : value + 200;
  }
};

strictEqual(literal(row), 7);
strictEqual(substituted(row), 7);
strictEqual(scrutinee(row), 7);
strictEqual(fallback(row), 7);
strictEqual(folded(row), -7);
strictEqual(selected(row), -7);
strictEqual(later(row), -193);
strictEqual(matched(row), -7);
strictEqual(nested(true)(row), 107);
strictEqual(nestedMethod(row), -6);
strictEqual(branchMethod(true)(row), 7);
strictEqual(branchMethod(false)(row), -8);
strictEqual(caseMethod({ tag: "Just", _1: 9 })(row), 9);
strictEqual(caseMethod("Nothing")(row), -8);
strictEqual(helperMethod(row), -8);
strictEqual(negativeMethod(row), 7);
strictEqual(projectedMethod({ x: 7 })(row), 7);
strictEqual(innerMethod(true)(row), 8);
strictEqual(constantMethod(row), -6);

for (const method of [strictMethod, productMethod, guardMethod, directMethod]) {
  strictEqual(method(x => x + 1)(row), -8);
}

for (const attached of [
  aliased, aliasMethod, shadowed, bound, multiple, guardAlias, localMethod, passedMethod, literalArgument
]) {
  strictEqual(attached(row), 7);
}

for (const detached of [named, curried, passed, unpacked, projected, destructured, namedLiteral, curriedMethod]) {
  strictEqual(detached(row), -7);
}
