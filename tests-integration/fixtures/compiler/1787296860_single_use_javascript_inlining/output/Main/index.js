function $record($value0, $value1) {
  return {
    first: $value0,
    second: $value1
  };
}
export function identity(value) {
  return value;
}
export function inlineGlobal(value) {
  return value;
}
export function inlineProperty(record) {
  return record.value;
}
export function inlineLiteral(condition) {
  return condition;
}
export function inlineClosure(value) {
  return value;
}
export function inlineCall($function) {
  return (value) => {
    return $function(value);
  };
}
export function inlineArray(value) {
  return [value];
}
export function inlineRecord(value) {
  return { value };
}
export function inlineCapturedClosure(captured) {
  return ($boolean) => captured;
}
export function inlineAlias(value) {
  return value;
}
export function inlineRepeatedAlias(value) {
  return /* @__PURE__ */ $record(value, value);
}
export function inlineSingleUseProperty(record) {
  return record.value;
}
export function keepMultiUseClosure(captured) {
  const closure = ($boolean) => {
    return captured;
  };
  return /* @__PURE__ */ $record(closure, closure);
}
export function keepMultiUse(record) {
  const value = record.value;
  return /* @__PURE__ */ $record(value, value);
}
export function inlineAcrossCall(record) {
  return ($function) => {
    return {
      projected: record.value,
      called: $function(true)
    };
  };
}
export function inlineOrderedCalls(first) {
  return (second) => {
    return /* @__PURE__ */ $record(first(true), second(false));
  };
}
export function keepReorderedCalls(first) {
  return (second) => {
    const firstResult = first(true);
    const secondResult = second(false);
    return /* @__PURE__ */ $record(secondResult, firstResult);
  };
}
export function keepMultiUseCall($function) {
  return (value) => {
    const result = $function(value);
    return /* @__PURE__ */ $record(result, result);
  };
}
export function keepCallBeforeBranch(condition) {
  return ($function) => {
    return (value) => {
      const result = $function(value);
      if (condition) {
        return result;
      } else {
        return value;
      }
    };
  };
}
export function keepTestCall($function) {
  return (value) => {
    const $scrutinee = $function(value);
    if (Array.isArray($scrutinee) && $scrutinee.length === 0) {
      return true;
    }
    return false;
  };
}
