import { strictEqual } from "node:assert/strict";
import {
  afterGuard, afterStatement, aliased, aliasMethod, booleanFallback, bound, branchMethod, caseArgument,
  caseMethod, consecutiveGuards,
  constantCase, constantGuard, constantMethod,
  constructorMethod, curried, curriedMethod, destructured, dictionaryMethod, directMethod, fallback,
  falseArgument, falseBinding, flipped, folded, foldedGuard, foldedMethod, guardAlias, guardBranch,
  guardFallback, guardMethod, helperMethod, indirect, innerMethod, interveningGuard, later, laterGuard, letArgument,
  literal, literalArgument, localMethod, matched, multiple, named, namedLiteral, nested, nestedMethod,
  negativeMethod, operandMethod, partialMethod, passed, passedMethod, patternFallback, productMethod,
  projected, projectedMethod, recordFallback, scrutinee,
  selected, shadowed, strictMethod, substituted, testedGuard, tupleFallback, unpacked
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
strictEqual(constantGuard(row), -6);
strictEqual(constantCase(row), -6);
strictEqual(letArgument(row), 8);
strictEqual(indirect(row), -7);
strictEqual(falseBinding(row), -7);
strictEqual(guardFallback(1)(row), -7);
strictEqual(guardBranch(true)(row), 7);
strictEqual(guardBranch(false)(row), 0);
strictEqual(testedGuard(0)(row), 7);
strictEqual(testedGuard(1)(row), 0);
strictEqual(laterGuard(0)(false)(row), 7);
strictEqual(laterGuard(0)(true)(row), 1);
strictEqual(afterGuard(9)(true)(row), 0);
strictEqual(afterGuard(8)(true)(row), 7);
strictEqual(afterGuard(9)(false)(row), 7);
strictEqual(falseArgument(row), -7);
strictEqual(foldedGuard(row), -7);
strictEqual(consecutiveGuards(row), -7);
strictEqual(patternFallback(0)(true)(row), 0);
strictEqual(patternFallback(0)(false)(row), 7);
strictEqual(booleanFallback(0)(true)(false)(row), 7);
strictEqual(booleanFallback(1)(true)(true)(row), 7);
strictEqual(interveningGuard(0)(false)(false)(row), -7);
strictEqual(operandMethod(row), -6);
strictEqual(tupleFallback(0)(false)(row), 7);
strictEqual(recordFallback(x => x)(true)(row), -7);
strictEqual(afterStatement(1)(row), -7);
strictEqual(caseArgument(row), 7);

const events = [];
const target = {
  get run() {
    events.push("get");
    return function (value) {
      strictEqual(this, target);
      return value;
    };
  }
};
strictEqual(flipped(x => { events.push("argument"); return x + 1; })(target), 8);
strictEqual(events.join(), "get,argument");

for (const method of [strictMethod, productMethod, guardMethod, directMethod]) {
  strictEqual(method(x => x + 1)(row), -8);
}

for (const attached of [
  aliased, aliasMethod, shadowed, bound, multiple, guardAlias, localMethod, passedMethod, literalArgument,
  constructorMethod, dictionaryMethod, partialMethod, foldedMethod
]) {
  strictEqual(attached(row), 7);
}

for (const detached of [named, curried, passed, unpacked, projected, destructured, namedLiteral, curriedMethod]) {
  strictEqual(detached(row), -7);
}
